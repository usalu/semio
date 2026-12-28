//! 📋️ The registered paste verb places copies in world space, gives them new identities, orders them and undoes as one edit.
use super::*;
use semio_framework_value::{DslValue, ToValue};
use semio_framework_value::paged::Utf8Text;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::{copy, world};
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::{create_drawing_boolean_layer, create_drawing_group_layer, create_drawing_image_layer, create_drawing_shape_layer_rect, find_drawing_layer, flatten_drawing_layers, layer_base, layer_base_mut, DrawingImageAsset, DrawingLayerNode};

fn identity(id: &str) -> DrawingIdentity {
    DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity")
}
fn shape(id: &str) -> DrawingLayerNode {
    let mut shape = create_drawing_shape_layer_rect(identity(id), id);
    layer_base_mut(&mut shape).id = id.into();
    shape
}
fn group(id: &str, children: Vec<DrawingLayerNode>) -> DrawingLayerNode {
    let mut group = create_drawing_group_layer(identity(id), id);
    layer_base_mut(&mut group).id = id.into();
    let DrawingLayerNode::Group(body) = &mut group else { unreachable!() };
    body.children = children.into();
    group
}
fn boolean(id: &str, operation: &str, operands: &[&str]) -> DrawingLayerNode {
    let mut boolean = create_drawing_boolean_layer(identity(id), id, operation, operands.iter().map(|operand| (*operand).into()).collect::<Vec<_>>().into());
    layer_base_mut(&mut boolean).id = id.into();
    boolean
}
fn drawing(layers: Vec<DrawingLayerNode>) -> DrawingSnapshot {
    DrawingSnapshot { id: "document".into(), layers: layers.into(), ..Default::default() }
}
fn ids(document: &DrawingSnapshot) -> std::collections::BTreeSet<String> {
    flatten_drawing_layers(&document.layers).into_iter().map(|node| layer_base(node).id.to_string_owner()).collect()
}
fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../../✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()
}

/// 📋️ Pastes `ids` of `source` with the given placement arguments and returns the document and its new selection.
async fn paste(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta, source: &DrawingSnapshot, copied: &[&str], mut args: Vec<(String, DslValue)>) -> (DrawingSnapshot, Vec<String>) {
    let fragment = copy(source, &copied.iter().map(|id| id.to_string()).collect::<Vec<_>>()).unwrap();
    args.push(("fragment".into(), fragment.to_value()));
    reserved_clipboard(app, "paste", Some(DslValue::Object(args)), meta).await;
    (app.snapshot().unwrap(), selected_strokes(app).await)
}
async fn undo(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta) -> DrawingSnapshot {
    artifact_laws::settle_history_verb(&mut app.0, "undo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    app.snapshot().unwrap()
}
fn close(mut app: DrawingAppFixture) {
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    assert!(app.close_terminal_is_empty());
}
fn position(value: &serde_json::Value) -> Vec<(String, DslValue)> {
    value.as_array().map(|values| vec![("position".to_string(), DslValue::Array(values.iter().map(|value| DslValue::float(value.as_f64().unwrap())).collect()))]).unwrap_or_default()
}

#[semio_framework_async_macros::async_test]
async fn pasted_dependencies_get_new_identities_every_time() {
    let before = drawing(vec![shape("a"), shape("b"), boolean("result", "difference", &["a", "b"])]);
    let (mut app, meta) = inline_selection_app().await;
    load_drawing_fixture(&mut app, &before).await;
    let mut selections = Vec::new();
    for _ in 0..2 {
        let (pasted, selected) = paste(&mut app, &meta, &before, &["result"], vec![("position".into(), DslValue::Array(vec![DslValue::float(0.0); 3]))]).await;
        assert_eq!(selected.len(), 1);
        let Some(DrawingLayerNode::Boolean(body)) = find_drawing_layer(&pasted, &selected[0]) else { panic!("a pasted Boolean") };
        for operand in &body.children {
            assert!(find_drawing_layer(&pasted, operand).is_some());
            assert!(!operand.eq_str("a") && !operand.eq_str("b"));
        }
        selections.push(selected[0].clone());
    }
    assert_ne!(selections[0], selections[1]);
    assert_eq!(ids(&app.snapshot().unwrap()).len(), 9);
    undo(&mut app, &meta).await;
    assert_eq!(undo(&mut app, &meta).await, before);
    close(app);
}

#[semio_framework_async_macros::async_test]
async fn pasted_world_placement_matches_the_neutral_fixture() {
    let mut child = shape("child");
    layer_base_mut(&mut child).transform.x = 10.0;
    layer_base_mut(&mut child).transform.y = 10.0;
    let mut parent = group("parent", vec![child]);
    let transform = &mut layer_base_mut(&mut parent).transform;
    (transform.x, transform.y, transform.scale_x, transform.scale_y) = (10.0, 10.0, 2.0, 3.0);
    let source = drawing(vec![parent]);
    let mut target = group("target", Vec::new());
    let transform = &mut layer_base_mut(&mut target).transform;
    (transform.x, transform.y, transform.rotation, transform.scale_x, transform.scale_y, transform.shear) = (-7.0, 8.0, 0.4, 1.7, -0.5, 0.8);
    let before = drawing(vec![target]);
    for case in fixture()["placements"].as_array().unwrap() {
        let (mut app, meta) = inline_selection_app().await;
        load_drawing_fixture(&mut app, &before).await;
        let mut args = position(&case["position"]);
        args.push(("parentId".into(), DslValue::String("target".into())));
        let (pasted, selected) = paste(&mut app, &meta, &source, &["child"], args).await;
        let matrix = world(&pasted, &selected[0]).unwrap();
        let expected: [f64; 2] = serde_json::from_value(case["expected"].clone()).unwrap();
        for (actual, expected) in [(matrix[4], expected[0]), (matrix[5], expected[1]), (matrix[0], 2.0), (matrix[3], 3.0)] {
            assert!((actual - expected).abs() < 1e-10, "{}: {actual} != {expected}", case["name"]);
        }
        assert_eq!(undo(&mut app, &meta).await, before);
        close(app);
    }
}

#[semio_framework_async_macros::async_test]
async fn pasted_boolean_operands_keep_their_displacement_under_a_new_parent() {
    let expected = fixture()["booleanPlacements"][0].clone();
    let mut a = shape("a");
    layer_base_mut(&mut a).transform.x = 3.0;
    let mut b = shape("b");
    layer_base_mut(&mut b).transform.x = 5.0;
    let mut result = boolean("result", "union", &["a", "b"]);
    layer_base_mut(&mut result).transform.x = 7.0;
    let mut parent = group("parent", vec![a, b, result]);
    let transform = &mut layer_base_mut(&mut parent).transform;
    (transform.x, transform.scale_x) = (100.0, 2.0);
    let source = drawing(vec![parent]);
    let mut target = group("target", Vec::new());
    let transform = &mut layer_base_mut(&mut target).transform;
    (transform.x, transform.scale_x) = (-31.0, 3.0);
    let before = drawing(vec![target]);
    let (mut app, meta) = inline_selection_app().await;
    load_drawing_fixture(&mut app, &before).await;
    let (pasted, selected) = paste(&mut app, &meta, &source, &["result"], vec![("position".into(), DslValue::Array(vec![DslValue::float(0.0); 3])), ("parentId".into(), DslValue::String("target".into()))]).await;
    let Some(DrawingLayerNode::Boolean(body)) = find_drawing_layer(&pasted, &selected[0]) else { panic!("a pasted Boolean") };
    let local = semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&body.base.transform);
    assert!((local[4] - expected["expectedLocal"][4].as_f64().unwrap()).abs() < 1e-10);
    assert_eq!(undo(&mut app, &meta).await, before);
    close(app);
}

/// 🖼️ Pasted markup with embedded pictures: every image layer finds its asset, and equal pictures share one.
#[semio_framework_async_macros::async_test]
async fn pasted_markup_with_embedded_pictures_keeps_their_assets() {
    let markup = |shade: u8| {
        let asset = semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(2, 2, vec![[shade, 0, 0, 255]; 4]).unwrap();
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><image id="a.png" width="4" height="4" href="{}"/></svg>"#, semio_s_artifact_draw_drawing_model::picture_pixels::data_uri(&asset))
    };
    let fragment = DslValue::object([("schema".to_string(), DslValue::String("text.plain".into())), ("dslText".to_string(), DslValue::String(markup(10))), ("dslTexts".to_string(), DslValue::Array(vec![DslValue::String(markup(200)), DslValue::String(markup(10))]))]);
    let (mut app, meta) = inline_selection_app().await;
    load_drawing_fixture(&mut app, &drawing(Vec::new())).await;
    reserved_clipboard(&mut app, "paste", Some(DslValue::Object(vec![("fragment".into(), fragment)])), &meta).await;
    let pasted = app.snapshot().unwrap();
    let mut pending: Vec<&DrawingLayerNode> = pasted.layers.iter().collect();
    let mut pictures = 0;
    while let Some(layer) = pending.pop() {
        match layer {
            DrawingLayerNode::Image(image) => {
                assert!(pasted.assets.get(&image.image_key).is_some(), "the asset of a pasted picture is in the drawing");
                pictures += 1;
            }
            DrawingLayerNode::Group(group) => pending.extend(group.children.iter()),
            _ => {}
        }
    }
    assert_eq!((pictures, pasted.assets.len()), (3, 2));
    close(app);
}

#[semio_framework_async_macros::async_test]
async fn pasted_images_bring_their_asset_and_undo_takes_it_back() {
    let asset: DrawingImageAsset = serde_json::from_value(fixture()["asset"].clone()).unwrap();
    let mut image = create_drawing_image_layer(identity("image"), "image", "bitmap");
    layer_base_mut(&mut image).id = "image".into();
    let source = DrawingSnapshot { assets: semio_framework_value::paged::PagedMap::try_from_entries([("bitmap".into(), asset.clone())]).unwrap(), ..drawing(vec![image]) };
    let before = drawing(Vec::new());
    let (mut app, meta) = inline_selection_app().await;
    load_drawing_fixture(&mut app, &before).await;
    let (pasted, selected) = paste(&mut app, &meta, &source, &["image"], Vec::new()).await;
    let Some(DrawingLayerNode::Image(body)) = find_drawing_layer(&pasted, &selected[0]) else { panic!("a pasted image") };
    assert_eq!(pasted.assets.get(&body.image_key), Some(&asset));
    assert_eq!(undo(&mut app, &meta).await, before);
    close(app);
}

#[semio_framework_async_macros::async_test]
async fn paste_order_puts_the_copy_in_front_of_or_behind_the_selection() {
    let before = drawing(vec![shape("low"), shape("middle"), shape("high")]);
    for (order, index) in [("front", 2), ("behind", 1)] {
        let (mut app, meta) = inline_selection_app().await;
        load_drawing_fixture(&mut app, &before).await;
        let targets = serde_json::to_string(&vec![serde_json::json!({ "granularity": DRAWING_INTERACTION_GRANULARITY, "id": "middle" })]).unwrap();
        let selection = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"domainId":DRAWING_INTERACTION_DOMAIN,"targets":targets,"merge":"replace","method":"pick"}))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, selection, app.1.cx()).await.unwrap();
        artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
        let (pasted, selected) = paste(&mut app, &meta, &before, &["low"], vec![("order".into(), DslValue::String(order.into()))]).await;
        assert_eq!(layer_base(&pasted.layers[index]).id.to_string_owner(), selected[0], "{order}");
        assert_eq!(undo(&mut app, &meta).await, before);
        close(app);
    }
}
