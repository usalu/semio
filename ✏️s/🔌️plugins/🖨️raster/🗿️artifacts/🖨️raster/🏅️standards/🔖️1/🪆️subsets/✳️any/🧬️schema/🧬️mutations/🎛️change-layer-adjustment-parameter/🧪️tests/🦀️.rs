//! 🎛️ Neutral tone vectors exercise retained publication, exact inverses and coalesced diffs.
use semio_s_artifact_raster_raster_model::{RasterAdjustmentParameter, RasterLayerNode, RasterLayerPatch};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_diff::diff_patch_layer;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_parameter::*;
use protocol::{ColdMutation, Mutation,MutationDiff,OpText,OpBinary};
use protocol::ColdMutationDiff;
fn retire(document:RasterSnapshot) {semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);}
#[test]
fn adjustment_parameter_vectors_preserve_other_fields_and_exact_undo() {
    let fixture:serde_json::Value=serde_json::from_str(runtime_fixture_text("../../../../🎛️change-layer-adjustment-parameter/🧪️tests/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let parameter=row["parameter"].as_str().unwrap();
        let mut reference=serde_json::json!({"schema":"raster.document","id":"tone-test","canvas":{"x":-256.0,"y":-256.0,"width":512,"height":512},"layers":[{"kind":"adjustment","id":"tone","name":"Tone","adjustmentKind":"brightnessContrast","params":{"metadata":"preserved"}}]});
        if !row["before"].is_null() {reference["layers"][0]["params"][parameter]=row["before"].clone();}
        let before:RasterSnapshot=semio_framework_pack_json::from_json_str(&reference.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let payload=ChangeLayerAdjustmentParameter {layer_id:"tone".into(),parameter:parameter.into(),expected:if row["before"].is_null(){None}else{Some(semio_framework_pack_json::from_json_str(&row["before"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap())},value:if row["after"].is_null(){None}else{Some(semio_framework_pack_json::from_json_str(&row["after"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap())}};
        let mutation=RasterMutation::ChangeLayerAdjustmentParameter(payload.clone());
        let text=mutation.print_op();assert_eq!(RasterMutation::parse_op(&text).unwrap(),mutation);
        assert_eq!(RasterMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(),mutation);
        let (after,messages)=semio_os_kernel::apply_mutation(&before,&mutation).unwrap();assert!(messages.is_empty());
        if row["after"].is_null() {reference["layers"][0]["params"].as_object_mut().unwrap().remove(parameter);} else {reference["layers"][0]["params"][parameter]=row["after"].clone();}
        let expected:RasterSnapshot=semio_framework_pack_json::from_json_str(&reference.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();assert_eq!(after,expected);
        let inverse=mutation.inverse(&before).expect("valid retained mutation inverse fixture").remove(0);
        let (restored,messages)=semio_os_kernel::apply_mutation(&after,&inverse).unwrap();assert!(messages.is_empty());assert_eq!(restored,before);
        assert!(validate(&ChangeLayerAdjustmentParameter {expected:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::decimal(0.777)),..payload.clone()},&before).is_err());
        for invalid in fixture["invalid"].as_array().unwrap() {if let Some(value)=invalid["value"].as_f64() {assert!(validate(&ChangeLayerAdjustmentParameter {parameter:invalid["parameter"].as_str().unwrap().into(),value:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::decimal(value)),..payload.clone()},&before).is_err());}}
        for document in [before,after,expected,restored] {retire(document);}
    }
}
#[test]
fn adjustment_parameter_diff_composition_keeps_brightness_and_contrast() {
    let mut before=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    let layer=semio_s_artifact_raster_raster_model::create_layer_of_kind("adjustment").expect("a layer kind");
    let id=semio_s_artifact_raster_raster_model::layer_node_id(&layer).to_owned();before.layers.push(layer);
    let first=RasterMutation::ChangeLayerAdjustmentParameter(ChangeLayerAdjustmentParameter {layer_id:id.clone(),parameter:"brightness".into(),expected:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::new(semio_framework_value::DslValue::uint(0))),value:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::decimal(0.2))});
    let second=RasterMutation::ChangeLayerAdjustmentParameter(ChangeLayerAdjustmentParameter {layer_id:id,parameter:"contrast".into(),expected:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::new(semio_framework_value::DslValue::uint(0))),value:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::decimal(-0.3))});
    let (mut combined,_)=first.diff(&before).into_parts();let middle=protocol::apply_diff_cold(&combined, &before).unwrap();
    let (tail,_)=second.diff(&middle).into_parts();let expected=protocol::apply_diff_cold(&tail, &middle).unwrap();combined.absorb(tail);
    let actual=protocol::apply_diff_cold(&combined, &before).unwrap();assert_eq!(actual,expected);combined.retire_cold();
    for document in [before,middle,actual,expected] {retire(document);}
}

#[test]
fn adjustment_parameter_diff_can_replace_a_key_at_map_capacity() {
    let mut before=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    let mut layer=semio_s_artifact_raster_raster_model::create_layer_of_kind("adjustment").expect("a layer kind");
    let id=semio_s_artifact_raster_raster_model::layer_node_id(&layer).to_owned();
    let RasterLayerNode::Adjustment {params,..}=&mut layer else {panic!("adjustment")};
    for name in ["brightness","contrast"] {if let Some(mut entry)=params.remove_entry(name) {drop(entry.take());}}
    params.insert("brightness".into(),semio_framework_value::DslValue::float(0.2)).unwrap();
    for index in 1..semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {params.insert(format!("metadata-{index}"),semio_framework_value::DslValue::Bool(true)).unwrap();}
    before.layers.push(layer);
    let patch=RasterLayerPatch {adjustment_parameters:Some(vec![RasterAdjustmentParameter {parameter:"contrast".into(),value:Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::decimal(0.3))},RasterAdjustmentParameter {parameter:"brightness".into(),value:None}]),..Default::default()};
    let diff=diff_patch_layer(&id,patch);let after=protocol::apply_diff_cold(&diff, &before).unwrap();
    let RasterLayerNode::Adjustment {params,..}=&after.layers[0] else {panic!("adjustment")};
    assert_eq!(params.len(),semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY);assert!(!params.contains_key("brightness"));assert_eq!(params.get("contrast").and_then(semio_framework_value::DslValue::as_f64),Some(0.3));
    diff.retire_cold();retire(before);retire(after);
}

#[test]
fn adjustment_parameter_patch_vectors_match_schema_acceptance() {
    let fixture:serde_json::Value=serde_json::from_str(runtime_fixture_text("../../../../🎛️change-layer-adjustment-parameter/🧪️tests/🔣️.json")).unwrap();
    for row in fixture["parameterPatches"].as_array().unwrap() {
        let mut before=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        let layer=semio_s_artifact_raster_raster_model::create_layer_of_kind("adjustment").expect("a layer kind");
        let id=semio_s_artifact_raster_raster_model::layer_node_id(&layer).to_owned();
        before.layers.push(layer);
        let patch:RasterLayerPatch=semio_framework_pack_json::from_json_str(&serde_json::json!({"adjustmentParameters":row["parameters"]}).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let diff=diff_patch_layer(&id,patch);
        let result=protocol::apply_diff_cold(&diff, &before);
        assert_eq!(result.is_ok(),row["valid"].as_bool().unwrap(),"{row}");
        if let Ok(after)=result {retire(after);}
        diff.retire_cold();retire(before);
    }
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}
