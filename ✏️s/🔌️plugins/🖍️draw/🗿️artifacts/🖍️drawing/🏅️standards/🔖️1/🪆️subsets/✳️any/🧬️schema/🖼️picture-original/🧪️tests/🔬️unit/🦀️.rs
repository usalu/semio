use super::*;

const FIXTURES: &str = include_str!("../🧫️fixtures/🔣️.json");

fn file(hex: &str, pad_to: usize) -> Vec<u8> {
    let mut bytes: Vec<u8> = (0..hex.len() / 2).map(|at| u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16).unwrap()).collect();
    bytes.resize(bytes.len().max(pad_to), 0);
    bytes
}

fn limits(base: &serde_json::Value, row: &serde_json::Value) -> BlobLimits {
    let value = |name: &str| row["limits"][name].as_u64().or_else(|| base[name].as_u64()).unwrap();
    BlobLimits { blob_bytes: value("blobBytes"), document_bytes: value("documentBytes"), unconfirmed_bytes: value("unconfirmedBytes"), transfers: value("transfers") as u32, picture_pixels: value("picturePixels") }
}

#[test]
fn an_admitted_picture_names_the_upright_extent_and_the_addresses_of_the_original() {
    let fixtures: serde_json::Value = serde_json::from_str(FIXTURES).unwrap();
    for row in fixtures["admitted"].as_array().unwrap() {
        let expected = &row["expected"];
        let bytes = file(row["file"].as_str().unwrap(), row["padTo"].as_u64().unwrap() as usize);
        let header = probe_picture(&bytes).unwrap();
        assert_eq!(header.media_type.name(), expected["mediaType"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!([header.stored_width, header.stored_height], [expected["storedWidth"].as_u64().unwrap() as u32, expected["storedHeight"].as_u64().unwrap() as u32]);
        assert_eq!(Some(header.orientation), Orientation::from_exif(expected["orientation"].as_u64().unwrap() as u16));
        let job = PictureAdmissionJob::new(&bytes, limits(&fixtures["limits"], row)).unwrap();
        let admitted = job.finish(&[], 0).unwrap();
        assert_eq!([admitted.width, admitted.height], [expected["width"].as_u64().unwrap() as u32, expected["height"].as_u64().unwrap() as u32]);
        assert_eq!(admitted.root, expected["root"].as_str().unwrap());
        assert_eq!(admitted.byte_size, expected["byteSize"].as_u64().unwrap());
        assert_eq!(admitted.root_bytes, file(expected["rootBytes"].as_str().unwrap(), 0));
        let ranges: Vec<_> = expected["chunks"].as_array().unwrap().iter().map(|chunk| chunk["start"].as_u64().unwrap() as usize..chunk["end"].as_u64().unwrap() as usize).collect();
        assert_eq!(admitted.chunks.iter().map(|(_, range)| range.clone()).collect::<Vec<_>>(), ranges);
    }
}

#[test]
fn a_refused_picture_answers_its_code_with_english_and_german_text() {
    let fixtures: serde_json::Value = serde_json::from_str(FIXTURES).unwrap();
    for row in fixtures["refused"].as_array().unwrap() {
        let bytes = file(row["file"].as_str().unwrap(), 0);
        let held: Vec<_> = row["held"].as_array().into_iter().flatten().map(|held| {
            let reference = protocol::ByteReference::from_root_hex(held["root"].as_str().unwrap(), held["byteSize"].as_u64().unwrap()).unwrap();
            (StoredReference::Bytes(reference), held["bytes"].as_u64().unwrap())
        }).collect();
        let refusal = PictureAdmissionJob::new(&bytes, limits(&fixtures["limits"], row))
            .and_then(|job| job.finish(&held, row["unconfirmedBytes"].as_u64().unwrap_or(0)))
            .unwrap_err();
        assert_eq!(refusal.code(), row["code"].as_str().unwrap(), "{}", row["name"]);
        assert!(!refusal.notice().en.is_empty() && !refusal.notice().de.is_empty());
    }
}

#[test]
fn webp_still_inspection_follows_shared_cases() {
    let fixtures: serde_json::Value = serde_json::from_str(FIXTURES).unwrap();
    for row in fixtures["webpInspection"].as_array().unwrap() {
        let bytes = file(row["file"].as_str().unwrap(), 0);
        let result = probe_picture(&bytes).map(|h| [h.stored_width, h.stored_height]);
        let width = row["width"].as_u64().unwrap() as u32;
        let expected = (width > 0).then(|| [width, row["height"].as_u64().unwrap() as u32]);
        assert_eq!(result, expected, "{}", row["name"]);
        if let Some(value) = row["orientation"].as_u64() { let header = probe_picture(&bytes).unwrap(); assert_eq!(Some(header.orientation), Orientation::from_exif(value as u16)); assert_eq!([header.width, header.height], [header.stored_height, header.stored_width]); }
    }
}

#[test]
fn webp_metadata_does_not_admit_a_picture_before_renderer_support() {
    let fixtures: serde_json::Value = serde_json::from_str(FIXTURES).unwrap();
    let bytes = file(fixtures["webpInspection"][0]["file"].as_str().unwrap(), 0);
    assert_eq!(probe_picture(&bytes).unwrap().media_type, PictureMediaType::Webp);
    assert!(matches!(PictureAdmissionJob::new(&bytes, limits(&fixtures["limits"], &serde_json::Value::Null)), Err(PictureRefusal::Unreadable)));
}
