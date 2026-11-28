//! One-shot celebration animations shown inside the composer band when the
//! active reasoning effort changes to Max or Ultra, plus the persistent
//! prompt accent that remains while one of those tiers is active.
//!
//! Wave, Aurora, and Pulse are text-safe and palette-safe: they only paint
//! shade glyphs in empty cells outside the protected draft rows, using the
//! tier's ANSI accent colours and never an RGB fill, so the effect stays valid
//! if the terminal flips between light and dark mid-animation. Real tier
//! changes choose a random style without repeating the previous one.
//!
//! The clock starts on the first rendered frame. Browser-backed and native
//! terminals without reliable ANSI-256/truecolor support, and sessions with
//! animations disabled, remain static.

use std::cell::Cell;
use std::time::Duration;
use std::time::Instant;

use codex_protocol::openai_models::ReasoningEffort;
use rand::Rng as _;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::style::Modifier;
use ratatui::style::Style;
use ratatui::text::Span;

use crate::terminal_palette::StdoutColorLevel;
use crate::terminal_palette::effective_stdout_color_level;

#[path = "effort_ignition_styles.rs"]
mod styles;

use styles::Canvas;
use styles::paint_style;

const CHARGE: Duration = Duration::from_millis(150);

pub(crate) const IGNITION_FRAME_TICK: Duration = Duration::from_millis(33);

pub(crate) fn effort_animation_enabled(
    animations_enabled: bool,
    color_level: StdoutColorLevel,
) -> bool {
    animations_enabled
        && matches!(
            color_level,
            StdoutColorLevel::TrueColor | StdoutColorLevel::Ansi256
        )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EffortTier {
    Max,
    Ultra,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum IgnitionStyle {
    Wave,
    Aurora,
    Pulse,
}

impl IgnitionStyle {
    const ALL: [Self; 3] = [Self::Wave, Self::Aurora, Self::Pulse];

    pub(crate) fn random(previous: Option<Self>) -> Self {
        let mut rng = rand::rng();
        loop {
            let style = Self::ALL[rng.random_range(0..Self::ALL.len())];
            if Some(style) != previous {
                return style;
            }
        }
    }

    fn total_duration(self, tier: EffortTier) -> Duration {
        let (max, ultra) = match self {
            Self::Wave => (1000, 1300),
            Self::Aurora => (1300, 1600),
            Self::Pulse => (900, 1250),
        };
        Duration::from_millis(match tier {
            EffortTier::Max => max,
            EffortTier::Ultra => ultra,
        })
    }
}

impl EffortTier {
    pub(crate) fn from_effort(effort: Option<&ReasoningEffort>) -> Option<Self> {
        match effort {
            Some(ReasoningEffort::Max) => Some(Self::Max),
            Some(ReasoningEffort::Ultra) => Some(Self::Ultra),
            _ => None,
        }
    }

    fn prompt_glyph(self) -> &'static str {
        match self {
            Self::Max => "›",
            Self::Ultra => "»",
        }
    }

    pub(super) fn hues(self) -> [Color; 3] {
        match self {
            Self::Max => [Color::Yellow, Color::Red, Color::Yellow],
            Self::Ultra => [Color::Magenta, Color::Blue, Color::Cyan],
        }
    }

    /// Red rather than Yellow for `Max`: yellow vanishes on many light palettes and the
    /// background is deliberately not sampled to compensate.
    fn accent(self) -> Color {
        match self {
            Self::Max => Color::Red,
            Self::Ultra => self.hues()[0],
        }
    }

    pub(crate) fn prompt(self, charge: f32) -> Span<'static> {
        self.prompt_for(charge, effective_stdout_color_level())
    }

    fn prompt_for(self, charge: f32, color_level: StdoutColorLevel) -> Span<'static> {
        let mut style = Style::default().add_modifier(Modifier::BOLD);
        if let Some(color) = self.accent_color_for(charge, color_level) {
            style = style.fg(color);
        }
        Span::styled(self.prompt_glyph(), style)
    }

    /// The tier's ANSI accent once the prompt has charged past halfway; the terminal-default
    /// foreground before that, and whenever the terminal reports no colour support.
    fn accent_color_for(self, charge: f32, color_level: StdoutColorLevel) -> Option<Color> {
        match color_level {
            StdoutColorLevel::Unknown => None,
            _ if charge.clamp(0.0, 1.0) < 0.5 => None,
            _ => Some(self.accent()),
        }
    }
}

pub(crate) struct EffortIgnition {
    tier: EffortTier,
    style: IgnitionStyle,
    started_at: Cell<Option<Instant>>,
    cancelled: Cell<bool>,
}

impl EffortIgnition {
    pub(crate) fn new(tier: EffortTier, style: IgnitionStyle) -> Self {
        Self {
            tier,
            style,
            started_at: Cell::new(/*value*/ None),
            cancelled: Cell::new(/*value*/ false),
        }
    }

    fn elapsed(&self) -> Option<Duration> {
        self.started_at.get().map(|started| started.elapsed())
    }

    pub(crate) fn is_finished(&self) -> bool {
        self.cancelled.get()
            || self
                .elapsed()
                .is_some_and(|elapsed| elapsed >= self.style.total_duration(self.tier))
    }

    pub(crate) fn charge_alpha(&self) -> f32 {
        match self.elapsed() {
            Some(elapsed) => (elapsed.as_secs_f32() / CHARGE.as_secs_f32()).clamp(0.0, 1.0),
            None => 0.0,
        }
    }

    pub(crate) fn render(&self, area: Rect, protected: Rect, buf: &mut Buffer) -> bool {
        if area.is_empty() {
            return false;
        }
        let color_level = effective_stdout_color_level();
        if !effort_animation_enabled(/*animations_enabled*/ true, color_level) {
            self.cancelled.set(/*val*/ true);
            return false;
        }
        let elapsed = match self.started_at.get() {
            Some(started) => started.elapsed(),
            None => {
                self.started_at.set(Some(Instant::now()));
                Duration::ZERO
            }
        };
        let mut canvas = Canvas {
            area,
            protected,
            buf,
        };
        paint_style(
            self.tier,
            self.style,
            elapsed,
            self.tier.hues(),
            &mut canvas,
        );
        true
    }
}

#[cfg(test)]
#[path = "effort_ignition_tests.rs"]
mod tests;
