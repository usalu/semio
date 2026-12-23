use semio_s_artifact_raster_raster_mutations_pixels::kernel_job::{RasterKernelIntent, RasterKernelJob};
use semio_framework_pixels_adjust::{Channel, Effect, GradientStop, Retouch, Shape, Stroke, TonalRange};

fn intent(name: &str) -> RasterKernelIntent {
    let stroke = |points: &[[i32; 2]], size, strength| Stroke { points: points.to_vec(), size, hardness: 255, strength };
    match name {
        "levels-linear" => RasterKernelIntent::Effect(Effect::Levels { channel: Channel::Rgb, input_black: 0, input_white: 204, gamma: 100, output_black: 0, output_white: 255 }),
        "threshold-greys" | "threshold-selected" => RasterKernelIntent::Effect(Effect::Threshold { level: 100 }),
        "mask-gradient" => RasterKernelIntent::MaskGradient(Effect::Gradient { shape: Shape::Linear, start: [0, 0], end: [8, 0], stops: vec![GradientStop { at: 0, color: [0, 0, 0, 255] }, GradientStop { at: 65_536, color: [255, 255, 255, 255] }], dither: false, opacity: 255 }),
        "clone-covering" => RasterKernelIntent::Retouch(Retouch::Clone { offset: [2, -1] }, stroke(&[[0, 0], [128, 64]], 16_384, 255)),
        "dodge-selected" => RasterKernelIntent::Retouch(Retouch::Dodge { range: TonalRange::Midtones }, stroke(&[[0, 32], [128, 32]], 16_384, 128)),
        "smudge" => RasterKernelIntent::Retouch(Retouch::Smudge, stroke(&[[16, 32], [112, 32]], 64, 200)),
        other => panic!("unknown kernel case {other}"),
    }
}

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|byte| u8::try_from(byte.as_u64().unwrap()).unwrap()).collect()
}

#[test]
fn every_shared_case_runs_to_the_bytes_of_the_typescript_twin_in_one_step_and_in_many() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (width, height) = (fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32);
    for row in fixture["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (intent, source, expected) = (intent(name), bytes(&row["source"]), bytes(&row["expected"]));
        let selection = (!row["selection"].is_null()).then(|| bytes(&row["selection"]));
        assert_eq!(RasterKernelJob::run(&intent, width, height, source.clone(), selection.clone()).unwrap(), expected, "{name}");
        let mut job = RasterKernelJob::new(&intent, width, height, source, selection).unwrap();
        while !job.advance(1).unwrap().done {}
        assert_eq!(job.into_pixels().unwrap(), expected, "{name} in single steps");
    }
}
