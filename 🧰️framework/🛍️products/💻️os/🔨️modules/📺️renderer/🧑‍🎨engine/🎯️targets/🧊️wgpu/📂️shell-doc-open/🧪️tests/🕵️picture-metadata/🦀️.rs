//! 🕵️ What the native shell reads, and therefore what its tutorial recorder and action ledger can keep, holds no picture metadata.

use crate::{file_open_import_actions, read_file_open_answer};

const MARKER: &[u8] = b"PICTURE-OWNER-4711";

fn chunk(kind: &[u8], data: &[u8]) -> Vec<u8> {
    let mut bytes = (data.len() as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(data);
    bytes.extend_from_slice(&[0; 4]);
    bytes
}

#[test]
fn a_picked_picture_reaches_no_action_with_its_metadata() {
    let mut photo = b"\x89PNG\r\n\x1a\n".to_vec();
    photo.extend(chunk(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0]));
    photo.extend(chunk(b"tEXt", &[b"Author\0".as_slice(), MARKER].concat()));
    photo.extend(chunk(b"IEND", &[]));
    let path = std::env::temp_dir().join(format!("semio-picture-metadata-{}.png", std::process::id()));
    std::fs::write(&path, &photo).unwrap();
    let answer = read_file_open_answer(vec![path.clone()], Some("png"), Some("dataUrl"), Some(1 << 20));
    std::fs::remove_file(&path).ok();
    for action in file_open_import_actions("draw", "importImage", answer.opened, false, None) {
        let payload = action.args.as_ref().and_then(|args| args.get("payload")).and_then(semio_framework_value::DslValue::as_str).unwrap();
        let bytes = semio_framework_io_base64::base64_standard_decode(payload.split_once(',').unwrap().1).unwrap();
        assert!(!bytes.windows(MARKER.len()).any(|window| window == MARKER));
        assert!(bytes.windows(4).any(|window| window == b"IHDR"));
    }
}

#[test]
fn a_picture_is_labelled_by_its_content() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🏷️picture-media-types/🔣️.json")).unwrap();
    for (index, case) in law["cases"].as_array().unwrap().iter().enumerate() {
        let path = std::env::temp_dir().join(format!("semio-picture-media-type-{}-{index}-{}", std::process::id(), case["file"].as_str().unwrap()));
        std::fs::write(&path, semio_framework_io_base64::base64_standard_decode(case["bytes"].as_str().unwrap()).unwrap()).unwrap();
        let maximum = case["maximumBytes"].as_u64().map(|maximum| maximum as u32);
        let answer = read_file_open_answer(vec![path.clone()], case["extension"].as_str(), Some("dataUrl"), maximum);
        std::fs::remove_file(&path).ok();
        let expected = format!("data:{};base64,", case["mediaType"].as_str().unwrap());
        assert!(answer.opened[0].contents.starts_with(&expected), "{}", case["name"]);
    }
}
