//! 🧫️ Caret stops of the engine draft layout against the shared corpus and an independent shaper.
use super::*;
use semio_framework_2d_text_font_catalog::FONT_SOURCES;
use serde_json::Value;

fn corpus() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn offsets(layout: &DraftTextLayout) -> Vec<Vec<u32>> {
    layout.lines.iter().map(|line| line.stops.iter().map(|stop| stop.offset).collect()).collect()
}

#[test]
fn draft_text_layout_shared_corpus() {
    for case in corpus().as_array().unwrap() {
        let typography = case["boxWidth"].as_f64().map(|width| DrawingTextTypography { box_width: Some(width), ..Default::default() });
        let layout = layout_draft_text(case["text"].as_str().unwrap(), DrawingFontFamily::Anta, typography, 16.0).unwrap();
        assert_eq!(serde_json::json!(offsets(&layout)), case["offsets"], "{}", case["name"]);
    }
}

#[test]
fn draft_text_layout_stops_match_an_independent_shaper() {
    let source = FONT_SOURCES.iter().find(|source| source.family == "Anta" && source.id == "latin").unwrap().bytes.0;
    let face = rustybuzz::Face::from_slice(source, 0).unwrap();
    let text = "Wave Type";
    let mut buffer = rustybuzz::UnicodeBuffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let ligatures = ["liga", "clig", "calt"].map(|tag| rustybuzz::Feature::new(ttf_parser::Tag::from_bytes(tag.as_bytes().try_into().unwrap()), 0, ..));
    let shaped = rustybuzz::shape(&face, &ligatures, buffer);
    let scale = 16.0 / f64::from(face.units_per_em());
    let mut pen = 0.0;
    let mut expected = Vec::new();
    for position in shaped.glyph_positions() {
        expected.push(pen);
        pen += f64::from(position.x_advance) * scale;
    }
    expected.push(pen);
    let layout = layout_draft_text(text, DrawingFontFamily::Anta, None, 16.0).unwrap();
    let actual = layout.lines[0].stops.iter().map(|stop| stop.x).collect::<Vec<_>>();
    assert_eq!(actual.len(), expected.len());
    assert!(actual.iter().zip(&expected).all(|(a, b)| (a - b).abs() < 0.05), "{actual:?} {expected:?}");
    assert!(!layout.segments.is_empty());
}

#[test]
fn draft_text_layout_centers_on_the_anchor() {
    let typography = DrawingTextTypography { align: Some(semio_s_artifact_draw_drawing_model::typography::TextAlignment::Center), ..Default::default() };
    let layout = layout_draft_text("abc", DrawingFontFamily::Anta, Some(typography), 16.0).unwrap();
    let stops = &layout.lines[0].stops;
    assert!((stops[0].x + stops[stops.len() - 1].x).abs() < 0.05);
}

#[test]
fn draft_text_layout_runs_the_engine_only_for_changed_paragraphs() {
    let lay = |text: &str| layout_draft_text(text, DrawingFontFamily::Anta, None, 16.0).unwrap();
    let rest = (0..40).map(|index| format!("paragraph number {index}")).collect::<Vec<_>>().join("\n");
    let whole = lay(&format!("first\n{rest}"));
    let typed_at_the_end = lay(&format!("first\n{rest}!"));
    let typed_at_the_start = lay(&format!("first!\n{rest}!"));
    let unchanged = lay(&format!("first!\n{rest}!"));
    assert!(typed_at_the_end.turns > 0 && typed_at_the_end.turns * 20 < whole.turns, "{} of {}", typed_at_the_end.turns, whole.turns);
    assert!(typed_at_the_start.turns > 0 && typed_at_the_start.turns * 20 < whole.turns, "{} of {}", typed_at_the_start.turns, whole.turns);
    assert_eq!(unchanged.turns, 0);
    assert_eq!(unchanged.segments, typed_at_the_start.segments);
    assert_eq!(unchanged.lines, typed_at_the_start.lines);
}

#[test]
fn draft_text_layout_refuses_a_draft_beyond_its_limit() {
    assert!(layout_draft_text(&"a".repeat(DRAFT_TEXT_BYTES + 1), DrawingFontFamily::Anta, None, 16.0).is_err());
}

#[test]
fn draft_text_on_a_straight_path_stands_the_straight_draft_on_it() {
    use semio_s_artifact_draw_drawing_model::text_path::{measure_vertex, DrawingTextPath, DrawingTextPathSide};
    let straight = layout_draft_text("abc", DrawingFontFamily::Anta, None, 16.0).unwrap();
    let mut line = vec![measure_vertex(&[], [0.0, 100.0], true, [1.0, 0.0])];
    line.push(measure_vertex(&line, [1000.0, 100.0], false, [1.0, 0.0]));
    let path = DrawingTextPath { layer_id: Default::default(), start_offset: 50.0, side: DrawingTextPathSide::Left };
    let curved = draft_text_on_path(&straight, &line, &path, [3.0, 4.0], 16.0);
    for (stop, flat) in curved.lines[0].stops.iter().zip(&straight.lines[0].stops) {
        let [x, y, tx, ty] = stop.frame.unwrap();
        assert!((x - (50.0 + flat.x - 3.0)).abs() < 1e-9 && (y - (100.0 - 16.0 - 4.0)).abs() < 1e-9 && (tx, ty) == (1.0, 0.0), "{stop:?}");
    }
    let moved = semio_s_artifact_draw_drawing_geometry::transform_path_by_matrix(&straight.segments, [1.0, 0.0, 0.0, 1.0, 50.0 - 3.0, 100.0 - 16.0 - 4.0]);
    assert_eq!(curved.segments.len(), moved.len());
    let end = |segment: &PathSegment| match segment { PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } => Some(*to), _ => None };
    for (actual, expected) in curved.segments.iter().zip(&moved) {
        if let (Some(a), Some(b)) = (end(actual), end(expected)) {
            assert!((a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6, "{a:?} {b:?}");
        }
    }
}
