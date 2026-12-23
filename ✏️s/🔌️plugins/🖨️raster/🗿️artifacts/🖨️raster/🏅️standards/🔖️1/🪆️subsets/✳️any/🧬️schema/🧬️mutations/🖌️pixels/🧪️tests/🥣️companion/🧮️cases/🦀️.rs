//! 🧮️ Runs the shared pixel case fixtures through the closed vocabulary: each case writes its source image on a blank layer,
//! applies its mutation, compares the pixels with the bytes `sharp` judged and undoes it; a refused case meets a locked layer.

use protocol::ColdMutation;
use semio_s_artifact_raster_raster_diff::{canvas, RasterDiff};
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_mutations::inverse_raster_mutation;
use semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::write_pixel_region::WritePixelRegion;

fn base(width: u32, height: u32, locked: bool) -> RasterSnapshot {
    let identity = r#"{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0}"#;
    semio_framework_pack_json::from_json_str(&format!(
        r#"{{"schema":"s.raster.raster","id":"cases","title":"Cases","canvas":{{"x":-256.0,"y":-256.0,"width":512,"height":512}},"layers":[{{"kind":"pixel","id":"paint","name":"Paint","visible":true,"opacity":1.0,"blendMode":"normal","transform":{identity},"mask":{{"enabled":true,"linked":true,"invert":false,"width":null,"height":null,"imageKey":null,"transform":{identity}}},"width":{width},"height":{height},"imageKey":null,"locked":{locked}}}]}}"#
    ), semio_framework_pack_json::JsonMemberPolicy::Reject)
    .expect("the case base decodes")
}

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().expect("samples are a list").iter().map(|byte| u8::try_from(byte.as_u64().expect("a sample is a number")).expect("a sample is a byte")).collect()
}

fn pixels(document: &RasterSnapshot, target: &str) -> Vec<u8> {
    canvas("paint", target, document).ok().expect("the target has an image").source.frames[0].rgba8.clone()
}

/// ▶️ Runs every case of one fixture file.
pub(crate) fn run_pixel_cases(text: &str) {
    let fixture: serde_json::Value = serde_json::from_str(text).expect("the case fixture is JSON");
    let extent = |name: &str| u32::try_from(fixture[name].as_u64().expect("an extent")).expect("an extent fits");
    let (width, height) = (extent("width"), extent("height"));
    for case in fixture["cases"].as_array().expect("the fixture lists cases") {
        let name = case["name"].as_str().expect("a case has a name");
        let mutation = crate::mutation_fixture(&case["mutation"].to_string());
        if let Some(code) = case["refused"].as_str() {
            let locked = base(width, height, true);
            let outcome = mutation.diff(&locked);
            assert_eq!(outcome.diff(), &RasterDiff::default(), "{name}");
            assert_eq!(outcome.messages().first().map(|message| message.code.0.as_str()), Some(code), "{name}");
            assert!(inverse_raster_mutation(&locked, &mutation).expect("a refusal inverts").is_empty(), "{name}");
            retire_raster_snapshot(locked);
        } else {
            let target = case["target"].as_str().expect("an applied case names its target");
            let blank = base(width, height, false);
            let setup = RasterMutation::WritePixelRegion(WritePixelRegion { layer_id: "paint".into(), target: "pixels".into(), x: 0, y: 0, width, height, samples: bytes(&case["source"]), runs: Vec::new() });
            let before = apply_raster_mutation(&blank, &setup).expect("the source image is written");
            retire_raster_snapshot(blank);
            crate::retire_fixture(setup);
            assert_eq!(pixels(&before, target), bytes(&case["source"]), "{name}: source");
            let after = apply_raster_mutation(&before, &mutation).expect("the case applies");
            assert_eq!(pixels(&after, target), bytes(&case["expected"]), "{name}");
            let undo = inverse_raster_mutation(&before, &mutation).expect("the case inverts");
            if target == "pixels" && !matches!(mutation, RasterMutation::ApplyFilter(_)) {
                let rect = |key: &str| case["undo"][key].as_u64().expect("an undo rectangle") as u32;
                assert!(matches!(undo.as_slice(), [RasterMutation::WritePixelRegion(region)] if (region.x, region.y, region.width, region.height) == (rect("x"), rect("y"), rect("width"), rect("height"))), "{name}: {undo:?}");
            }
            let mut restored = after.clone();
            for step in undo {
                let next = apply_raster_mutation(&restored, &step).expect("every undo step applies");
                retire_raster_snapshot(std::mem::replace(&mut restored, next));
                crate::retire_fixture(step);
            }
            assert_eq!(restored, before, "{name}: undone");
            for document in [before, after, restored] {
                retire_raster_snapshot(document);
            }
        }
        crate::retire_fixture(mutation);
    }
}
