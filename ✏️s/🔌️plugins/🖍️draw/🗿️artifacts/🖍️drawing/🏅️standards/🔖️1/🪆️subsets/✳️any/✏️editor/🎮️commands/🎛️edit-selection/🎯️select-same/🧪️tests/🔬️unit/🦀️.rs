//! 🧪️ "Select same" over a document.
use super::*;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::{create_drawing_shape_layer_rect, layer_base_mut};

fn block(id: &str, opacity: f64) -> DrawingLayerNode {
    let mut layer = create_drawing_shape_layer_rect(DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity"), id);
    layer_base_mut(&mut layer).id = id.into();
    layer_base_mut(&mut layer).opacity = opacity;
    layer
}

#[test]
fn layers_of_the_same_opacity_are_selected_and_locked_ones_are_not() {
    let mut locked = block("locked", 0.5);
    layer_base_mut(&mut locked).locked = true;
    let document = DrawingSnapshot { id: "select-same".into(), layers: vec![block("half", 0.5), block("whole", 1.0), block("other-half", 0.5), locked].into(), ..Default::default() };
    assert_eq!(plan(&document, &["half".into()], criterion("selectSameOpacity").unwrap()), ["half", "other-half"]);
    assert_eq!(plan(&document, &["half".into()], Criterion::Font), Vec::<String>::new());
}
