//! 🧪️ What a lossy file tells its caller.

use super::*;

#[test]
fn a_loss_notice_speaks_one_language_to_a_person_and_is_data_without_one() {
    let losses = [Loss::Colors { from: 40, to: 16 }, Loss::Ground];
    let Some(Effect::Notify { message }) = loss_notice("sample.gif", &losses, None) else { panic!("a caller without a person is told") };
    let data: serde_json::Value = serde_json::from_str(&message).expect("data");
    for (at, (loss, code)) in losses.iter().zip(["wfc.bitmap.loss.colors", "wfc.bitmap.loss.ground"]).enumerate() {
        let entry = &data[at.to_string()];
        assert_eq!(entry["code"].as_str(), Some(code), "{data}");
        assert_eq!((entry["text"]["en"].as_str(), entry["text"]["de"].as_str()), (Some(loss.text(semio_ui_locale::Locale::En).as_str()), Some(loss.text(semio_ui_locale::Locale::De).as_str())), "{data}");
    }
    for locale in semio_ui_locale::Locale::ALL {
        let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        let Some(Effect::Notify { message }) = loss_notice("sample.gif", &losses, Some(&view)) else { panic!("a person is told") };
        assert_eq!(message, format!("sample.gif: {}", losses.iter().map(|loss| loss.text(locale)).collect::<Vec<_>>().join(" ")));
    }
    assert!(loss_notice("sample.gif", &[], None).is_none());
}

#[test]
fn a_file_the_command_cannot_take_is_refused_by_code_and_places() {
    let large = opened_file_bytes(&"x".repeat(BITMAP_FILE_PAYLOAD_BYTES + 1)).expect_err("too large");
    assert_eq!((large.code.0.as_str(), large.param("limit")), ("wfc.bitmap.import.too-large", Some("4")));
    let garbled = opened_file_bytes("data:image/png;base64").expect_err("no body");
    assert_eq!(garbled.code.0, "wfc.bitmap.import.payload");
    let data: serde_json::Value = serde_json::from_str(&garbled.message).expect("data");
    assert!(data["0"]["text"]["en"].is_string() && data["0"]["text"]["de"].is_string(), "{data}");
}

/// 🚫️ With nothing solved there is nothing to write.
#[test]
fn an_export_before_any_solve_is_refused() {
    let document = BitmapSnapshot::default();
    let refused = shown_pixels(&document, None, None, &[0; 32]).err().expect("a refusal");
    assert!(format!("{refused:?}").contains("wfc.bitmap.export.unsolved"), "{refused:?}");
}
