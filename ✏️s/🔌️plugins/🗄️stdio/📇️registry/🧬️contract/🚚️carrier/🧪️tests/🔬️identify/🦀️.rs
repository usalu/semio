use super::identify;
use semio_os_kernel::io::io_schema::Confidence;
use std::path::PathBuf;

fn table() -> Vec<serde_json::Value> {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️sniff-table.json")).unwrap()
}

fn sample(row: &serde_json::Value) -> Vec<u8> {
    let artifacts = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../🗿️artifacts");
    std::fs::read(artifacts.join(row["file"].as_str().unwrap())).unwrap()
}

#[test]
fn every_sample_file_is_identified_as_itself_only() {
    let mut wrong = Vec::new();
    for row in table() {
        let bytes = sample(&row);
        let found = if row["carrier"] == "text" { identify::text(std::str::from_utf8(&bytes).unwrap()) } else { identify::binary(&bytes) };
        let found = found.map(|(dialect, confidence)| format!("{} {} {confidence:?}", dialect.artifact_kind, dialect.standard.0).to_lowercase());
        let wanted = format!("{} {} {}", row["kind"].as_str().unwrap(), row["standard"].as_str().unwrap(), row["confidence"].as_str().unwrap());
        if found.as_deref() != Some(wanted.as_str()) {
            wrong.push(format!("{}: wanted {wanted}, found {found:?}", row["file"].as_str().unwrap()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn truncated_and_random_inputs_are_answered_without_panicking() {
    for row in table() {
        let bytes = sample(&row);
        for cut in (0..bytes.len().min(512)).chain([bytes.len() / 2, bytes.len().saturating_sub(1)]) {
            identify::binary(&bytes[..cut]);
            identify::text(&String::from_utf8_lossy(&bytes[..cut]));
        }
    }
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    for length in 0..2000 {
        let noise: Vec<u8> = (0..length).map(|_| { state ^= state << 13; state ^= state >> 7; state ^= state << 17; state as u8 }).collect();
        for magic in [&b""[..], b"PK\x03\x04", b"PK\x05\x06", b"ID3\x03\x00\x00", b"\xff\xfb\x90\x00"] {
            let input = [magic, &noise].concat();
            identify::binary(&input);
            identify::text(&String::from_utf8_lossy(&input));
        }
    }
}

#[test]
fn an_archive_without_a_readable_directory_is_low_confidence_zip() {
    assert_eq!(identify::binary(b"PK\x03\x04"), Some((identify::ZIP, Confidence::Low)));
}
