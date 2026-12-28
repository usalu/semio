//! 🧪️ Anchor alignment over a document.
use super::*;
use semio_s_artifact_draw_drawing_model::default_drawing_document;

#[test]
fn selected_anchors_meet_in_one_edit_and_stay_selected() {
    let mut document = default_drawing_document("anchors", None);
    let segments = vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [10.0, 4.0] }, PathSegment::Line { to: [20.0, 11.0] }];
    let Some(DrawingLayerNode::Path(path)) = document.layers.first().cloned() else { panic!("the initial layer is a path") };
    let id = path.base.id.to_string_owner();
    document.layers = vec![DrawingLayerNode::Path(semio_s_artifact_draw_drawing_model::DrawingPathBody { base: path.base, segments: segments.clone().into() })].into();
    let geometry = points::geometry_id(&segments).expect("finite geometry");
    let chosen = (0..3).map(|index| points::point_id(&id, &geometry, index, PathPoint::Anchor).expect("a short id")).collect::<Vec<_>>();
    let (axes, target) = arrangement("alignAnchorsTop").unwrap();
    let (mutations, selected) = plan(&document, &[id], &chosen, axes, target).unwrap();
    assert_eq!(mutations.len(), 1);
    assert_eq!(selected.len(), 3);
    assert_ne!(selected, chosen, "the selection is bound to the new geometry");
}
