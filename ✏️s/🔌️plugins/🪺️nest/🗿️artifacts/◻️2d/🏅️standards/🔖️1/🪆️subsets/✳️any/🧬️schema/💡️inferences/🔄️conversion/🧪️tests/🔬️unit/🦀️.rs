//! 🧪️ Borrowed native contour source and engine conversion agree.

use super::*;
use semio_s_plugin_nest_engine::planar::shape::{self, ContourSource, FlattenCursor, FlattenStatus};
use std::cell::Cell;

fn fixture() -> Nest2dContour {
    semio_framework_pack_json::from_json_str(include_str!("../🧫️fixtures/native-contour.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn finish<S: ContourSource>(source: S, checked: bool, budget: usize) -> Option<(Vec<[f64; 2]>, bool)> {
    let mut cursor = if checked { FlattenCursor::checked(source, 0.1) } else { FlattenCursor::display(source, 0.5) };
    while cursor.advance(budget) == FlattenStatus::Pending {}
    cursor.finish()
}

#[test]
fn borrowed_segments_and_stepped_outputs_match_the_engine_conversion() {
    let contour = fixture();
    let engine = engine_contour(&contour);
    let source = DocumentContourSource::new(&contour);
    assert_eq!(source.start(), contour.start);
    for (index, edge) in engine.edges.iter().enumerate() {
        assert_eq!(source.edge(index), Some(*edge));
        assert_eq!(source.edge(index).unwrap().to(), contour.segments[index].to());
    }
    assert_eq!(source.edge(engine.edges.len()), None);
    let expected = shape::flatten(&engine, 0.5);
    assert_eq!(shape::flatten(DocumentContourSource::new(&contour), 0.5), expected);
    for budget in [1, 2, 7] {
        assert_eq!(finish(DocumentContourSource::new(&contour), false, budget), Some(expected.clone()));
        assert_eq!(finish(DocumentContourSource::new(&contour), true, budget), finish(&engine, true, budget));
    }
    assert_eq!(contour, fixture());
}

struct Counted<'a> { inner: DocumentContourSource<'a>, calls: &'a Cell<usize> }
impl ContourSource for Counted<'_> {
    fn start(&self) -> [f64; 2] { self.inner.start() }
    fn edge(&self, index: usize) -> Option<Edge> { self.calls.set(self.calls.get() + 1); self.inner.edge(index) }
}

#[test]
fn source_is_read_only_when_advanced_and_can_be_abandoned() {
    let contour = fixture();
    let reads = Cell::new(0);
    let mut cursor = FlattenCursor::display(Counted { inner: DocumentContourSource::new(&contour), calls: &reads }, 0.5);
    assert_eq!(reads.get(), 0);
    assert_eq!(cursor.advance(0), FlattenStatus::Pending);
    assert_eq!(reads.get(), 0);
    assert_eq!(cursor.advance(1), FlattenStatus::Pending);
    assert_eq!(reads.get(), 1);
    drop(cursor);
    assert_eq!(reads.get(), 1);
    assert_eq!(shape::flatten(DocumentContourSource::new(&contour), 0.5), shape::flatten(&engine_contour(&contour), 0.5));
}


#[test]
fn retained_draft_uses_guarded_anchor_projection_and_matches_batch() {
    use std::sync::Arc;
    use crate::diff::ContourAnchorEdit;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️mutations/🧪️tests/🧫️fixtures/contour-anchor.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case| case.get("after").is_some()) {
        let decode = |key| semio_framework_pack_json::from_json_str::<Nest2dContour>(&case[key].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let contour = decode("before");
        let expected = decode("after");
        let anchor = case["anchor"].as_u64().unwrap() as u32;
        let point = if anchor == 0 { contour.start } else { contour.segments[anchor as usize - 1].to() };
        let replacement = [point[0] + case["delta"][0].as_f64().unwrap(), point[1] + case["delta"][1].as_f64().unwrap()];
        let edit = ContourAnchorEdit::from_drag(&contour, anchor, replacement).unwrap();
        let mut applied = contour.clone();
        assert!(edit.apply(&mut applied));
        assert_eq!(applied, expected);
        let snapshot = Arc::new(Nest2dSnapshot { stock: vec![Nest2dStock { outline: Nest2dStockOutline::Contour(contour), ..Default::default() }], ..Default::default() });
        let source = RetainedStockContourSource::new(snapshot.clone(), 0, &edit).unwrap();
        assert_eq!(source.start(), expected.start);
        for (index, edge) in engine_contour(&expected).edges.iter().enumerate() { assert_eq!(source.edge(index), Some(*edge)); }
        assert_eq!(source.edge(expected.segments.len()), None);
        let mut cursor = FlattenCursor::display(source, 0.5);
        while cursor.advance(1) == FlattenStatus::Pending {
            assert!(cursor.pages().flatten().flatten().all(|coordinate| coordinate.is_finite()));
        }
        let result = cursor.finish().unwrap();
        assert!(result.0.iter().flatten().all(|coordinate| coordinate.is_finite()));
        assert_eq!(result, shape::flatten(&engine_contour(&expected), 0.5));
        let mut checked = FlattenCursor::checked(RetainedStockContourSource::new(snapshot.clone(), 0, &edit).unwrap(), 0.1);
        while checked.advance(2) == FlattenStatus::Pending {}
        assert_eq!(checked.finish(), finish(&engine_contour(&expected), true, 2));
        let source = RetainedStockContourSource::new(snapshot.clone(), 0, &edit).unwrap();
        let mut abandoned = FlattenCursor::display(source, 0.5);
        abandoned.advance(1);
        assert_eq!(Arc::strong_count(&snapshot), 2);
        drop(abandoned);
        assert_eq!(Arc::strong_count(&snapshot), 1);
        let mut stale = edit.clone(); stale.point.expected[0] += 1.0;
        assert!(RetainedStockContourSource::new(snapshot.clone(), 0, &stale).is_none());
        let mut nonfinite = edit.clone(); nonfinite.point.replacement[0] = f64::NAN;
        assert!(RetainedStockContourSource::new(snapshot.clone(), 0, &nonfinite).is_none());
        assert!(RetainedStockContourSource::new(snapshot.clone(), 1, &edit).is_none());
        if let Some(control) = edit.outgoing.or(edit.incoming) {
            let mut forged = edit.clone();
            if let Some(outgoing) = &mut forged.outgoing { outgoing.expected[0] += 1.0; } else { forged.incoming.as_mut().unwrap().expected[0] += 1.0; }
            assert!(control.expected[0].is_finite());
            assert!(RetainedStockContourSource::new(snapshot.clone(), 0, &forged).is_none());
        }
    }
}
