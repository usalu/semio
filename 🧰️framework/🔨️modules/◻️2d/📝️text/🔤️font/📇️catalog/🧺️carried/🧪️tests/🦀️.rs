//! 🧺️ A carried font yields the outlines of the same file compiled in, hostile files end in a refusal, and a font goes with its last owner.
use super::*;
use semio_framework_2d_text_font::outline::GlyphOutlineCursor;
use semio_framework_2d_text_font_testing::{close, with_work};

fn law() -> serde_json::Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn admit(bytes: Arc<[u8]>) -> Result<Vec<AdmittedFont<FontBytes>>, &'static str> {
    let mut job = CarriedFontAdmissionJob::new(bytes, FontOutlineLimits::default());
    let done = (0..1_000_000).find_map(|_| match with_work(7, |work, effect| job.advance(7, work, effect)) { Ok(progress) => progress.done.then_some(Ok(())), Err(error) => Some(Err(error)) }).expect("admission ends");
    let result = done.and_then(|()| job.take_result());
    close(job);
    result
}

fn outline(font: &AdmittedFont<FontBytes>, glyph: u16) -> Result<String, &'static str> {
    let mut cursor = GlyphOutlineCursor::new(font.face, glyph, FontOutlineLimits::default());
    let done = (0..1_000_000).find_map(|_| match with_work(7, |work, effect| cursor.advance(font.source.as_ref(), 7, work, effect)) { Ok(progress) => progress.done.then_some(Ok(())), Err(error) => Some(Err(error)) }).expect("outline ends");
    let result = done.and_then(|()| cursor.result().map(|found| format!("{:?}", found.segments.iter().collect::<Vec<_>>())));
    close(cursor);
    result
}

fn compiled(family: &str) -> &'static [u8] {
    FONT_SOURCES.iter().find(|source| source.family == family).unwrap().bytes.0
}

#[test]
fn a_bundled_file_loaded_as_carried_bytes_gives_identical_outlines() {
    for row in law()["families"].as_array().unwrap() {
        let bytes = compiled(row["family"].as_str().unwrap());
        let carried = admit(Arc::from(bytes)).unwrap();
        let built = AdmittedFont { source: FontBytes::Built(StaticFontBytes(bytes)), face: carried[0].face };
        assert_eq!(carried[0].source.as_ref(), bytes);
        for glyph in 0..carried[0].face.glyphs.min(64) {
            assert_eq!(outline(&carried[0], glyph), outline(&built, glyph), "{glyph}");
        }
        close(carried);
    }
}

#[test]
fn hostile_files_end_in_a_refusal() {
    let law = law();
    let bytes = compiled("Anta");
    for row in law["hostile"].as_array().unwrap() {
        let changed: Vec<u8> = match row["change"].as_str().unwrap() {
            "keep" => bytes[..row["bytes"].as_u64().unwrap() as usize].to_vec(),
            "half" => bytes[..bytes.len() / 2].to_vec(),
            "length" => {
                let mut copy = bytes.to_vec();
                for index in 0..usize::from(u16::from_be_bytes([copy[4], copy[5]])) {
                    let record = 12 + index * 16;
                    if copy[record..record + 4] == *row["tag"].as_str().unwrap().as_bytes() {
                        let length = copy.len() as u32;
                        copy[record + 12..record + 16].copy_from_slice(&length.to_be_bytes());
                    }
                }
                copy
            }
            _ => continue,
        };
        assert!(admit(Arc::from(changed)).is_err(), "{}", row["name"]);
    }
}

#[test]
fn faces_are_shared_by_root_and_released_with_their_last_owner() {
    let mut fonts = CarriedFonts::new(2, 100);
    let faces: FaceSet = Arc::new(Vec::new());
    assert!(fonts.claim(&[1; 32], "one").is_none());
    assert!(fonts.insert([1; 32], faces.clone(), 60, "one").is_ok());
    assert!(fonts.claim(&[1; 32], "two").is_some());
    assert_eq!(fonts.insert([2; 32], faces, 60, "one").err(), Some("font.store-full"));
    assert!(fonts.release("one").is_empty());
    assert_eq!(fonts.release("two").len(), 1);
    assert_eq!((fonts.len(), fonts.bytes()), (0, 0));
}
