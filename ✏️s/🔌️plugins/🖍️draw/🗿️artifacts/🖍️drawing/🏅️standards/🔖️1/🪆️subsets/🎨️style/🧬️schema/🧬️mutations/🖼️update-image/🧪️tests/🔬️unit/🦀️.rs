//! 🧪️ Shared image fixtures verify sparse deltas, history, and wire parity.
use semio_framework_test_fixtures::fixture_text;

#[test]
fn image_edits_preserve_history_and_sparse_dimensions() {
    use protocol::{ColdMutation, Mutation};
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../🧫️fixtures/🧬️mutations/🖼️update-image/🔣️.json")).unwrap();
    let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_image_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Image")).to_string().into()).expect("nonempty authored identity"), "Image",fixture["before"]["imageKey"].as_str().unwrap());
    let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Image(image)=&mut layer else{panic!()};image.width=fixture["before"]["width"].as_f64().unwrap();image.height=fixture["before"]["height"].as_f64().unwrap();
    let id=semio_s_artifact_draw_drawing_model::layer_id(&layer).clone();
    let before=semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot{layers:vec![layer].into(),..Default::default()};
    let expected=&fixture["after"];
    let mutation: semio_s_artifact_draw_drawing_mutations::DrawingMutation=semio_s_artifact_draw_drawing_style::update_image::mutation::update_image(id.clone(),expected["imageKey"].as_str().unwrap().into(),expected["width"].as_f64().unwrap(),expected["height"].as_f64().unwrap(),None);
    semio_os_store_test_support::assert_op_line_round_trip(&mutation);
    semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
    let outcome=mutation.diff(&before);assert!(outcome.messages().is_empty());
    let mut after=protocol::apply_diff_cold(outcome.diff(),&before).unwrap();
    let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Image(image)=&after.layers[0] else{panic!()};
    assert_eq!(serde_json::json!({"imageKey":image.image_key.to_string_owner(),"width":image.width,"height":image.height}),serde_json::json!({"imageKey":expected["imageKey"],"width":expected["width"].as_f64().unwrap(),"height":expected["height"].as_f64().unwrap()}));
    for inverse in mutation.inverse(&before).unwrap(){semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&inverse).unwrap();}assert_eq!(after,before);
    let only_width=semio_s_artifact_draw_drawing_style::update_image::mutation::update_image::<semio_s_artifact_draw_drawing_mutations::DrawingMutation>(id.clone(),"before".into(),64.0,128.0,None).diff(&before);let patch=&only_width.diff().layers.as_ref().unwrap().modified[0].patch;
    assert_eq!(patch.image_width,Some(64.0));assert!(patch.image_key.is_none()&&patch.image_height.is_none());
    for invalid in fixture["invalid"].as_array().unwrap(){let mutation: semio_s_artifact_draw_drawing_mutations::DrawingMutation=semio_s_artifact_draw_drawing_style::update_image::mutation::update_image(id.clone(),invalid["imageKey"].as_str().unwrap().into(),invalid["width"].as_f64().unwrap(),invalid["height"].as_f64().unwrap(),None);assert!(!mutation.diff(&before).messages().is_empty());}
}
