//! 🧪️ Shared keyboard-command vectors: what Delete means on the selected layer, its undo, and the brush steps.
use super::*;
use crate::selection::RasterPixelSelection;
use protocol::{ColdMutation, Mutation};
use semio_framework_value::ToValue;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_raster_raster_model::find_layer;
use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterSelectionSpan;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("fixture.json")).unwrap()
}

fn document(locked: bool) -> RasterSnapshot {
    let identity = r#"{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0}"#;
    semio_framework_pack_json::from_json_str(&format!(
        r#"{{"schema":"s.raster.raster","id":"keys","title":"Keys","canvas":{{"x":-256.0,"y":-256.0,"width":512,"height":512}},"layers":[{{"kind":"pixel","id":"ink","name":"Ink","visible":true,"opacity":1.0,"blendMode":"normal","transform":{identity},"mask":null,"width":4,"height":1,"imageKey":null,"locked":{locked}}}]}}"#
    ), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the document decodes")
}

fn session(selection: Option<&str>) -> RasterConfig {
    let pixel_selection = selection.map(|target| {
        let spans: Vec<RasterSelectionSpan> = fixture()["coverage"].as_array().unwrap().iter().enumerate()
            .filter_map(|(start, value)| (value.as_u64().unwrap() > 0).then(|| RasterSelectionSpan { start: start as u32, length: 1, coverage: value.as_u64().unwrap() as u32 }))
            .collect();
        let mut caller = OriginalWorkFixture::new();
        let spans = caller.receive_native(spans.to_value(), OriginalWorkFixture::stock());
        caller.finish();
        RasterPixelSelection { layer_id: "ink".into(), target: target.into(), width: 4, height: 1, spans }
    });
    RasterConfig { paint_target: selection.unwrap_or("pixels").into(), pixel_selection, ..RasterConfig::default() }
}

#[test]
fn delete_clears_the_selection_or_removes_the_layer_in_one_undoable_edit() {
    let history = semio_plugin::HistoryView::empty();
    for row in fixture()["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let document = document(row["locked"].as_bool().unwrap());
        let config = session(row["selection"].as_str());
        let result = on_layer("ink", &ArtifactView::new(&document, &history), &ConfigView { snapshot: &config, window: None });
        match (row["outcome"].as_str().unwrap(), result) {
            ("refused", result) => assert!(result.is_err(), "{name}"),
            ("clear", Ok(mut emit)) => {
                assert_eq!(emit.artifact_mutations.len(), 1, "{name}");
                let operation = emit.artifact_mutations.pop().unwrap();
                let RasterMutation::ApplyFilter(leaf) = &operation else { panic!("{name}: a clear leaf") };
                assert_eq!((leaf.layer_id.as_str(), leaf.filter.as_str()), ("ink", "clear"), "{name}");
                assert_eq!(leaf.selection.as_ref().map(|spans| spans.iter().map(|span| span.coverage).collect::<Vec<_>>()), Some(vec![128, 255, 64]), "{name}");
                operation.retire_cold();
            }
            (_, Ok(mut emit)) => {
                assert_eq!(emit.artifact_mutations.len(), 1, "{name}");
                let operation = emit.artifact_mutations.pop().unwrap();
                let (next, messages) = semio_os_kernel::apply_mutation(&document, &operation).unwrap();
                assert!(messages.is_empty(), "{name}");
                assert!(find_layer(&next.layers, "ink").is_none(), "{name}");
                let inverse = operation.inverse(&document).expect("the removal inverts").pop().unwrap();
                let (restored, messages) = semio_os_kernel::apply_mutation(&next, &inverse).unwrap();
                assert!(messages.is_empty(), "{name}");
                assert_eq!(restored, document, "{name}");
                inverse.retire_cold();
                operation.retire_cold();
                retire_raster_snapshot(next);
                retire_raster_snapshot(restored);
            }
            (_, Err(fault)) => panic!("{name}: {}", fault.message),
        }
        let mut caller = OriginalWorkFixture::new();
        caller.retire_owned(config, OriginalWorkFixture::stock());
        caller.finish();
        retire_raster_snapshot(document);
    }
}

#[test]
fn brush_keys_step_wider_as_the_brush_grows() {
    for row in fixture()["brushSteps"].as_array().unwrap() {
        let size = row["size"].as_f64().unwrap();
        assert_eq!(crate::stepped_brush_size(size, true), row["larger"].as_f64().unwrap(), "{size}");
        assert_eq!(crate::stepped_brush_size(size, false), row["smaller"].as_f64().unwrap(), "{size}");
    }
}
