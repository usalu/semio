//! 🧪️ Palettes and indices equal the shared, sharp-verified cases.
use super::*;
use semio_framework_value_testing_allocator as _;

fn source(rule: &str, width: usize, height: usize) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(width * height * 4);
    let mut state = 0x9e37_79b9_u32;
    for y in 0..height {
        for x in 0..width {
            let ramp = |value: usize, side: usize| (value * 255 / (side - 1).max(1)) as u8;
            let colour = match rule {
                "gradient" => [ramp(x, width), ramp(y, height), 128, ramp(x, width)],
                "noise" => {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    state.to_le_bytes()
                }
                "many" => [(x * 4) as u8, (y * 6) as u8, ((x + y) * 3) as u8, 255],
                "flat" => {
                    if y * 8 >= height * 7 {
                        [0, 0, 0, 0]
                    } else if x * 8 >= width && x * 8 < width * 5 && y * 6 >= height && y * 6 < height * 4 {
                        [220, 40, 40, 255]
                    } else if x * 8 >= width * 3 && x * 8 < width * 7 && y * 12 >= height * 5 && y * 12 < height * 9 {
                        [40, 90, 200, 255]
                    } else {
                        [255, 255, 255, 255]
                    }
                }
                _ => [12, 34, 56, 255],
            };
            pixels.extend_from_slice(&colour);
        }
    }
    pixels
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn fnv1a(bytes: &[u8]) -> u64 {
    u64::from(bytes.iter().fold(2_166_136_261_u32, |hash, &byte| (hash ^ u32::from(byte)).wrapping_mul(16_777_619)))
}

/// 🚚️ Pushes eight rows at a time and advances in `quantum` steps.
fn banded(mut job: GifQuantizeJob, pixels: &[u8], width: u32, quantum: usize) -> GifIndexedImage {
    for (index, band) in pixels.chunks(width as usize * 4 * 8).enumerate() {
        job.push_rows(band, index as u32 * 8).unwrap();
    }
    while !job.advance(quantum).done {}
    job.take_result().unwrap()
}

fn row_job(row: &serde_json::Value) -> (GifQuantizeJob, Vec<u8>, u32) {
    let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
    let options = GifQuantizeOptions { colours: row["colours"].as_u64().unwrap() as u16, dither: row["dither"].as_bool().unwrap(), ..Default::default() };
    (GifQuantizeJob::new(width, height, options).unwrap(), source(row["rule"].as_str().unwrap(), width as usize, height as usize), width)
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn shared_palettes_and_indices_in_any_quantum() {
    for row in fixture()["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (job, pixels, width) = row_job(row);
        let image = banded(job, &pixels, width, 5);
        assert_eq!(hex(image.palette.as_flattened()), row["palette"].as_str().unwrap(), "{name}");
        assert_eq!(hex(&image.indices.to_vec()), row["indices"].as_str().unwrap(), "{name}");
        assert_eq!(image.transparent_index.map(u64::from), row["transparentIndex"].as_u64(), "{name}");
        assert_eq!(image.exact, row["exact"].as_bool().unwrap(), "{name}");
    }
}

#[test]
fn rows_across_sample_pages_never_release_more_than_one_mebibyte() {
    for row in fixture()["pages"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (job, pixels, width) = row_job(row);
        let (image, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| banded(job, &pixels, width, usize::MAX));
        assert!(heap.largest_release_bytes <= PAGE_BYTES, "{name}: {}", heap.largest_release_bytes);
        assert_eq!((hex(image.palette.as_flattened()), fnv1a(&image.indices.to_vec())), (row["palette"].as_str().unwrap().to_string(), row["fnv1a"].as_u64().unwrap()), "{name}");
    }
}

#[test]
fn cancel_releases_page_by_page_and_refusals() {
    let mut job = GifQuantizeJob::new(600, 500, GifQuantizeOptions::default()).unwrap();
    job.push_rows(&source("many", 600, 400)[..600 * 4 * 400], 0).unwrap();
    job.push_rows(&vec![0; 600 * 4 * 100], 400).unwrap();
    job.advance(10);
    job.cancel();
    while !job.released() {
        job.advance(usize::MAX);
    }
    assert!(!job.progress().done);
    assert!(job.result().is_none());
    for row in fixture()["refused"].as_array().unwrap() {
        let number = |key: &str| row[key].as_u64().unwrap() as u32;
        let options = GifQuantizeOptions { colours: number("colours") as u16, ..Default::default() };
        let refusal = GifQuantizeJob::new(number("width"), number("height"), options).err().unwrap();
        assert_eq!(format!("{refusal:?}").to_lowercase(), row["refusal"].as_str().unwrap().to_lowercase());
    }
}

#[test]
fn no_buffer_above_one_mebibyte() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    assert_eq!(GIF_QUANTIZE_BUFFERS.len(), fixture["buffers"].as_object().unwrap().len());
    for (name, bytes) in GIF_QUANTIZE_BUFFERS {
        assert_eq!(fixture["buffers"][name].as_u64(), Some(bytes as u64), "{name}");
        assert!(bytes <= 1 << 20, "{name}");
    }
}
