//! Paint the deterministic Astra starfield without owning its eligibility, timer, or redraws.
//!
//! Only blank, unstyled cells on the terminal-default background outside protected content and
//! the terminal cursor can be decorated. Stars are palette safe: they keep the terminal-default
//! foreground and fade with the `DIM` attribute, never a colour blended against a sampled
//! background. The caller supplies elapsed time and visibility to preserve the original appearance.

use std::time::Duration;

use ratatui::buffer::Buffer;
use ratatui::buffer::CellDiffOption;
use ratatui::layout::Position;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::style::Modifier;
use ratatui::style::Style;
use unicode_width::UnicodeWidthStr;

/// Stars below this brightness are dimmed; brighter ones keep the terminal-default foreground.
const DIM_BELOW: f32 = 0.2;

pub(super) const DOTS: [&str; 8] = ["⠁", "⠂", "⠄", "⠈", "⠐", "⠠", "⡀", "⢀"];

pub(super) fn render_stars(
    area: Rect,
    cursor: Option<(u16, u16)>,
    protected_area: Option<Rect>,
    elapsed: Duration,
    visibility: f32,
    buf: &mut Buffer,
) {
    let time = elapsed.as_secs_f32();
    for y in area.y..area.bottom() {
        let mut occupied_until = area.x;
        for x in area.x..area.right() {
            let cell = &buf[(x, y)];
            if x < occupied_until {
                continue;
            }
            if cell.symbol() != " " {
                occupied_until = x.saturating_add(cell.symbol().width() as u16);
                continue;
            }
            if cursor == Some((x, y))
                || protected_area.is_some_and(|protected| protected.contains(Position::new(x, y)))
                || !cell.modifier.is_empty()
                || cell.diff_option != CellDiffOption::None
            {
                continue;
            }
            if cell.bg != Color::Reset {
                continue;
            }
            let mut hash = u64::from(y - area.y) * 65537 + u64::from(x - area.x);
            hash = (hash ^ (hash >> 16)).wrapping_mul(/*rhs*/ 0x45d9f3b);
            hash = (hash ^ (hash >> 16)).wrapping_mul(/*rhs*/ 0x45d9f3b);
            hash ^= hash >> 16;
            if hash % 5 != 0 {
                continue;
            }
            let phase =
                (time / (4.0 + (hash % 31) as f32 / 10.0) + (hash % 997) as f32 / 997.0).fract();
            let brightness =
                (phase * std::f32::consts::PI).sin().powi(/*n*/ 12) * 0.55 * visibility;
            if brightness < 0.04 {
                continue;
            }
            let style = if brightness < DIM_BELOW {
                Style::default().add_modifier(Modifier::DIM)
            } else {
                Style::default()
            };
            buf[(x, y)]
                .set_symbol(DOTS[(hash / 161 % 8) as usize])
                .set_style(style);
        }
    }
}
