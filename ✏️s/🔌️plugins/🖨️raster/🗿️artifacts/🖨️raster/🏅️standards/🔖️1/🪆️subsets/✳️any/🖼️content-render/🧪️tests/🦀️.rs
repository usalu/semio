//! 🧪️ The shared content vectors rendered by this crate: shapes against the sharp-checked extents, areas and pixels, text
//! against the opentype.js and sharp measurements of the same font files.
use super::*;

const FIXTURES: &str = include_str!("🧫️fixtures/🔣️.json");
const TEXT_OFFSET_SLACK: i64 = 2;
const TEXT_SIZE_SLACK: i64 = 3;

fn renders() -> Vec<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(FIXTURES).unwrap()["renders"].as_array().unwrap().clone()
}

fn content(row: &serde_json::Value) -> RasterLayerContent {
    semio_framework_pack_json::from_json_str(&row["content"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn pair(value: &serde_json::Value) -> [i64; 2] {
    [value[0].as_i64().unwrap(), value[1].as_i64().unwrap()]
}

fn area(image: &RasterImage) -> f64 {
    image.pixels.chunks_exact(4).map(|pixel| f64::from(pixel[3]) / 255.0).sum()
}

#[test]
fn every_vector_renders_as_the_oracles_measured() {
    for row in renders() {
        let id = row["id"].as_str().unwrap();
        let rendered = render_raster_content(&content(&row)).unwrap_or_else(|fault| panic!("{id}: {fault}"));
        let expected = &row["expected"];
        let [x, y] = pair(&expected["offset"]);
        let [width, height] = pair(&expected["size"]);
        let text = row["content"]["kind"] == "text";
        let (offset_slack, size_slack) = if text { (TEXT_OFFSET_SLACK, TEXT_SIZE_SLACK) } else { (0, 0) };
        assert!((i64::from(rendered.offset_x) - x).abs() <= offset_slack && (i64::from(rendered.offset_y) - y).abs() <= offset_slack, "{id}: offset {} {}", rendered.offset_x, rendered.offset_y);
        assert!((i64::from(rendered.image.width) - width).abs() <= size_slack && (i64::from(rendered.image.height) - height).abs() <= size_slack, "{id}: size {} {}", rendered.image.width, rendered.image.height);
        assert_eq!(rendered.image.pixels.len(), rendered.image.width as usize * rendered.image.height as usize * 4, "{id}");
        let (found, wanted) = (area(&rendered.image), expected["area"].as_f64().unwrap());
        assert!((found - wanted).abs() <= wanted * expected["areaTolerance"].as_f64().unwrap(), "{id}: area {found} expected {wanted}");
        for probe in expected["pixels"].as_array().into_iter().flatten() {
            let [px, py] = pair(&probe["at"]);
            let index = ((py - y) * width + (px - x)) as usize * 4;
            let pixel = &rendered.image.pixels[index..index + 4];
            let transparent = probe["rgba"][3] == 0;
            for channel in 0..4 {
                if !(transparent && channel < 3) {
                    assert!((i64::from(pixel[channel]) - probe["rgba"][channel].as_i64().unwrap()).abs() <= 3, "{id} at {px} {py}: {pixel:?}");
                }
            }
        }
    }
}

#[test]
fn single_turn_advances_finish_with_the_same_image() {
    for row in renders() {
        let content = content(&row);
        let mut job = RasterContentRenderJob::new(&content).unwrap();
        while !job.advance(1).unwrap().done {}
        assert_eq!(job.take_result().unwrap(), render_raster_content(&content).unwrap(), "{}", row["id"]);
        assert_eq!(job.take_result(), Err(RasterContentFault::Incomplete));
    }
}

#[test]
fn a_cancelled_render_answers_cancelled() {
    let mut job = RasterContentRenderJob::new(&content(&renders()[0])).unwrap();
    job.advance(1).unwrap();
    job.cancel();
    assert_eq!(job.advance(1), Err(RasterContentFault::Cancelled));
    assert_eq!(job.take_result(), Err(RasterContentFault::Cancelled));
}
