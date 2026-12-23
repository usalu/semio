use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn base64(text: &str) -> Vec<u8> {
    let (mut bits, mut count, mut out) = (0u32, 0, Vec::new());
    for byte in text.bytes().filter(|&byte| byte != b'=') {
        let value = match byte { b'A'..=b'Z' => byte - b'A', b'a'..=b'z' => byte - b'a' + 26, b'0'..=b'9' => byte - b'0' + 52, b'+' => 62, _ => 63 };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    out
}

fn pixels(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect()
}

#[test]
fn converted_pixels_match_the_third_party_law() {
    for case in fixture()["converted"].as_array().unwrap() {
        let transform = transform_for(&base64(case["file"].as_str().unwrap())).unwrap().expect("a profile that changes pixels");
        let (mut actual, expected) = (pixels(&case["decoded"]), pixels(&case["rgba"]));
        for chunk in actual.chunks_mut(12) {
            transform.apply(chunk);
        }
        let tolerance = case["tolerance"].as_u64().unwrap() as u8;
        assert_eq!(actual.len(), expected.len(), "{}", case["name"]);
        assert!(actual.iter().zip(&expected).all(|(a, e)| a.abs_diff(*e) <= tolerance), "{}", case["name"]);
    }
}

#[test]
fn srgb_and_unprofiled_files_are_left_alone() {
    for case in fixture()["unchanged"].as_array().unwrap() {
        assert!(transform_for(&base64(case["file"].as_str().unwrap())).unwrap().is_none(), "{}", case["name"]);
    }
}

#[test]
fn other_profile_kinds_are_refused_in_english_and_german() {
    for case in fixture()["refused"].as_array().unwrap() {
        let refusal = transform_for(&base64(case["file"].as_str().unwrap())).unwrap_err();
        assert_eq!(refusal.code(), case["code"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(refusal.message().split(" | ").count(), 2);
    }
}

#[test]
fn truncated_files_never_panic() {
    for case in fixture()["converted"].as_array().unwrap() {
        let file = base64(case["file"].as_str().unwrap());
        for length in (0..file.len()).step_by(7) {
            let _ = transform_for(&file[..length]);
        }
    }
}

#[test]
fn every_16_bit_sample_rounds_to_the_nearest_byte() {
    for value in 0..=u16::MAX {
        assert_eq!(u32::from(reduce_16(value)), (u32::from(value) * 255 + 32767) / 65535);
    }
}
