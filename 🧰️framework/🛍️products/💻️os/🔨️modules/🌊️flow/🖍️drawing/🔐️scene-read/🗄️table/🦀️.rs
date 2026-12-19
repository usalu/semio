//! 🗄️ Table-driven check that every stored drawing kind reads as exactly its portable projection. See [`super`].

use super::*;

#[test]
fn stored_kinds_project_only_their_own_portable_view() {
    let mut store = DrawingStore::new();
    let rect = store.rect(1.0, 2.0, 3.0, 4.0).unwrap();
    let filled = store.set_fill(&rect, FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] }).unwrap();
    let gradient = store.set_fill(&rect, FillStyle::LinearGradient { x1: 0.0, y1: 0.0, x2: 1.0, y2: 1.0, stops: Vec::new() }).unwrap();
    let text = store.text(0.0, 0.0, "t", 12.0, DrawingFontFamily::Anta).unwrap();
    let circle = store.circle(0.0, 0.0, 1.0).unwrap();
    let rows = [(&rect, true), (&filled, true), (&gradient, false), (&text, false), (&circle, false)];
    for (handle, portable) in rows {
        assert_eq!(store.rectangle_projection(handle).is_some(), portable);
    }
    assert_eq!(store.rectangle_projection(&filled).unwrap().fill, Some([1.0, 0.0, 0.0, 1.0]));
    assert_eq!(encode_rectangle_projection(store.rectangle_projection(&gradient)), "");
}
