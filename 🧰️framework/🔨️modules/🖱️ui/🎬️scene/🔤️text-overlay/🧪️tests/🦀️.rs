//! 🧫️ The shared text-overlay corpus across renderer implementations.
use super::*;
use serde_json::Value;

fn corpus() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn numbers<const N: usize>(value: &Value) -> [f64; N] {
    std::array::from_fn(|index| value[index].as_f64().unwrap())
}

#[test]
fn text_overlay_geometry_shared_fixtures() {
    let corpus = corpus();
    let base: TextOverlay = serde_json::from_value(corpus["overlay"].clone()).unwrap();
    for case in corpus["placements"].as_array().unwrap() {
        let overlay = TextOverlay { transform: numbers(&case["transform"]), ..base.clone() };
        assert_eq!(overlay.placement(numbers(&case["camera"]), numbers(&case["viewport"])), numbers::<6>(&case["expected"]), "{}", case["name"]);
    }
}

#[test]
fn text_overlay_value_and_serde_records_agree() {
    let overlay: TextOverlay = serde_json::from_value(corpus()["overlay"].clone()).unwrap();
    let value = semio_framework_value::ToValue::to_value(&overlay);
    assert_eq!(<TextOverlay as semio_framework_value::FromValue>::from_value(value).unwrap(), overlay);
}

#[test]
fn text_overlay_session_shared_fixtures() {
    for case in corpus()["sessions"].as_array().unwrap() {
        let mut session = TextOverlaySession::default();
        let mut events = Vec::new();
        for step in case["steps"].as_array().unwrap() {
            if let Some(published) = step.get("sync") {
                let overlay: Option<TextOverlay> = serde_json::from_value(published.clone()).unwrap();
                events.extend(session.sync(overlay.as_ref()));
            } else if let Some(value) = step["input"].as_str() {
                events.extend(session.input(value));
            } else if let Some(key) = step["chord"].as_str() {
                events.extend(session.chord(key));
            } else if step.get("escape").is_some() {
                events.extend(session.escape());
            } else if let Some(selection) = step.get("select") {
                let [anchor, head] = numbers::<2>(selection);
                session.select(anchor as u32, head as u32);
            } else {
                events.extend(session.commit());
            }
        }
        assert_eq!(serde_json::to_value(events).unwrap(), case["expected"], "{}", case["name"]);
    }
}

#[test]
fn text_overlay_line_builder_shared_fixtures() {
    let corpus = corpus();
    let number = |value: &Value| value.as_f64().unwrap();
    let cluster = |row: &Value| TextOverlayCluster { start: number(&row["start"]) as usize, end: number(&row["end"]) as usize, line: (0, number(&row["line"]) as usize), x: number(&row["x"]), advance: number(&row["advance"]), top: number(&row["top"]), height: number(&row["height"]), frame: row.get("frame").map(numbers::<4>) };
    let home = TextOverlayCluster { start: 0, end: 0, line: (0, 0), x: 0.0, advance: 0.0, top: 0.0, height: 20.0, frame: None };
    for case in corpus["builds"].as_array().unwrap() {
        let clusters: Vec<_> = case["clusters"].as_array().unwrap().iter().map(cluster).collect();
        let lines = text_overlay_lines(case["value"].as_str().unwrap(), &clusters, home);
        let expected: Vec<TextOverlayLine> = serde_json::from_value(case["lines"].clone()).unwrap();
        assert_eq!(lines, expected, "{}", case["name"]);
    }
    for case in corpus["carries"].as_array().unwrap() {
        assert_eq!(f64::from(text_overlay_carry(case["before"].as_str().unwrap(), case["after"].as_str().unwrap(), number(&case["offset"]) as u32)), number(&case["expected"]), "{case}");
    }
}

fn layout() -> Vec<TextOverlayLine> {
    serde_json::from_value(corpus()["layout"].clone()).unwrap()
}

#[test]
fn text_overlay_caret_geometry_shared_fixtures() {
    let (corpus, lines) = (corpus(), layout());
    let number = |value: &Value| value.as_f64().unwrap();
    for case in corpus["carets"].as_array().unwrap() {
        let caret = text_overlay_caret(&lines, number(&case["offset"]) as u32).unwrap();
        assert_eq!((caret.line as f64, caret.x), (number(&case["line"]), number(&case["x"])), "{case}");
    }
    for case in corpus["points"].as_array().unwrap() {
        assert_eq!(f64::from(text_overlay_offset_at(&lines, numbers(&case["point"]))), number(&case["offset"]), "{case}");
    }
    for case in corpus["verticals"].as_array().unwrap() {
        assert_eq!(f64::from(text_overlay_vertical(&lines, number(&case["offset"]) as u32, number(&case["delta"]) as isize, number(&case["goal"]))), number(&case["expected"]), "{case}");
    }
    for case in corpus["selections"].as_array().unwrap() {
        let rectangles = text_overlay_selection(&lines, number(&case["from"]) as u32, number(&case["to"]) as u32);
        assert_eq!(rectangles, case["expected"].as_array().unwrap().iter().map(numbers::<4>).collect::<Vec<_>>(), "{case}");
    }
}

#[test]
fn text_overlay_curved_geometry_shared_fixtures() {
    let corpus = corpus();
    let curve = &corpus["curve"];
    let lines: Vec<TextOverlayLine> = serde_json::from_value(curve["lines"].clone()).unwrap();
    let number = |value: &Value| value.as_f64().unwrap();
    let point = |value: &Value| numbers::<2>(value);
    for case in curve["carets"].as_array().unwrap() {
        assert_eq!(text_overlay_caret_segment(&lines, number(&case["offset"]) as u32).unwrap(), [point(&case["segment"][0]), point(&case["segment"][1])], "{case}");
    }
    for case in curve["points"].as_array().unwrap() {
        assert_eq!(f64::from(text_overlay_offset_at(&lines, point(&case["point"]))), number(&case["offset"]), "{case}");
    }
    for case in curve["selections"].as_array().unwrap() {
        let pieces = text_overlay_selection_pieces(&lines, number(&case["from"]) as u32, number(&case["to"]) as u32);
        let expected = case["expected"].as_array().unwrap().iter().map(|piece| std::array::from_fn::<_, 4, _>(|corner| point(&piece[corner]))).collect::<Vec<_>>();
        assert_eq!(pieces, expected, "{case}");
    }
    for case in curve["verticals"].as_array().unwrap() {
        assert_eq!(f64::from(text_overlay_vertical(&lines, number(&case["offset"]) as u32, number(&case["delta"]) as isize, number(&case["goal"]))), number(&case["expected"]), "{case}");
    }
    assert!(text_overlay_distance(&lines, [10.0, 5.0]).unwrap() < 1e-9 && text_overlay_distance(&layout(), [10.0, 5.0]).is_none());
}

#[test]
fn text_overlay_field_shared_fixtures() {
    for case in corpus()["edits"].as_array().unwrap() {
        let mut field = TextOverlayField::new(case["value"].as_str().unwrap());
        for step in case["steps"].as_array().unwrap() {
            let text = step[1].as_str().unwrap_or_default();
            let offset = step[1].as_u64().unwrap_or_default() as u32;
            match step[0].as_str().unwrap() {
                "insert" => assert!(field.insert(text)),
                "backspace" => field.delete(false, false, &[]),
                "wordBackspace" => field.delete(false, true, &[]),
                "motion" => field.motion(TextOverlayMotion::WordLeft, step[2].as_bool().unwrap(), &[]),
                "word" => field.select_word(offset),
                "paragraph" => field.select_paragraph(offset),
                "compose" => field.compose(text),
                "composed" => assert!(field.composed(text)),
                "all" => field.select_all(),
                "cut" => drop(field.cut()),
                "undo" => field.undo(),
                "redo" => field.redo(),
                other => panic!("unknown step {other}"),
            }
        }
        assert_eq!(field.value(), case["expected"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(serde_json::json!([field.selection().0, field.selection().1]), case["selection"], "{}", case["name"]);
    }
}

#[test]
fn text_overlay_field_refuses_what_passes_its_limit_as_a_whole() {
    let mut field = TextOverlayField::new("Hi ").limited(Some(6));
    assert!(!field.insert("pasted"));
    assert!(field.insert("ü!"), "three free bytes hold two scalars");
    assert_eq!(field.value(), "Hi ü!");
    field.compose("abc");
    assert!(!field.composed("abc"));
    assert_eq!(field.value(), "Hi ü!");
    field.undo();
    assert_eq!(field.value(), "Hi ");
}
