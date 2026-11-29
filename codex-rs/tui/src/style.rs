//! Shared TUI styles that must stay valid when the terminal palette changes.
//!
//! Codex samples the terminal's default foreground/background exactly once at
//! startup. Anything derived from that sample (blended fills, contrast-adjusted
//! foregrounds, light/dark branches, quantized RGB) goes stale as soon as the
//! terminal flips between a light and a dark appearance, leaving mixed-mode cells
//! with unreadable text. The styles here therefore never consume the sample:
//! surfaces use the terminal's own default foreground/background, and emphasis is
//! carried by portable attributes (bold, dim, reverse) and the terminal's ANSI 1-6
//! accents, which the terminal itself repaints.

use crate::terminal_palette::StdoutColorLevel;
use crate::terminal_palette::effective_stdout_color_level;

use ratatui::style::Color;
use ratatui::style::Modifier;
use ratatui::style::Style;

/// The result marker inherits the row fill, including the reverse-video selection fallback.
///
/// Named ANSI colours are repainted by the terminal itself, so the marker never goes stale.
pub(crate) fn task_marker(unread: bool, row: Style) -> ratatui::text::Span<'static> {
    let (symbol, color) = if unread {
        ("●", Color::Blue)
    } else {
        ("○", Color::DarkGray)
    };
    // In reverse video the terminal paints glyphs with the background color.
    let style = if row.add_modifier.contains(Modifier::REVERSED) {
        row.bg(color)
    } else {
        row.fg(color)
    };
    ratatui::text::Span::styled(symbol, style)
}

#[derive(Clone, Copy)]
pub(crate) enum StatusTone {
    Success,
    Attention,
    Failure,
}

/// Semantic status colors that preserve the terminal's configured palette.
pub(crate) fn status_style(tone: StatusTone) -> Style {
    status_style_for(tone, effective_stdout_color_level())
}

fn status_style_for(tone: StatusTone, color_level: StdoutColorLevel) -> Style {
    let color = match (tone, color_level) {
        (_, StdoutColorLevel::Unknown) => Color::Reset,
        (StatusTone::Success, _) => Color::Green,
        (StatusTone::Failure, _) => Color::Red,
        // Yellow disappears on many light palettes and the terminal background is deliberately
        // not sampled, so attention keeps the terminal-default colour and relies on bold.
        (StatusTone::Attention, _) => Color::Reset,
    };
    Style::default().fg(color).bold()
}

/// Returns the style for a user-authored message surface.
///
/// The message surface is the terminal default foreground and background; the message gutter
/// distinguishes it from assistant output. Never add an RGB fill here.
pub fn user_message_style() -> Style {
    Style::default()
}

/// The floating shortcut HUD uses the terminal's own foreground and background.
pub(crate) fn shortcut_hud_style() -> Style {
    Style::default().fg(Color::Reset).bg(Color::Reset)
}

/// Submitted prompts share the terminal-default surface of the editable composer.
pub(crate) fn history_prompt_style() -> Style {
    Style::default()
}

/// Returns the style for a proposed-plan surface (terminal default foreground and background).
pub fn proposed_plan_style() -> Style {
    Style::default()
}

/// Returns the style for decorative rules within markdown tables.
///
/// The rule keeps the terminal-default colour and is only dimmed, so it never depends on a
/// sampled terminal background.
pub(crate) fn table_separator_style() -> Style {
    Style::default().dim()
}

/// Returns the shared accent style for active or selected TUI controls.
pub(crate) fn accent_style() -> Style {
    Style::default().fg(accent_color()).bold()
}

/// Returns the foreground accent without imposing bold or dim text modifiers.
pub(crate) fn accent_color() -> Color {
    Color::Cyan
}

/// Secondary text keeps the terminal-default colour, dimmed, and clears inherited emphasis.
pub(crate) fn secondary_text_style() -> Style {
    Style::default().fg(Color::Reset).dim().not_bold()
}

/// A quiet focusable surface: terminal-default colours, dimmed, with inherited emphasis cleared.
pub(crate) fn quiet_workspace_style() -> Style {
    Style::default()
        .fg(Color::Reset)
        .bg(Color::Reset)
        .dim()
        .not_bold()
        .not_reversed()
        .not_underlined()
}

/// Hovered controls keep their semantic foreground and modifiers and gain an underline; no fill
/// is blended, so the hover state cannot go stale when the terminal palette flips.
pub(crate) fn hover_style(style: Style) -> Style {
    style.bg(Color::Reset).underlined()
}

/// Highlight for selected transcript text: reverse video on the terminal-default colours, so it
/// swaps whatever the terminal currently paints instead of fixing an RGB fill.
pub(crate) fn selection_style() -> Style {
    Style::default()
        .fg(Color::Reset)
        .bg(Color::Reset)
        .bold()
        .not_dim()
        .reversed()
}

/// The passive warning count keeps the terminal-default colour in bold and clears inherited dim.
pub(crate) fn warning_notice_style() -> Style {
    Style::default().fg(Color::Reset).bold().not_dim()
}

pub(crate) fn footer_hint_label_style() -> Style {
    secondary_text_style()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use ratatui::style::Modifier;

    #[test]
    fn status_colors_use_palette_entries_at_every_color_level() {
        for level in [
            StdoutColorLevel::TrueColor,
            StdoutColorLevel::Ansi256,
            StdoutColorLevel::Ansi16,
        ] {
            for (tone, color) in [
                (StatusTone::Success, Color::Green),
                (StatusTone::Attention, Color::Reset),
                (StatusTone::Failure, Color::Red),
            ] {
                assert_eq!(
                    status_style_for(tone, level),
                    Style::default().fg(color).bold()
                );
            }
        }
    }

    #[test]
    fn status_colors_reset_without_color_support() {
        for tone in [
            StatusTone::Success,
            StatusTone::Attention,
            StatusTone::Failure,
        ] {
            assert_eq!(
                status_style_for(tone, StdoutColorLevel::Unknown),
                Style::default().fg(Color::Reset).bold()
            );
        }
    }

    #[test]
    fn accent_style_is_a_bold_ansi_accent() {
        let style = accent_style();

        assert_eq!(style.fg, Some(Color::Cyan));
        assert_eq!(style.bg, None);
        assert!(style.add_modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn surfaces_and_selection_never_carry_a_fill() {
        for style in [
            user_message_style(),
            history_prompt_style(),
            proposed_plan_style(),
            selection_style(),
            secondary_text_style(),
            warning_notice_style(),
        ] {
            assert!(matches!(style.bg, None | Some(Color::Reset)));
        }
    }

    #[test]
    fn task_marker_uses_named_colors_and_survives_reverse_video_rows() {
        let plain = task_marker(/*unread*/ true, Style::default());
        assert_eq!(
            (plain.content.as_ref(), plain.style.fg),
            ("●", Some(Color::Blue))
        );
        let read = task_marker(/*unread*/ false, Style::default());
        assert_eq!(
            (read.content.as_ref(), read.style.fg),
            ("○", Some(Color::DarkGray))
        );

        // Reverse video paints glyphs with the background, so the colour moves there.
        let selected = task_marker(/*unread*/ true, selection_style());
        assert_eq!(selected.style.bg, Some(Color::Blue));
        assert!(selected.style.add_modifier.contains(Modifier::REVERSED));
    }

    #[test]
    fn hud_workspace_and_hover_styles_never_carry_a_fill() {
        assert_eq!(
            shortcut_hud_style(),
            Style::default().fg(Color::Reset).bg(Color::Reset)
        );

        let quiet = quiet_workspace_style();
        assert_eq!(
            (quiet.fg, quiet.bg),
            (Some(Color::Reset), Some(Color::Reset))
        );
        assert!(quiet.add_modifier.contains(Modifier::DIM));
        assert!(
            quiet
                .sub_modifier
                .contains(Modifier::BOLD | Modifier::REVERSED)
        );

        let hovered = hover_style(Style::default().fg(Color::Green).bold());
        assert_eq!(
            (hovered.fg, hovered.bg),
            (Some(Color::Green), Some(Color::Reset))
        );
        assert!(
            hovered
                .add_modifier
                .contains(Modifier::BOLD | Modifier::UNDERLINED)
        );
    }
}
