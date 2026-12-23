//! 🧪️ The progressive laws run beside the decoder that owns them.
use crate::standards::v_jfif_1_01::subsets::document::io::{decode_jpg, JpgStepDecoder};

fn hex_bytes(value: &serde_json::Value) -> Vec<u8> {
    let text = value.as_str().unwrap();
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect()
}

/// 📈️ libjpeg's progressive scan script (spectral selection and successive approximation) decodes to the raster of the
/// baseline encoding of the same coefficients, in one shot and unit by unit, and stays close to libjpeg's own decode.
#[test]
fn progressive_frames_match_their_baseline_twin_and_libjpeg() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📈️progressive/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (name, progressive, baseline) = (case["name"].as_str().unwrap(), hex_bytes(&case["progressive"]), hex_bytes(&case["baseline"]));
        let decoded = decode_jpg(&progressive).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(decoded.image.pixels, decode_jpg(&baseline).unwrap().image.pixels, "{name}: progressive differs from baseline");
        let oracle = hex_bytes(&case["oracle"]["rgb"]);
        let total: u64 = decoded.image.pixels.chunks_exact(4).zip(oracle.chunks_exact(3)).flat_map(|(ours, theirs)| ours[..3].iter().zip(theirs)).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
        assert_eq!((u64::from(decoded.image.width), u64::from(decoded.image.height)), (case["oracle"]["width"].as_u64().unwrap(), case["oracle"]["height"].as_u64().unwrap()), "{name}");
        assert!((total as f64 / oracle.len() as f64) < 6.0, "{name}: mean error {} against libjpeg", total as f64 / oracle.len() as f64);
        let mut decoder = JpgStepDecoder::new(&progressive.as_slice()).unwrap();
        let mut steps = 0usize;
        let stepped = loop {
            steps += 1;
            assert!(steps < 100_000, "{name}: decoder does not finish");
            if let Some(snapshot) = decoder.step(&progressive.as_slice(), 1).unwrap() {
                break snapshot;
            }
        };
        assert_eq!(stepped.image.pixels, decoded.image.pixels, "{name}: stepped decode differs");
        assert!(steps > 4, "{name}: decode must advance in bounded units");
        assert!(decode_jpg(&progressive[..progressive.len() / 2]).is_err(), "{name}: a truncated file must be refused");
    }
}
