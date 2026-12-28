//! 🧪️ The shared adjustment fixture: every kind is created, changed by mutations, composited and undone.
use protocol::{ColdMutation, Mutation, OpBinary, OpText};
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_model::{brightness_contrast_from_lookup, create_layer_of_kind, effect_from_params, layer_node_id, Kernel, RasterLayerNode, RASTER_ADJUSTMENT_KINDS};
use semio_s_artifact_raster_raster_mutations::RasterMutation;

fn fixture() -> serde_json::Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../🎛️adjustment-params/🧪️tests/🧫️fixtures/🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display()))).expect("fixture json")
}

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value decodes")
}

fn bytes(hex: &serde_json::Value) -> Vec<u8> {
    let hex = hex.as_str().expect("hex text");
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex pair")).collect()
}

fn composite(document: &RasterSnapshot, image: &[u8], width: u32) -> Vec<u8> {
    let RasterLayerNode::Adjustment { adjustment_kind, params, .. } = &document.layers[0] else { panic!("adjustment layer") };
    let mut out = image.to_vec();
    if adjustment_kind == "brightnessContrast" {
        let (brightness, contrast) = brightness_contrast_from_lookup(&|name| params.get(name)).expect("valid tone parameters");
        let slope = 2.0_f64.powf(contrast * 4.0);
        let intercept = (brightness - 0.5) * slope + 0.5;
        for pixel in out.chunks_exact_mut(4) {
            for channel in &mut pixel[..3] {
                *channel = (f64::from(*channel) * slope + intercept * 255.0).clamp(0.0, 255.0).round() as u8;
            }
        }
    } else {
        let kernel = Kernel::new(&effect_from_params(adjustment_kind, params).expect("valid effect parameters")).expect("kernel");
        for (index, pixel) in out.chunks_exact_mut(4).enumerate() {
            kernel.apply(pixel, index as u32 % width, index as u32 / width, 255);
        }
    }
    out
}

fn apply(document: &RasterSnapshot, mutation: &RasterMutation) -> RasterSnapshot {
    let (next, messages) = semio_os_kernel::apply_mutation(document, mutation).expect("mutation applies");
    assert!(messages.is_empty(), "{messages:?}");
    next
}

#[test]
fn every_adjustment_kind_composites_the_fixture_and_undoes() {
    let fixture = fixture();
    let width = fixture["width"].as_u64().expect("width") as u32;
    let cases = fixture["cases"].as_array().expect("cases");
    assert_eq!(cases.iter().map(|row| row["kind"].as_str().expect("kind")).collect::<Vec<_>>(), RASTER_ADJUSTMENT_KINDS);
    for row in cases {
        let kind = row["kind"].as_str().expect("kind");
        let image = bytes(&row["image"]);
        let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        document.layers.push(create_layer_of_kind(if kind == "brightnessContrast" { "adjustment" } else { kind }).expect("a layer kind"));
        let id = layer_node_id(&document.layers[0]).to_owned();
        assert_eq!(composite(&document, &image, width), bytes(&row["defaults"]), "{kind} defaults");
        let mut inverses = Vec::new();
        for change in row["changes"].as_array().expect("changes") {
            let mutation: RasterMutation = decode(&serde_json::json!({"mutation":"changeLayerAdjustmentParameter","layerId":id,"parameter":change["parameter"],"expected":change["expected"],"value":change["value"]}));
            assert_eq!(RasterMutation::parse_op(&mutation.print_op()).expect("text round trip"), mutation, "{kind}");
            assert_eq!(RasterMutation::decode_op(&mutation.encode_op().expect("encodes")).expect("binary round trip"), mutation, "{kind}");
            inverses.extend(mutation.inverse(&document).expect("inverse"));
            let next = apply(&document, &mutation);
            retire_raster_snapshot(std::mem::replace(&mut document, next));
        }
        assert_eq!(composite(&document, &image, width), bytes(&row["expected"]), "{kind} changed");
        for inverse in inverses.iter().rev() {
            let next = apply(&document, inverse);
            retire_raster_snapshot(std::mem::replace(&mut document, next));
        }
        assert_eq!(composite(&document, &image, width), bytes(&row["defaults"]), "{kind} undone");
        retire_raster_snapshot(document);
    }
}

#[test]
fn a_kind_change_resets_the_parameters_and_undo_restores_them() {
    let fixture = fixture();
    let change = &fixture["kindChange"];
    let document = |kind: &serde_json::Value, params: &serde_json::Value| -> RasterSnapshot { decode(&serde_json::json!({"schema":"raster.document","id":"kind","canvas":{"x":-256.0,"y":-256.0,"width":512,"height":512},"layers":[{"kind":"adjustment","id":"tone","name":"Tone","adjustmentKind":kind,"params":params}]})) };
    let before = document(&change["from"], &change["params"]);
    let mutation: RasterMutation = decode(&serde_json::json!({"mutation":"changeLayerAdjustmentKind","layerId":"tone","newAdjustmentKind":change["to"]}));
    let after = apply(&before, &mutation);
    let expected = document(&change["to"], &change["after"]);
    assert_eq!(after, expected);
    let inverse = mutation.inverse(&before).expect("inverse").remove(0);
    assert_eq!(RasterMutation::parse_op(&inverse.print_op()).expect("text round trip"), inverse);
    assert_eq!(RasterMutation::decode_op(&inverse.encode_op().expect("encodes")).expect("binary round trip"), inverse);
    let restored = apply(&after, &inverse);
    assert_eq!(restored, before);
    for document in [before, after, expected, restored] {
        retire_raster_snapshot(document);
    }
}

#[test]
fn invalid_parameters_name_the_offending_field() {
    for row in fixture()["invalid"].as_array().expect("invalid") {
        let kind = row["kind"].as_str().expect("kind");
        let params: std::collections::BTreeMap<String, semio_framework_value::DslValue> = row["params"].as_object().expect("params").iter().map(|(name, value)| (name.clone(), decode::<semio_s_artifact_raster_raster_model::RasterAdjustmentValue>(value).literal())).collect();
        let refused = semio_s_artifact_raster_raster_model::validate_adjustment(kind, &|name| params.get(name));
        assert_eq!(refused, Err(row["field"].as_str().expect("field")), "{row}");
    }
}

#[test]
fn an_unknown_layer_kind_is_refused_instead_of_becoming_a_pixel_layer() {
    let names: serde_json::Value = serde_json::from_str(include_str!("../../🌳️layer-tree-helpers/🧪️tests/🧫️fixtures/🔣️.json")).expect("fixture json");
    for name in names["unknownKinds"].as_array().expect("names") {
        let name = name.as_str().expect("text");
        assert_eq!(create_layer_of_kind(name).map(|_| ()).map_err(|error| error.0), Err(name.to_string()));
    }
}
