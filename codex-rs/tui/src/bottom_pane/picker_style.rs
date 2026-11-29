//! Shared visual tokens and overflow hints for the picker component.
//!
//! Every style is a terminal palette entry or an attribute, never a colour derived from the
//! sampled default foreground/background, so a light/dark flip cannot leave it stale.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Widget;

use super::selection_popup_common::RenderedRows;
use ratatui::style::Color;

/// The shared picker can blend into the transcript or form a shaded browser panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PickerSurface {
    #[default]
    Terminal,
    Panel,
}

/// Selected picker rows use the ANSI accent in bold on the terminal-default background, so a
/// light/dark flip cannot strand a fill behind them.
pub(crate) fn selection_style() -> Style {
    crate::style::accent_style().bg(Color::Reset).not_dim()
}

/// Active tab: bold and underlined in the terminal-default colours, with no sampled fill.
pub(crate) fn active_tab_style() -> Style {
    Style::default()
        .fg(Color::Reset)
        .bg(Color::Reset)
        .bold()
        .not_dim()
        .underlined()
}

/// Draw overflow hints against the background already painted beneath each cell.
pub(super) fn render_scroll_indicators(area: Rect, buf: &mut Buffer, rendered: RenderedRows) {
    if area.height < 3 || area.width == 0 {
        return;
    }
    for (visible, symbol, y) in [
        (rendered.has_above, "↑", area.y),
        (rendered.has_below, "↓", area.bottom() - 1),
    ] {
        if visible {
            Line::from(symbol)
                .fg(crate::style::accent_color())
                .render(Rect::new(area.x, y, /*width*/ 1, /*height*/ 1), buf);
        }
    }
}
