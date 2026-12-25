use super::*;
use serde_json::Value;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../🥽️depth/🧪️tests/🧫️fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).expect("committed fixture")
}

fn json(name: &str) -> Value {
    serde_json::from_slice(&fixture(name)).expect("fixture JSON")
}

fn cases<'a>(value: &'a Value, key: &str) -> &'a Vec<Value> {
    value[key].as_array().filter(|cases| !cases.is_empty()).expect("fixture cases")
}

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    case[key].as_str().expect("fixture string")
}

fn numbers(value: &Value) -> Vec<u64> {
    value.as_array().expect("fixture array").iter().map(|number| number.as_u64().expect("fixture integer")).collect()
}

fn read_float(file: &str, bytes: &[u8]) -> Result<DepthMap, DepthError> {
    if file.ends_with(".exr") {
        read_depth_exr(bytes)
    } else {
        read_depth_pfm(bytes)
    }
}

#[test]
fn depth_png_reads_scales_and_round_trips() {
    for case in cases(&json("🔣️expected.json"), "png") {
        let depth = read_depth_png(&fixture(text(case, "file")), None).expect("depth PNG");
        assert_eq!((u64::from(depth.width), u64::from(depth.height), depth.metres_per_unit), (case["width"].as_u64().unwrap(), case["height"].as_u64().unwrap(), DEFAULT_METRES_PER_UNIT));
        assert_eq!(depth.units.iter().map(|&unit| u64::from(unit)).collect::<Vec<_>>(), numbers(&case["units"]));
        assert_eq!(depth.metres(0, 0), None);
        assert_eq!(depth.metres(3, 0), Some(1.0));
        assert_eq!(depth.metres(depth.width, 0), None);
        let scaled = read_depth_png(&fixture(text(case, "file")), Some(0.5)).expect("scaled depth PNG");
        assert_eq!(scaled.metres(3, 0), Some(500.0));
        assert_eq!(read_depth_png(&encode_depth_png(&scaled).expect("encode"), Some(0.5)), Ok(scaled));
    }
    assert_eq!(read_depth_png(&fixture("depth16.png"), Some(0.0)), Err(DepthError::Dimensions));
    assert!(matches!(read_depth_png(&fixture("conf8.png"), None), Err(DepthError::Unsupported(_))));
}

#[test]
fn confidence_png_reads_and_round_trips() {
    for case in cases(&json("🔣️expected.json"), "confidence") {
        let confidence = read_confidence_png(&fixture(text(case, "file"))).expect("confidence PNG");
        assert_eq!(confidence.values.iter().map(|&value| u64::from(value)).collect::<Vec<_>>(), numbers(&case["values"]), "{}", text(case, "file"));
        assert_eq!(read_confidence_png(&encode_confidence_png(&confidence).expect("encode")), Ok(confidence));
    }
}

#[test]
fn masks_follow_alpha_else_luminance() {
    let expected = json("🔣️expected.json");
    for case in cases(&expected, "masks") {
        let mask = read_mask_png(&fixture(text(case, "file"))).expect("mask PNG");
        assert_eq!(mask.values.iter().map(|&value| u64::from(value)).collect::<Vec<_>>(), numbers(&case["values"]), "{}", text(case, "file"));
        assert_eq!(read_mask_png(&encode_mask_png(&mask).expect("encode")), Ok(mask));
    }
    for case in cases(&expected, "alpha") {
        let mask = alpha_mask(&fixture(text(case, "file")));
        let values = mask.map(|mask| mask.values.iter().map(|&value| u64::from(value)).collect::<Vec<_>>());
        assert_eq!(values, (!case["values"].is_null()).then(|| numbers(&case["values"])), "{}", text(case, "file"));
    }
}

#[test]
fn float_depth_quantises_to_the_fixture_units() {
    for case in cases(&json("🔣️expected.json"), "float") {
        let file = text(case, "file");
        let depth = read_float(file, &fixture(file)).unwrap_or_else(|error| panic!("{file}: {error}"));
        assert_eq!((u64::from(depth.width), u64::from(depth.height)), (case["width"].as_u64().unwrap(), case["height"].as_u64().unwrap()), "{file}");
        assert!((depth.metres_per_unit - case["step"].as_f64().unwrap()).abs() < 1e-12, "{file}: {}", depth.metres_per_unit);
        assert_eq!(depth.units.iter().map(|&unit| u64::from(unit)).collect::<Vec<_>>(), numbers(&case["units"]), "{file}");
    }
}

#[test]
fn unread_features_are_named() {
    for case in cases(&json("🔣️expected.json"), "refused") {
        let file = text(case, "file");
        assert_eq!(read_float(file, &fixture(file)), Err(DepthError::Unsupported(text(case, "feature").to_string())), "{file}");
    }
}

#[test]
fn companion_names_classify_and_match() {
    let names = json("🔣️names.json");
    for case in cases(&names, "classify") {
        let companion = classify_companion(text(case, "path"));
        let kind = companion.as_ref().map(|companion| match companion.kind {
            CompanionKind::Mask => "mask",
            CompanionKind::Depth => "depth",
            CompanionKind::Confidence => "confidence",
        });
        assert_eq!((kind, companion.as_ref().map(|companion| companion.stem.as_str())), (case["kind"].as_str(), case["stem"].as_str()), "{}", text(case, "path"));
    }
    for case in cases(&names, "match") {
        let frames: Vec<&str> = case["frames"].as_array().unwrap().iter().map(|frame| frame.as_str().unwrap()).collect();
        assert_eq!(match_companion_stem(text(case, "stem"), &frames).map(|index| index as u64), case["index"].as_u64(), "{case}");
    }
}

#[test]
fn hostile_bytes_are_refused_without_panicking() {
    let expected = json("🔣️expected.json");
    for case in ["png", "confidence", "masks", "float"].iter().flat_map(|&key| cases(&expected, key)) {
        let bytes = fixture(text(case, "file"));
        let read = |bytes: &[u8]| {
            let _ = (read_depth_png(bytes, None), read_confidence_png(bytes), read_mask_png(bytes), alpha_mask(bytes), read_depth_pfm(bytes), read_depth_exr(bytes));
        };
        for end in 0..bytes.len().min(700) {
            read(&bytes[..end]);
        }
        for at in 0..bytes.len().min(700) {
            let mut flipped = bytes.clone();
            flipped[at] ^= 0xff;
            read(&flipped);
        }
    }
    assert_eq!(read_depth_pfm(b"Pf\n100000 100000\n-1\n"), Err(DepthError::TooLarge));
    assert_eq!(read_depth_pfm(b"Pf\n18446744073709551615 2\n-1\n"), Err(DepthError::TooLarge));
    let mut huge = fixture("z-float-zip.exr");
    let window = huge.windows(17).position(|bytes| bytes == b"dataWindow\0box2i\0").expect("dataWindow") + 17 + 4;
    huge[window + 8..window + 12].copy_from_slice(&i32::MAX.to_le_bytes());
    assert_eq!(read_depth_exr(&huge), Err(DepthError::TooLarge));
}
