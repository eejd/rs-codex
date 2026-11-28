use super::*;
use pretty_assertions::assert_eq;
use ratatui::style::Modifier;

use crate::terminal_palette::with_test_default_colors;
use crate::terminal_probe::DefaultColors;

#[test]
fn rtl_headers_remain_stable_during_the_sweep() {
    with_test_default_colors(
        DefaultColors {
            fg: (240, 240, 240),
            bg: (16, 16, 16),
        },
        || {
            let mut headers = Vec::new();
            for text in [
                "שלום עולם",
                "Checking שָׁלוֹם (test.rs) 123",
                "Checking lines ١٢-٣٤",
                "مرحبا",
            ] {
                let initial = summary_shimmer(text, Duration::ZERO, MotionMode::Animated);
                let sweep = summary_shimmer(
                    text,
                    Duration::from_millis(/*millis*/ 1100),
                    MotionMode::Animated,
                );
                assert_eq!(initial, sweep);
                assert_eq!(
                    initial,
                    crate::motion::shimmer_text(text, MotionMode::Animated)
                );
                headers.push(initial);
            }
            insta::assert_debug_snapshot!(headers);
        },
    );
}

#[test]
fn sweep_ignores_the_sampled_terminal_palette() {
    let day = DefaultColors {
        fg: (16, 16, 16),
        bg: (240, 240, 240),
    };
    let night = DefaultColors {
        fg: (240, 240, 240),
        bg: (16, 16, 16),
    };
    for text in ["Working", "Preparing bootstrap diagnostics", "界e\u{301}界"] {
        // Initial delay, the first sweep, the gap, and the next sweep.
        for ms in [0, 850, 1100, 1350, 3600, 5100] {
            let render = |colors| {
                with_test_default_colors(colors, || {
                    summary_shimmer(text, Duration::from_millis(ms), MotionMode::Animated)
                })
            };
            let spans = render(day);
            assert_eq!(spans, render(night), "{text} at {ms}ms");
            for span in spans {
                assert_eq!(span.style.fg, None);
                assert_eq!(span.style.bg, None);
                assert!(span.style.add_modifier.difference(Modifier::DIM).is_empty());
            }
        }
    }
}

#[test]
fn working_has_a_contiguous_band_that_moves_across_the_label() {
    let highlighted = |ms| {
        summary_shimmer("Working", Duration::from_millis(ms), MotionMode::Animated)
            .iter()
            .map(|span| !span.style.add_modifier.contains(Modifier::DIM))
            .collect::<Vec<_>>()
    };
    let mut centers = Vec::new();
    // Sample two sweeps and the intervening gap at the status row's 32 ms cadence.
    for ms in (0..=5600).step_by(/*step*/ 32) {
        let frame = highlighted(ms);
        let first = frame.iter().position(|on| *on);
        let last = frame.iter().rposition(|on| *on);
        if let (Some(first), Some(last)) = (first, last) {
            assert!(
                frame[first..=last].iter().all(|on| *on),
                "highlight must stay contiguous at {ms}ms: {frame:?}"
            );
            centers.push(first + last);
        }
    }
    assert!(
        centers.windows(2).any(|pair| pair[0] != pair[1]),
        "the highlighted band must move"
    );

    let midpoint = summary_shimmer(
        "Working",
        Duration::from_millis(/*millis*/ 1100),
        MotionMode::Animated,
    );
    let expected = "Working"
        .chars()
        .zip([true, true, false, false, false, true, true])
        .map(|(ch, dimmed)| {
            Span::styled(
                ch.to_string(),
                if dimmed {
                    Style::default().dim()
                } else {
                    Style::default()
                },
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(midpoint, expected);
}

#[test]
fn sweep_preserves_combining_characters_and_emoji_clusters() {
    let text = "e\u{301}👨‍👩‍👧‍👦界";
    let spans = summary_shimmer(text, Duration::ZERO, MotionMode::Animated);
    assert_eq!(
        spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect::<Vec<_>>(),
        vec!["e\u{301}", "👨‍👩‍👧‍👦", "界"]
    );
    assert_eq!(
        summary_shimmer(text, Duration::from_secs(/*secs*/ 1), MotionMode::Reduced),
        vec![Span::from(text.to_owned())]
    );
}
