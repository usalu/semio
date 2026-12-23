//! ✍️ The draft of an edited text is painted by the text's own scene node.
use super::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_text_layer, default_drawing_document, identity::DrawingIdentity, DrawingLayerNode};

#[test]
fn draft_nodes_keep_the_paint_of_the_edited_text_and_move_the_glyphs_to_its_anchor() {
    let mut layer = create_drawing_text_layer(DrawingIdentity::admit("typed".to_string().into()).expect("nonempty authored identity"), "Text");
    if let DrawingLayerNode::Text(text) = &mut layer {
        (text.x, text.y) = (10.0, 20.0);
    }
    let mut document = default_drawing_document("draft", None);
    document.layers.push(layer);
    let fill = semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [1.0, 0.0, 0.0, 0.5] };
    let mut nodes = vec![semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode { id: "typed", groups: &[], transform: [2.0, 0.0, 0.0, 2.0, 1.0, 1.0], segments: std::borrow::Cow::Owned(Vec::new()), fill: Some(&fill), stroke: None, opacity: 0.25, blend_mode: "multiply", visible: true, fill_rule: Some("nonzero"), image: None, crop: None }];
    let draft = [PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [4.0, 8.0] }];
    assert!(draft_nodes(&mut nodes, &document, "typed", &draft).unwrap());
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].segments.as_ref(), [PathSegment::Move { to: [10.0, 20.0] }, PathSegment::Line { to: [14.0, 28.0] }]);
    assert_eq!((nodes[0].opacity, nodes[0].blend_mode, nodes[0].transform), (0.25, "multiply", [2.0, 0.0, 0.0, 2.0, 1.0, 1.0]));
    assert_eq!(nodes[0].fill, Some(&fill));
    assert!(!draft_nodes(&mut nodes, &document, "gone", &draft).unwrap());
}
