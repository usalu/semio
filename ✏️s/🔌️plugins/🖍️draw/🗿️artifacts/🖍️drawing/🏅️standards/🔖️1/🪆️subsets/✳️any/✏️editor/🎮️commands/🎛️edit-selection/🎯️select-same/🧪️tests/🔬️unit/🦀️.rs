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

#[test]
fn painted_stroke_selection_uses_authored_paint_instead_of_fallback_color() {
    use semio_s_artifact_draw_drawing_model::{stroke::{StrokeCap, StrokeJoin}, StrokeStyle};
    let make = |id: &str, fallback: [f64; 4], asset: Option<&str>| {
        let mut layer = block(id, 1.0);
        let mut stroke = StrokeStyle::solid(fallback, 2.0, StrokeCap::Round, StrokeJoin::Round);
        stroke.paint = asset.map(|asset| FillStyle::Pattern { asset: asset.into(), width: 10.0, height: 10.0, transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: None });
        layer_base_mut(&mut layer).attributes.stroke = Some(stroke);
        layer
    };
    let black = [0.0, 0.0, 0.0, 1.0];
    let white = [1.0, 1.0, 1.0, 1.0];
    let document = DrawingSnapshot { id: "painted-stroke-selection".into(), layers: vec![make("pattern-a", black, Some("a")), make("pattern-a-copy", white, Some("a")), make("pattern-b", black, Some("b")), make("solid", black, None)].into(), ..Default::default() };
    assert_eq!(plan(&document, &["pattern-a".into()], Criterion::Stroke), ["pattern-a", "pattern-a-copy"]);
    assert_eq!(plan(&document, &["pattern-a".into()], Criterion::Appearance), ["pattern-a", "pattern-a-copy"]);
    assert_eq!(plan(&document, &["solid".into()], Criterion::Stroke), ["solid"]);
}

#[test]
fn pattern_opacity_participates_in_fill_and_stroke_selection() {
    use semio_s_artifact_draw_drawing_model::{stroke::{StrokeCap, StrokeJoin}, StrokeStyle};
    let make = |id: &str, opacity: Option<f64>| {
        let mut layer = block(id, 1.0);
        let fill = FillStyle::Pattern { asset: "tile".into(), width: 10.0, height: 10.0, transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity };
        let mut stroke = StrokeStyle::solid([0.0, 0.0, 0.0, 1.0], 2.0, StrokeCap::Round, StrokeJoin::Round);
        stroke.paint = Some(fill.clone());
        let base = layer_base_mut(&mut layer);
        base.attributes.fill = Some(fill);
        base.attributes.stroke = Some(stroke);
        layer
    };
    let document = DrawingSnapshot { id: "pattern-opacity".into(), layers: vec![make("implicit", None), make("opaque", Some(1.0)), make("half", Some(0.5)), make("clear", Some(0.0))].into(), ..Default::default() };
    assert_eq!(plan(&document, &["implicit".into()], Criterion::Fill), ["implicit", "opaque"]);
    assert_eq!(plan(&document, &["implicit".into()], Criterion::Stroke), ["implicit", "opaque"]);
    assert_eq!(plan(&document, &["half".into()], Criterion::Appearance), ["half"]);
}
