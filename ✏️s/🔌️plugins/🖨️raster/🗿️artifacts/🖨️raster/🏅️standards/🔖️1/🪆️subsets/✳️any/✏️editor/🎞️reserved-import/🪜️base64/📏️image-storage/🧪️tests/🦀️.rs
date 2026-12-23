//! 🧪️ The shared image-size vectors: at each limit and one byte over, in English and German.
use super::*;

#[test]
fn every_entry_way_follows_the_shared_limits() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
    assert_eq!(semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES, number(&fixture["archiveBytes"]));
    assert_eq!(semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES, number(&fixture["syncOperationBytes"]));
    assert_eq!(IMAGE_BYTES_BUDGET, number(&fixture["imageBytesBudget"]));
    assert_eq!(SYNCABLE_IMAGE_BYTES, number(&fixture["syncableImageBytes"]));
    for row in fixture["cases"].as_array().unwrap() {
        for locale in ["en", "de"] {
            let width = number(&row["width"]) as u32;
            let released = row["releasedBytes"].as_u64().unwrap_or(0) as usize;
            let admission = admit_exchange(number(&row["heldBytes"]), released, number(&row["rawBytes"]), width, number(&row["height"]) as u32, locale);
            assert_eq!(admission.is_ok(), row["admitted"].as_bool().unwrap(), "{row}");
            let told = match admission {
                Ok(notice) => notice,
                Err(fault) => {
                    assert_eq!(fault.code.0, IMAGE_TOO_LARGE_CODE, "{row}");
                    assert!(fault.message.len() <= 224, "{row}");
                    Some(fault.message.to_string())
                }
            };
            assert_eq!(told.is_some(), row["noticed"].as_bool().unwrap(), "{row}");
            assert!(told.is_none_or(|told| told.contains(&format!("{width} × "))), "{row}");
        }
    }
}
