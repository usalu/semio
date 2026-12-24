//! 🧫️ The text-edit corpus: rebased typing and style ranges.
use super::*;
use serde_json::Value;

fn corpus() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap()
}

#[test]
fn every_input_yields_the_edit_of_the_committed_story() {
    for case in corpus()["inputs"].as_array().unwrap() {
        let mut session = TextEditSession::new("t".into(), "frame", "story", "Text".into(), text(case, "base"));
        session.value = text(case, "value").into();
        let committed = text(case, "committed");
        let edit = session.input(committed, text(case, "input"), case["revision"].as_u64().unwrap() as u32);
        let mut scalars: Vec<char> = committed.chars().collect();
        scalars.splice(edit.offset..edit.offset + edit.delete, edit.insert.chars());
        assert_eq!(scalars.into_iter().collect::<String>(), text(case, "story"), "{}", text(case, "name"));
        assert_eq!(TextEditSession::read(&session.write()), Some(session), "{}", text(case, "name"));
    }
}

#[test]
fn a_character_style_covers_exactly_the_selected_bytes() {
    let run = |row: &Value| TextStyleRun { start: row[0].as_u64().unwrap(), end: row[1].as_u64().unwrap(), paragraph_style_id: row[2].as_str().map(str::to_owned), character_style_id: row[3].as_str().map(str::to_owned) };
    for case in corpus()["styles"].as_array().unwrap() {
        let runs: Vec<_> = case["runs"].as_array().unwrap().iter().map(run).collect();
        let actual = styled_runs(&runs, case["from"].as_u64().unwrap(), case["to"].as_u64().unwrap(), case["style"].as_str());
        assert_eq!(actual, case["expected"].as_array().unwrap().iter().map(run).collect::<Vec<_>>(), "{}", text(case, "name"));
    }
}
