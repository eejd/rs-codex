//! Compact shortcut labels stay uniformly emphasized above secondary descriptions.

use super::*;
use pretty_assertions::assert_eq;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Modifier;
use ratatui::widgets::Paragraph;

#[test]
fn modifier_combinations_stay_compact_inside_chords() {
    let cases = [
        (KeyModifiers::CONTROL, "⌃t"),
        (KeyModifiers::ALT, "⌥t"),
        (KeyModifiers::CONTROL | KeyModifiers::SHIFT, "⌃⇧t"),
        (KeyModifiers::CONTROL | KeyModifiers::ALT, "⌃⌥t"),
        (KeyModifiers::SUPER, "⌘t"),
    ];
    for (modifiers, expected) in cases {
        let prefix = KeyBinding::new(KeyCode::Char('t'), modifiers);
        let chord = ShortcutHint::Chord {
            prefix,
            completion: plain(KeyCode::Enter),
        };
        assert_eq!(
            (prefix.display_label(), chord.display_label()),
            (expected.to_owned(), format!("{expected} enter")),
        );
    }
}

#[test]
fn hint_cells_use_terminal_default_colours_across_terminal_palettes() {
    for (name, fg, bg) in [
        ("light", (32, 32, 32), (255, 255, 255)),
        ("dark", (240, 240, 240), (18, 20, 30)),
        ("low contrast", (255, 255, 255), (255, 255, 255)),
    ] {
        crate::terminal_palette::with_test_default_colors(
            crate::terminal_probe::DefaultColors { fg, bg },
            || {
                let keys = "ctrl+o t/f4";
                let hint = crate::footer_hint::shortcut(keys, "inspect activity");
                let width = hint.width();
                let mut terminal =
                    Terminal::new(TestBackend::new(/*width*/ 32, /*height*/ 1)).unwrap();
                terminal
                    .draw(|frame| {
                        frame.render_widget(
                            Paragraph::new(hint).style(
                                Style::default()
                                    .fg(Color::Green)
                                    .bg(crate::terminal_palette::rgb_color(bg))
                                    .bold()
                                    .dim(),
                            ),
                            frame.area(),
                        );
                    })
                    .unwrap();
                let cells = &terminal.backend().buffer().content[..width];
                assert_eq!(
                    cells[..keys.len()]
                        .iter()
                        .map(|cell| (cell.fg, cell.modifier))
                        .collect::<Vec<_>>(),
                    vec![(Color::Reset, Modifier::BOLD); keys.len()],
                    "{name}"
                );
                assert_eq!(
                    cells[keys.len()..]
                        .iter()
                        .map(|cell| (cell.fg, cell.modifier))
                        .collect::<Vec<_>>(),
                    vec![(Color::Reset, Modifier::DIM); width - keys.len()],
                    "{name}"
                );
            },
        );
    }
}
