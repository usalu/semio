//! ↩️ Which `undo` and `redo` this session refuses. Language-neutral cases: `🧫️fixtures/↩️other-writers.json`.
use super::*;

#[test]
fn undo_and_redo_refuse_only_what_another_writer_added_after_the_session_opened() {
    let cases: Value = serde_json::from_str(include_str!("🧫️fixtures/↩️other-writers.json")).expect("cases");
    for case in cases.as_array().expect("rows") {
        let foreign = case["addedByAnother"].as_array().expect("ids").iter().filter_map(Value::as_str).map(str::to_string).collect();
        let target = taken_edit(case["verb"].as_str().expect("verb"), case["nextUndo"].as_str(), case["nextRedo"].as_str());
        assert_eq!(target.filter(|edit| added_by_another(&foreign, edit)), case["refused"].as_str(), "{}", case["name"]);
    }
}

#[test]
fn the_refusal_names_the_edit_and_the_way_out_in_english_and_german() {
    let entries = vec![json!({ "editId": "edit-other-1", "seq": 7 })];
    for verb in ["undo", "redo"] {
        let reason = other_writers_edit(verb, "edit-other-1", &entries);
        assert_eq!(reason["code"], "other-writers-edit");
        assert_eq!((reason["editId"].as_str(), reason["entrySeq"].as_u64()), (Some("edit-other-1"), Some(7)));
        for language in ["en", "de"] {
            let message = reason["message"][language].as_str().expect("message");
            assert!(message.contains("edit-other-1") && message.contains("history_apply") && message.contains("revertToCommand"), "{language}: {message}");
        }
    }
}
