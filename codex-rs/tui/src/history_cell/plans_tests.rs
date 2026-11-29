use super::*;
use pretty_assertions::assert_eq;

#[test]
fn finalized_plan_reuses_rendered_transcript_lines() {
    let cell = new_proposed_plan("1. Inspect **markdown**".to_string(), Path::new("/tmp"));
    let width = 48;

    assert_eq!(
        visible_lines(cell.transcript_hyperlink_lines(width)),
        cell.display_lines(width)
    );
    cell.rendered_lines
        .cached
        .lock()
        .expect("render cache lock")
        .as_mut()
        .expect("render cache should be populated")
        .1 = vec![HyperlinkLine::from("cached")];

    assert_eq!(
        visible_lines(cell.transcript_hyperlink_lines(width)),
        vec![Line::from("cached")]
    );
}

#[test]
fn finalized_plan_file_citation_renders_as_local_path_snapshot() {
    let cwd = std::env::temp_dir();
    let output = cwd.join("Quarterly Report.xlsx").display().to_string();
    let plan = new_proposed_plan(
        format!(
            "- :codex-file-citation{{path=\"{output}\" purpose=\"output\" artifact_kind=\"workbook\"}}\n"
        ),
        &cwd,
    );

    let rendered = ratatui::text::Text::from(plan.display_lines(/*width*/ 80));

    insta::assert_snapshot!(rendered, @"• Proposed Plan\n \n \n  • Quarterly Report.xlsx");
}

fn rendered_cells(cell: &dyn HistoryCell, width: u16) -> ratatui::buffer::Buffer {
    use ratatui::widgets::Widget as _;

    let lines = cell.display_lines(width);
    let area = ratatui::layout::Rect::new(
        /*x*/ 0,
        /*y*/ 0,
        width,
        u16::try_from(lines.len()).expect("cell height"),
    );
    let mut buf = ratatui::buffer::Buffer::empty(area);
    ratatui::widgets::Paragraph::new(lines).render(area, &mut buf);
    buf
}

#[test]
fn message_and_plan_cells_ignore_the_sampled_terminal_palette() {
    let render = |colors| {
        crate::terminal_palette::with_test_default_colors(colors, || {
            let plan = new_proposed_plan("1. Inspect **markdown**".to_string(), Path::new("/tmp"));
            let user = new_user_prompt(
                "hello there".to_string(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            );
            [rendered_cells(&plan, 48), rendered_cells(&user, 48)]
        })
    };
    let day = render(crate::terminal_probe::DefaultColors {
        fg: (0x37, 0x60, 0xbf),
        bg: (0xe1, 0xe2, 0xe7),
    });
    let night = render(crate::terminal_probe::DefaultColors {
        fg: (0xc0, 0xca, 0xf5),
        bg: (0x1a, 0x1b, 0x26),
    });

    assert_eq!(
        day, night,
        "message and plan cells must not depend on the sampled default colours"
    );
    for buf in &day {
        assert!(
            buf.content()
                .iter()
                .all(|cell| cell.bg == ratatui::style::Color::Reset),
            "message and plan cells must not carry a fill that a palette flip would leave stale"
        );
    }
}
