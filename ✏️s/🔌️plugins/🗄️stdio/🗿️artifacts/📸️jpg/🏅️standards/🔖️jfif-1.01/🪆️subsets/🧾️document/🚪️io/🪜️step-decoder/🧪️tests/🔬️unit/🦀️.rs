//! 🧪️ Reduced decoding and the decoder's memory bounds, against the `image` crate as an independent decoder.
use super::*;

fn scaled_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔬️scaled/🔣️.json")).unwrap()
}

fn number(value: &serde_json::Value) -> u32 {
    u32::try_from(value.as_u64().unwrap()).unwrap()
}

fn gradient_jpg(case: &serde_json::Value) -> (u32, u32, Vec<u8>) {
    let (width, height) = (number(&case["width"]), number(&case["height"]));
    let sampling = case["sampling"].as_array().unwrap();
    let gray = sampling.len() == 1;
    let pixels = (0..height).flat_map(|y| (0..width).flat_map(move |x| { let red = (x * 255 / width) as u8; let green = if gray { red } else { (y * 255 / height) as u8 }; let blue = if gray { red } else { 128 }; [red, green, blue, 255] })).collect();
    let snapshot = JpgSnapshot { schema: STDIO_JPG_DOCUMENT_SCHEMA.into(), image: crate::schema::snapshot::JpgImage { width, height, pixels, ..Default::default() } };
    let components = sampling.iter().enumerate().map(|(index, factors)| JpgEncodeComponent { id: index as u8 + 1, h_sampling: number(&factors[0]) as u8, v_sampling: number(&factors[1]) as u8 }).collect();
    (width, height, encode_jpg(&snapshot, &JpgEncodeOptions { quality: number(&case["quality"]) as u8, components }).unwrap())
}

#[test]
fn full_and_reduced_rasters_stay_within_tolerance_of_an_independent_decoder() {
    let fixture = scaled_fixture();
    for case in fixture["images"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (width, height, bytes) = gradient_jpg(case);
        let (_, _, oracle) = semio_s_artifact_stdio_jpg_test_oracle::standards::v_jfif_1_01::subsets::document::oracle_decode_rgb(&bytes).unwrap();
        for denominator in [1u32, 2, 4, 8] {
            let decoded = decode_jpg_reduced(&bytes, denominator as u8).unwrap().image;
            assert_eq!((decoded.width, decoded.height), (width.div_ceil(denominator), height.div_ceil(denominator)), "{name} 1/{denominator}");
            let (mut total, mut maximum) = (0.0f64, 0.0f64);
            for y in 0..decoded.height {
                for x in 0..decoded.width {
                    for channel in 0..3 {
                        let covered: Vec<f64> = (y * denominator..((y + 1) * denominator).min(height)).flat_map(|row| (x * denominator..((x + 1) * denominator).min(width)).map(move |column| (row, column))).map(|(row, column)| f64::from(oracle[((row * width + column) * 3 + channel) as usize])).collect();
                        let difference = (f64::from(decoded.pixels[((y * decoded.width + x) * 4 + channel) as usize]) - covered.iter().sum::<f64>() / covered.len() as f64).abs();
                        total += difference;
                        maximum = maximum.max(difference);
                    }
                }
            }
            let mean = total / f64::from(decoded.width * decoded.height * 3);
            let tolerance = if denominator == 1 { &fixture["full"] } else { &fixture["reduced"] };
            assert!(mean < tolerance["meanTolerance"].as_f64().unwrap(), "{name} 1/{denominator}: mean error {mean}");
            if denominator == 1 {
                assert!(maximum <= tolerance["maximumTolerance"].as_f64().unwrap(), "{name}: maximum error {maximum}");
            }
        }
    }
}

#[test]
fn the_reduction_covers_the_kept_size() {
    for case in scaled_fixture()["reductions"].as_array().unwrap() {
        let pair = |key: &str| (number(&case[key][0]), number(&case[key][1]));
        assert_eq!(u32::from(jpg_reduction(pair("frame"), pair("keep"))), number(&case["denominator"]), "{case}");
    }
    assert!(decode_jpg_reduced(&gradient_jpg(&scaled_fixture()["images"][0]).2, 3).is_err());
}

#[test]
fn reduced_progressive_frames_match_their_baseline_twin() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📈️progressive/🔣️.json")).unwrap();
    let hex = |value: &serde_json::Value| { let text = value.as_str().unwrap(); (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect::<Vec<u8>>() };
    for case in fixture["cases"].as_array().unwrap() {
        for denominator in [2, 4, 8] {
            assert_eq!(decode_jpg_reduced(&hex(&case["progressive"]), denominator).unwrap().image.pixels, decode_jpg_reduced(&hex(&case["baseline"]), denominator).unwrap().image.pixels, "{} 1/{denominator}", case["name"]);
        }
    }
}

/// 🏳️ A flat gray 4:2:0 JPEG of any size, written directly: the headers of a small encode with the frame size patched,
/// then only zero differences (progressive: one DC scan).
fn flat_jpg(width: u16, height: u16, progressive: bool) -> Vec<u8> {
    let seed = JpgSnapshot { schema: STDIO_JPG_DOCUMENT_SCHEMA.into(), image: crate::schema::snapshot::JpgImage { width: 16, height: 16, pixels: [128, 128, 128, 255].repeat(256), ..Default::default() } };
    let seed = encode_jpg(&seed, &JpgEncodeOptions::default()).unwrap();
    let find = |marker: u8| seed.windows(2).position(|pair| pair == [0xFF, marker]).unwrap();
    let (frame, scan) = (find(0xC0), find(0xDA));
    let mut bytes = seed[..scan + 2 + usize::from(u16::from_be_bytes([seed[scan + 2], seed[scan + 3]]))].to_vec();
    bytes[frame + 5..frame + 7].copy_from_slice(&height.to_be_bytes());
    bytes[frame + 7..frame + 9].copy_from_slice(&width.to_be_bytes());
    let mcus = usize::from(width).div_ceil(16) * usize::from(height).div_ceil(16);
    if progressive {
        bytes[frame + 1] = 0xC2;
        let end = bytes.len();
        bytes[end - 3..].copy_from_slice(&[0, 0, 0]);
        bytes.resize(end + mcus * 12 / 8, 0);
        if mcus * 12 % 8 != 0 {
            bytes.push(0x0F);
        }
    } else {
        bytes.extend([0x28, 0xA2, 0x8A, 0x00].repeat(mcus));
    }
    bytes.extend([0xFF, 0xD9]);
    bytes
}

/// ⚖️ Decoding allocates at most the fixture's bound on top of the compressed file, for baseline and progressive frames.
#[test]
fn large_frames_decode_within_their_memory_budget() {
    for case in scaled_fixture()["budgets"].as_array().unwrap() {
        let progressive = case["progressive"].as_bool().unwrap();
        let bytes = flat_jpg(number(&case["width"]) as u16, number(&case["height"]) as u16, progressive);
        let denominator = number(&case["denominator"]);
        let before = semio_framework_trace::retained_heap_bytes_on_this_thread();
        semio_framework_trace::reset_heap_peak_on_this_thread();
        let decoded = decode_jpg_reduced(&bytes, denominator as u8).unwrap().image;
        let peak = semio_framework_trace::peak_heap_bytes_on_this_thread() - before;
        println!("{} progressive={progressive}: peak {peak} bytes", case["name"]);
        assert_eq!((decoded.width, decoded.height), (number(&case["width"]).div_ceil(denominator), number(&case["height"]).div_ceil(denominator)));
        assert!(decoded.pixels.chunks_exact(4).all(|pixel| pixel == [128, 128, 128, 255]));
        assert!(peak as u64 >= u64::from(decoded.width) * u64::from(decoded.height) * 4, "the heap witness counts no allocation in this test binary");
        assert!(u64::try_from(peak).unwrap() <= case["maximumBytes"].as_u64().unwrap(), "{} progressive={progressive}: peak {peak} bytes", case["name"]);
    }
}

#[test]
fn rgba_initialization_follows_completed_rows() {
    let fixture = scaled_fixture();
    let case = &fixture["rowBudget"];
    let (width, height, budget) = (number(&case["width"]), number(&case["height"]), number(&case["rows"]) as usize);
    let bytes = flat_jpg(width as u16, height as u16, false);
    let mut decoder = JpgStepDecoder::new(&bytes.as_slice()).unwrap();
    while decoder.row == 0 {
        assert!(decoder.step(&bytes.as_slice(), budget).unwrap().is_none());
        assert_eq!(decoder.rgba.len(), decoder.row * width as usize * 4);
    }
    assert_eq!(decoder.rgba.len(), number(&case["initializedBytes"]) as usize);
    for image in fixture["images"].as_array().unwrap() {
        let (_, _, bytes) = gradient_jpg(image);
        let expected = decode_jpg_reduced(&bytes, 1).unwrap().image.pixels;
        for budget in [1, 4] {
            let mut decoder = JpgStepDecoder::new(&bytes.as_slice()).unwrap();
            let actual = loop {
                match decoder.step(&bytes.as_slice(), budget).unwrap() {
                    Some(result) => break result.image.pixels,
                    None => assert_eq!(decoder.rgba.len(), decoder.row * decoder.output.0 * 4),
                }
            };
            assert_eq!(actual, expected);
        }
    }
}
