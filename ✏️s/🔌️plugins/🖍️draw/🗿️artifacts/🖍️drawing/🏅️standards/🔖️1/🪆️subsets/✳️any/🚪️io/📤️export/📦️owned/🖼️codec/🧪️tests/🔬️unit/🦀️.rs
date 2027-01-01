//! 🧪️ Every codec of the raster export on the blocks the TypeScript twin reads, decoded with the in-repository decoders.
use super::*;

fn corpus() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn paint(row: &serde_json::Value) -> (u32, u32, Vec<u8>) {
    let number = |key: &str| row[key].as_u64().unwrap() as u32;
    let (width, height, block) = (number("width"), number("height"), number("block"));
    let colours = row["colours"].as_array().unwrap();
    let mut pixels = Vec::new();
    for y in 0..height {
        for x in 0..width {
            pixels.extend(colours[(x / block + y / block) as usize % colours.len()].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8));
        }
    }
    (width, height, pixels)
}

fn finish(mut job: RasterCodec, pixels: &[u8], maximum: usize) -> Result<Vec<u8>, RasterCodecRefusal> {
    let mut file = Vec::new();
    while !job.advance(pixels, 0, &mut file, maximum)? {}
    Ok(file)
}

fn encode(format: &str, row: &serde_json::Value, maximum: usize) -> Result<Vec<u8>, RasterCodecRefusal> {
    let (width, height, pixels) = paint(row);
    finish(RasterCodec::new(format, width, height, 95, false)?, &pixels, maximum)
}

fn noise(width: u32, height: u32, mut state: u32) -> Vec<u8> {
    (0..width * height * 4)
        .map(|at| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            if at % 4 == 3 { 255 } else { state as u8 }
        })
        .collect()
}

/// 🎞️ One step within its own demand: bytes appended, and whether the file is complete.
fn metered(job: &mut RasterCodec, band: &[u8], first_row: u32, slice: &mut Vec<u8>, maximum: usize) -> bool {
    let (demand, held) = (job.demand(), job.held_bytes());
    slice.clear();
    let done = job.advance(band, first_row, slice, maximum).unwrap();
    assert!(slice.len() <= RASTER_SLICE_BYTES);
    assert!(job.held_bytes().saturating_sub(held) <= demand.allocated, "{demand:?}");
    assert!(held.saturating_sub(job.held_bytes()) <= demand.released, "{demand:?}");
    done
}

#[test]
fn every_format_writes_its_own_signature_and_refuses_an_oversized_file() {
    let corpus = corpus();
    for row in corpus["cases"].as_array().unwrap() {
        for (format, magic) in [("png", &b"\x89PNG\r\n\x1a\n"[..]), ("jpg", &b"\xff\xd8\xff"[..]), ("webp", &b"RIFF"[..]), ("gif", &b"GIF89a"[..])] {
            assert!(encode(format, row, 1 << 20).unwrap().starts_with(magic), "{format} {row}");
        }
    }
    let maximum = corpus["refusedMaximum"].as_u64().unwrap() as usize;
    for format in ["png", "webp", "gif", "jpg"] {
        assert_eq!(encode(format, &corpus["cases"][0], maximum).unwrap_err(), RasterCodecRefusal::Output, "{format}");
    }
}

#[test]
fn a_noisy_jpeg_grows_past_its_page() {
    let row = &corpus()["noise"];
    let number = |key: &str| row[key].as_u64().unwrap() as u32;
    let (width, height) = (number("width"), number("height"));
    let pixels = noise(width, height, number("seed"));
    let job = RasterCodec::new("jpg", width, height, number("quality") as u8, false).unwrap();
    let file = finish(job, &pixels, 1 << 20).unwrap();
    assert!(file.len() > number("minimumBytes") as usize, "{}", file.len());
    assert!(file.ends_with(&[0xff, 0xd9]));
}

#[test]
fn bands_give_the_same_file_as_the_whole_image_within_every_demand() {
    let row = &corpus()["paged"];
    let number = |key: &str| row[key].as_u64().unwrap() as u32;
    let (width, height, rows, maximum) = (number("width"), number("height"), number("bandRows"), number("maximum") as usize);
    let pixels = noise(width, height, number("seed"));
    let stride = width as usize * 4;
    for format in ["png", "jpg", "webp", "gif"] {
        let whole = finish(RasterCodec::new(format, width, height, 95, false).unwrap(), &pixels, maximum).unwrap();
        let mut job = RasterCodec::new(format, width, height, 95, false).unwrap();
        let (mut file, mut slice, mut top) = (Vec::new(), Vec::new(), 0);
        loop {
            let end = height.min(top + rows);
            let done = metered(&mut job, &pixels[top as usize * stride..end as usize * stride], top, &mut slice, maximum);
            file.extend_from_slice(&slice);
            if done {
                break;
            }
            if end < height && job.next_row() >= end {
                top = end;
            }
        }
        assert!(file == whole, "{format}");
        assert!(format != "webp" || file.len() >= number("minimumBytes") as usize, "{}", file.len());
    }
}

#[test]
fn a_stopped_encoder_releases_at_most_one_mebibyte_per_step() {
    let row = &corpus()["paged"];
    let number = |key: &str| row[key].as_u64().unwrap() as u32;
    let (width, height, maximum) = (number("width"), number("height"), number("maximum") as usize);
    let pixels = noise(width, height, number("seed"));
    for format in ["png", "jpg", "webp", "gif"] {
        for steps in [0, 2, 40, 150] {
            let mut job = RasterCodec::new(format, width, height, 95, false).unwrap();
            let mut slice = Vec::new();
            for _ in 0..steps {
                if metered(&mut job, &pixels, 0, &mut slice, maximum) {
                    break;
                }
            }
            loop {
                let (held, most) = (job.held_bytes(), job.retire_bytes());
                let done = job.retire_step();
                assert!(held.saturating_sub(job.held_bytes()) <= most, "{format} {steps}");
                if done {
                    break;
                }
            }
            assert!(job.held_bytes() < PAGE_BYTES, "{format} {steps}");
        }
    }
}

#[test]
fn webp_refuses_an_oversized_stream_before_it_is_finalized() {
    let corpus = corpus();
    let row = &corpus["webpEarly"];
    let number = |key: &str| row[key].as_u64().unwrap() as u32;
    let (width, height, maximum) = (number("width"), number("height"), number("maximum") as usize);
    let pixels = noise(width, height, number("seed"));
    let mut job = RasterCodec::new("webp", width, height, 95, false).unwrap();
    let mut output = Vec::new();
    loop {
        match job.advance(&pixels, 0, &mut output, maximum) {
            Ok(false) => {},
            Err(RasterCodecRefusal::Output) => break,
            result => panic!("unexpected WebP result: {result:?}"),
        }
    }
    let Job::Webp(encoder) = &job.job else { panic!("expected WebP job") };
    assert!(encoder.buffered_length() > maximum);
    assert_eq!(encoder.output_length(), 0);
    assert!(output.is_empty());
    let accepted = finish(RasterCodec::new("webp", width, height, 95, false).unwrap(), &pixels, number("acceptedMaximum") as usize).unwrap();
    assert!(accepted.starts_with(b"RIFF"));
}
