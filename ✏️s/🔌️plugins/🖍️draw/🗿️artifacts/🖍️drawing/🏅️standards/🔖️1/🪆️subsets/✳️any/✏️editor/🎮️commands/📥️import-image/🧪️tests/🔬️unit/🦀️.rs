//! 🧪️ Shared image imports publish atomic reversible asset and layer edits.
use semio_framework_test_fixtures::fixture_text;

#[test]
fn a_file_that_is_no_png_or_jpeg_is_refused_by_its_content() {
    for payload in ["data:image/gif;base64,R0lGODlhAQABAAAAACw=", "data:image/png;base64,R0lGODlhAQABAAAAACw=", "data:image/webp;base64,UklGRhoAAABXRUJQ", "data:image/bmp;base64,Qk06AAAAAAAAAA=="] {
        let input = ImportImage { payload: payload.into(), name: Some("notes.png".into()), parent_id: None, insert_index: None, x: None, y: None, replace_id: None };
        assert!(format!("{:?}", validate(&input).unwrap_err()).contains("drawing.import.image-type"), "{payload}");
    }
}

#[allow(unused_imports)] use semio_plugin::{ArtifactView,ConfigView,Emit,Fault,NoConfig,NoConfigMutation,Effect,RequestId};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_commands::import_image::*;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
#[test]
fn imported_image_semantics_are_reversible() {
 use protocol::ColdMutation as _;
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../📥️import-image/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let operation=semio_plugin::AppOperationContext {app_instance_id:1,parent_document_id:"images".into(),operation_id:2,generation:1,canonical_base_revision:[0;32],retained:semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation,authoring_seed:"images".into()};
 for row in fixture["cases"].as_array().unwrap() {
  let snapshot=DrawingSnapshot::default();let original=snapshot.clone();let asset:DrawingImageAsset=serde_json::from_value(row["expected"].clone()).unwrap();
  let emit=publish(&snapshot,&operation,&ImportImage {payload:row["input"]["payload"].as_str().unwrap().into(),name:Some("Artwork.png".into()),parent_id:None,insert_index:None,x:None,y:None,replace_id:None},asset.clone()).unwrap();assert_eq!(emit.artifact_mutations.len(),2);assert_eq!(emit.interaction_writes.len(),1);
  let mut after=snapshot.clone();let mut inverses=Vec::new();for mutation in emit.artifact_mutations {inverses.push(mutation.inverse(&after).unwrap());semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();}
  let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Image(image)=after.layers.get(0).unwrap() else{unreachable!()};assert_eq!(image.width,asset.width as f64);assert_eq!(image.height,asset.height as f64);assert_eq!(after.assets.get(&image.image_key.to_string_owner()),Some(&asset));
  for inverse in inverses.into_iter().rev().flatten(){semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&inverse).unwrap();}assert_eq!(after,original);assert_eq!(snapshot,original);
 }
}
#[test]
fn image_creation_requests_supported_encoded_input() {
 let effect=request().effects.pop().unwrap();let Effect::RequestFileOpen {accept,read_as,import_action,multiple,..}=effect else{unreachable!()};
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../📥️import-image/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();assert_eq!(accept,fixture["accept"].as_str().unwrap());assert_eq!(import_action,fixture["action"].as_str().unwrap());assert_eq!(read_as.as_deref(),Some("dataUrl"));assert!(!multiple);
}

/// 📥️ The file request's own arguments never use a key the framework's chunk envelope reserves (`payload`, `name`, `chunk`, `chunkCount`, `index`, `total`): a clash made the host refuse every Add Image import as `file-import.envelope` (the insertion position was spelled `index`, the multi-file fan-out position).
#[test]
fn the_file_request_arguments_stay_clear_of_the_chunk_envelope() {
    for (parent, position) in [(None, None), (Some("group".to_string()), Some(3usize))] {
        let emit = request_at(parent, position);
        let Effect::RequestFileOpen { args: Some(semio_framework_value::DslValue::Object(entries)), import_action, multiple, .. } = &emit.effects[0] else { panic!("a file request is the one effect: {:?}", emit.effects) };
        assert!(*multiple, "one pick may add several pictures");
        assert_eq!(import_action, "importImage");
        for (key, _) in entries {
            assert!(!["payload", "name", "chunk", "chunkCount", "index", "total"].contains(&key.as_str()), "the request argument {key:?} collides with the chunk envelope");
        }
        assert!(entries.iter().any(|(key, _)| key == "insertIndex") && entries.iter().any(|(key, _)| key == "parentId"));
    }
}

#[test]
fn a_replacement_without_a_file_asks_for_one() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔁️replace/🔣️.json")).unwrap();
    let replace_id = fixture["request"]["replaceId"].as_str().unwrap().to_string();
    let input = ImportImage { payload: String::new(), name: None, parent_id: None, insert_index: None, x: None, y: None, replace_id: Some(replace_id.clone()) };
    assert!(asks_for_replacement(&input) && validate(&input).is_err());
    let emit = request_replacement(replace_id);
    let Effect::RequestFileOpen { args: Some(args), import_action, .. } = &emit.effects[0] else { panic!("a file request is the one effect") };
    assert_eq!(import_action, "importImage");
    assert_eq!(args.get("replaceId").and_then(semio_framework_value::DslValue::as_str), fixture["request"]["replaceId"].as_str());
}

#[test]
fn replacement_crops_keep_their_relative_part() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔁️replace/🔣️.json")).unwrap();
    for case in fixture["crops"].as_array().unwrap() {
        let pair = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
        let crop: semio_s_artifact_draw_drawing_model::image_crop::DrawingImageCrop = serde_json::from_value(case["crop"].clone()).unwrap();
        let expected: Option<semio_s_artifact_draw_drawing_model::image_crop::DrawingImageCrop> = serde_json::from_value(case["expected"].clone()).unwrap();
        assert_eq!(crop.rescaled(pair(&case["from"]), pair(&case["to"])), expected, "{}", case["name"]);
    }
}

#[test]
fn replacing_an_image_keeps_the_layer_size_and_rescales_its_crop() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../📥️import-image/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let operation = |operation_id| semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "images".into(), operation_id, generation: 1, canonical_base_revision: [0; 32], retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation, authoring_seed: "seed".into() };
    let row = &fixture["cases"][0];
    let asset: DrawingImageAsset = serde_json::from_value(row["expected"].clone()).unwrap();
    let payload = row["input"]["payload"].as_str().unwrap().to_string();
    let import = |replace_id| ImportImage { payload: payload.clone(), name: None, parent_id: None, insert_index: None, x: None, y: None, replace_id };
    let apply = |document: &mut DrawingSnapshot, emit: &Emit<semio_s_artifact_draw_drawing_mutations::DrawingMutation, NoConfigMutation>| for mutation in &emit.artifact_mutations { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(document, mutation).unwrap(); };
    let mut document = DrawingSnapshot::default();
    let first = publish(&document, &operation(2), &import(None), asset.clone()).unwrap();
    apply(&mut document, &first);
    let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Image(image) = document.layers.get(0).unwrap() else { unreachable!() };
    let (id, size, old_key) = (image.base.id.to_string_owner(), [image.width, image.height], image.image_key.to_string_owner());
    let second = publish(&document, &operation(3), &import(Some(id)), asset).unwrap();
    assert!(second.interaction_writes.is_empty());
    apply(&mut document, &second);
    assert_eq!(document.layers.len(), 1);
    let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Image(image) = document.layers.get(0).unwrap() else { unreachable!() };
    assert_eq!([image.width, image.height], size);
    assert_ne!(image.image_key.to_string_owner(), old_key);
    assert!(publish(&document, &operation(4), &import(Some("absent".into())), serde_json::from_value(row["expected"].clone()).unwrap()).is_err());
}
