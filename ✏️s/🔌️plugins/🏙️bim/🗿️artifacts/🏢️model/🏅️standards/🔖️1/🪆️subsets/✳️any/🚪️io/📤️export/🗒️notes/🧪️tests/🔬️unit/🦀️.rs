//! 🔬️ Every code has both texts with the same placeholders, the tables are the committed catalogue, and equal notes are grouped.
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::{render, Note, KINDS, MAXIMUM_LINES, NOTES, SKIPPED};

fn catalogue() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../../../🚪️io/📤️export/🗒️notes/🧫️fixtures/🔣️.json")).expect("the catalogue")
}

fn placeholders(text: &str) -> Vec<String> {
    let mut found: Vec<String> = text.split('{').skip(1).filter_map(|part| part.split_once('}')).map(|(index, _)| index.to_string()).collect();
    found.sort();
    found
}

#[test]
fn every_code_has_both_texts_with_the_same_arguments_as_the_catalogue() {
    for (group, table) in [("kinds", KINDS), ("skipped", SKIPPED), ("notes", NOTES)] {
        let entries = catalogue()[group].as_object().expect("a group").clone();
        assert_eq!(table.len(), entries.len(), "{group}");
        for (code, en, de) in table {
            assert_eq!((entries[*code]["en"].as_str(), entries[*code]["de"].as_str()), (Some(*en), Some(*de)), "{group} {code}");
            assert!(!en.is_empty() && !de.is_empty(), "{group} {code}");
            assert_eq!(placeholders(en), placeholders(de), "{group} {code}");
        }
    }
}

#[test]
fn equal_notes_become_one_line_and_the_report_is_bounded() {
    let roofs: Vec<Note> = (0..12).map(|index| Note::new("type-unrated-no-layers").arg("roof").arg(format!("r{index}"))).collect();
    assert_eq!(render(&roofs, false), ["roof type r0, r1, r2, r3, r4, r5, r6, r7, +4 has no layers, so its surfaces have no U-value (×12)"]);
    let walls = [Note::skipped("wall", "w1", "footprint-collapses"), Note::skipped("wall", "w2", "footprint-collapses")];
    assert_eq!(render(&walls, false), ["wall w1, w2: its footprint collapses (×2)"]);
    assert!(render(&walls, true)[0].starts_with("Wand w1, w2: "));
    let many: Vec<Note> = (0..MAXIMUM_LINES + 3).map(|index| Note::new("no-thermal-data").arg("s").arg("wall").arg(format!("e{index}"))).collect();
    let lines = render(&many, false);
    assert_eq!((lines.len(), lines[MAXIMUM_LINES].as_str()), (MAXIMUM_LINES + 1, "3 further notes are not listed"));
}
