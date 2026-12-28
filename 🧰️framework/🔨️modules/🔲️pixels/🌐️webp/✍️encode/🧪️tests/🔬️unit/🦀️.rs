//! 🧪️ The sharp-verified shared files are reproduced byte for byte; those without predictor or palette also round-trip through the owned VP8L decoder.
use super::*;
use semio_framework_value_testing_allocator as _;
use semio_framework_pixels_vp8l_job::owned_decoder::OwnedWebpJob;
use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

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
                _ => match rule.strip_prefix("stripes") {
                    Some(count) => {
                        let i = (x / 3 + y / 2) % count.parse::<usize>().unwrap();
                        [(i * 53) as u8, (i * 97) as u8, (i * 193) as u8, if i == 0 { 0 } else { 255 }]
                    }
                    None => [12, 34, 56, 78],
                },
            };
            pixels.extend_from_slice(&colour);
        }
    }
    pixels
}

fn decode(file: Vec<u8>, pixels: usize) -> Vec<u8> {
    let stock = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 1, ..Default::default() };
    let mut wallet = AuthoringWallet::new(stock, 1 << 40);
    let mut source = Some(file);
    let (mut job, _) = wallet.run(stock, 1 << 25, |effect| OwnedWebpJob::admit(&mut source, pixels, 1 << 24, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
    while !job.complete() {
        wallet.run(stock, 1 << 25, |effect| job.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
    }
    let (result, _) = wallet.run(stock, 1, |effect| job.take_result(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
    result
}

/// 🚚️ Pushes eight rows at a time, advances in `quantum` steps and collects the pages.
fn banded(mut job: WebpEncodeJob, pixels: &[u8], width: u32, quantum: usize) -> Vec<Vec<u8>> {
    for (index, band) in pixels.chunks(width as usize * 4 * 8).enumerate() {
        job.push_rows(band, index as u32 * 8).unwrap();
    }
    while !job.advance(quantum).done {}
    std::iter::from_fn(|| job.take_page()).collect()
}

fn fnv1a(bytes: &[u8]) -> u64 {
    u64::from(bytes.iter().fold(2_166_136_261_u32, |hash, &byte| (hash ^ u32::from(byte)).wrapping_mul(16_777_619)))
}

fn transform(name: &str) -> WebpTransform {
    match name {
        "auto" => WebpTransform::Auto,
        "palette" => WebpTransform::Palette,
        "predictor" => WebpTransform::Predictor,
        _ => WebpTransform::None,
    }
}

#[test]
fn shared_files_are_reproduced_and_decode() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        let pixels = source(row["rule"].as_str().unwrap(), width as usize, height as usize);
        let chosen = transform(row["transform"].as_str().unwrap());
        let file = banded(WebpEncodeJob::new(width, height, chosen).unwrap(), &pixels, width, 7).concat();
        assert_eq!(file.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), row["hex"].as_str().unwrap(), "{name}");
        if chosen == WebpTransform::None {
            assert_eq!(decode(file, (width * height) as usize), pixels, "{name}");
        }
    }
}

#[test]
fn files_across_sample_pages_never_hold_or_release_more_than_one_mebibyte() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["pages"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        let pixels = source(row["rule"].as_str().unwrap(), width as usize, height as usize);
        let chosen = transform(row["transform"].as_str().unwrap());
        let (pages, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| banded(WebpEncodeJob::new(width, height, chosen).unwrap(), &pixels, width, usize::MAX));
        assert!(heap.largest_release_bytes <= PAGE_BYTES, "{name}: {}", heap.largest_release_bytes);
        assert!(pages.iter().all(|page| page.capacity() <= PAGE_BYTES), "{name}");
        let file = pages.concat();
        assert_eq!((file.len() as u64, fnv1a(&file)), (row["bytes"].as_u64().unwrap(), row["fnv1a"].as_u64().unwrap()), "{name}");
    }
}

#[test]
fn cancel_releases_page_by_page_and_refusals() {
    let mut job = WebpEncodeJob::new(600, 500, WebpTransform::Auto).unwrap();
    job.push_rows(&source("flat", 600, 400)[..600 * 4 * 400], 0).unwrap();
    assert_eq!(job.push_rows(&[0; 600 * 4 * 4], 400), Err(WebpRefusal::Band));
    assert_eq!(job.push_rows(&[0; 600 * 4 * 8], 0), Err(WebpRefusal::Band));
    job.push_rows(&vec![0; 600 * 4 * 100], 400).unwrap();
    job.advance(100);
    job.cancel();
    while !job.released() {
        job.advance(usize::MAX);
    }
    assert!(!job.progress().done);
    assert_eq!(job.take_page(), None);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["refused"].as_array().unwrap() {
        let number = |key: &str| row[key].as_u64().unwrap() as u32;
        let refusal = WebpEncodeJob::new(number("width"), number("height"), WebpTransform::Auto).err().unwrap();
        assert_eq!(format!("{refusal:?}").to_lowercase(), row["refusal"].as_str().unwrap().to_lowercase());
    }
}

#[test]
fn no_buffer_above_one_mebibyte() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    assert_eq!(WEBP_BUFFERS.len(), fixture["buffers"].as_object().unwrap().len());
    for (name, bytes) in WEBP_BUFFERS {
        assert_eq!(fixture["buffers"][name].as_u64(), Some(bytes as u64), "{name}");
        assert!(bytes <= 1 << 20, "{name}");
    }
}
