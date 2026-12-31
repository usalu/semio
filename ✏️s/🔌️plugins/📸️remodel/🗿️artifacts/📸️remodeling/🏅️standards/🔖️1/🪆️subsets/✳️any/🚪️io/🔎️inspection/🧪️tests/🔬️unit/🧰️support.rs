const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

pub(super) fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

pub(super) fn floats(value: &serde_json::Value) -> Vec<f32> {
    value.as_array().expect("array").iter().map(|item| item.as_f64().expect("number") as f32).collect()
}

pub(super) fn streams(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_string()).collect()
}

pub(super) fn pixels(png: &str) -> Vec<[u8; 3]> {
    let image = semio_framework_pixels::decode_png(&base64_codec::base64_standard_decode(png.as_bytes()).expect("base64")).expect("png");
    image.pixels.as_chunks::<4>().0.iter().map(|[r, g, b, _]| [*r, *g, *b]).collect()
}

pub(super) fn colours(value: &serde_json::Value) -> Vec<[u8; 3]> {
    value.as_array().expect("array").iter().map(|rgb| std::array::from_fn(|channel| rgb[channel].as_u64().expect("channel") as u8)).collect()
}

