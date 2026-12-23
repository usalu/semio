use super::*;

#[test]
fn every_code_is_worded_as_the_language_agnostic_fixture_states() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("refusal fixture");
    let refusals = [DrawingRefusalCode::NotFinite].map(|code| (code.key(), code.sentences()));
    for (key, (en, de)) in refusals.into_iter().chain(DrawingLossCode::ALL.map(|code| (code.key(), code.sentences()))) {
        let row = fixture.get(key).expect("fixture row");
        assert_eq!(row.get("en").and_then(|value| value.as_str()), Some(en), "{key}");
        assert_eq!(row.get("de").and_then(|value| value.as_str()), Some(de), "{key}");
    }
}

#[test]
fn an_adjustment_is_one_shared_notice_per_code() {
    let mut notices = Vec::new();
    note_loss(&mut notices, DrawingLossCode::ImageDropped, "first");
    note_loss(&mut notices, DrawingLossCode::ImageDropped, "second");
    let [notice] = notices.as_slice() else { panic!("{notices:?}") };
    assert_eq!(notice.code.0, "export.imageDropped");
    assert_eq!([notice.text.en.as_str(), notice.text.de.as_str()], ["an image is left out: first", "ein Bild wird weggelassen: first"]);
}
