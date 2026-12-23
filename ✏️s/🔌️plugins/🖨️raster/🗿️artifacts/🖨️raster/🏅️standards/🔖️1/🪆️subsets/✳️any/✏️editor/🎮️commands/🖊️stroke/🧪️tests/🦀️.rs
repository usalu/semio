use super::kernel::{SelectionStrokePipeline, StrokePosition};
use super::stroke_shape::StrokeShape;
use super::StrokeSettings;
use semio_s_artifact_raster_raster_selection::RasterSelectionSpan;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn number(value: &serde_json::Value) -> u32 {
    value.as_u64().unwrap() as u32
}

fn runs(value: &serde_json::Value) -> Vec<RasterSelectionSpan> {
    value.as_array().unwrap().iter().map(|run| RasterSelectionSpan { start: number(&run[0]), length: number(&run[1]), coverage: number(&run[2]) }).collect()
}

fn stroked(selection: &[RasterSelectionSpan], size: [u32; 2], width: u32, position: StrokePosition, chunk: usize) -> Vec<RasterSelectionSpan> {
    let mut pipeline = SelectionStrokePipeline::new(size[0], size[1], width, position).unwrap();
    let mut previous = 0;
    loop {
        let progress = pipeline.advance(&|index| selection.get(index).copied(), chunk, &mut || true).unwrap();
        assert!(progress.completed >= previous && progress.completed <= progress.total);
        previous = progress.completed;
        if progress.done {
            return pipeline.take_rows();
        }
    }
}

#[test]
fn selection_strokes_match_neutral_vectors_in_any_chunk_size() {
    let fixture = fixture();
    let size = [number(&fixture["width"]), number(&fixture["height"])];
    let selection = runs(&fixture["selection"]);
    for case in fixture["cases"].as_array().unwrap() {
        let position = StrokePosition::from_name(case["position"].as_str().unwrap()).unwrap();
        for chunk in [1, 7, 4096] {
            assert_eq!(stroked(&selection, size, number(&case["width"]), position, chunk), runs(&case["runs"]), "{} {} by {chunk}", position.name(), case["width"]);
        }
    }
}

#[test]
fn a_stopped_stroke_does_no_work_and_an_empty_selection_is_refused() {
    let selection = [RasterSelectionSpan { start: 0, length: 4, coverage: 255 }];
    let mut pipeline = SelectionStrokePipeline::new(4, 4, 1, StrokePosition::Inside).unwrap();
    assert_eq!(pipeline.advance(&|index| selection.get(index).copied(), 1024, &mut || false).unwrap().completed, 0);
    let mut empty = SelectionStrokePipeline::new(4, 4, 1, StrokePosition::Inside).unwrap();
    assert_eq!(empty.advance(&|_| None, 1024, &mut || true).err(), Some("raster.selection.empty"));
    assert!(SelectionStrokePipeline::new(4, 4, 0, StrokePosition::Center).is_err());
    assert!(SelectionStrokePipeline::new(4, 4, 257, StrokePosition::Center).is_err());
}

#[test]
fn settings_and_the_shape_edit_match_neutral_vectors() {
    let fixture = fixture();
    for row in fixture["settings"].as_array().unwrap() {
        let settings = StrokeSettings::new(number(&row["width"]), row["position"].as_str().unwrap(), number(&row["opacity"]));
        assert_eq!(settings.is_ok(), row["valid"].as_bool().unwrap(), "{row}");
    }
    for row in fixture["colors"].as_array().unwrap() {
        let settings = StrokeSettings::new(3, "outside", number(&row["opacity"])).unwrap();
        let edit = StrokeShape { layer_id: "shape".into() }.planned(settings, row["color"].as_str().unwrap()).unwrap();
        assert_eq!(edit.stroke.as_deref(), row["rgba"].as_str());
        assert_eq!((edit.stroke_width, edit.stroke_position.as_deref(), edit.fill), (Some(3.0), Some("outside"), None));
    }
}
