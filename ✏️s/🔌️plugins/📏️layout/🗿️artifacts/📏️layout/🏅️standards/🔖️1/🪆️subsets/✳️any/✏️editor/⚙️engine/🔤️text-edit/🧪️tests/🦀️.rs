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

#[test]
fn bold_and_italic_switch_the_selected_bytes_and_reuse_matching_styles() {
    use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
    let run = |row: &Value| TextStyleRun { start: row[0].as_u64().unwrap(), end: row[1].as_u64().unwrap(), paragraph_style_id: row[2].as_str().map(str::to_owned), character_style_id: row[3].as_str().map(str::to_owned) };
    let character = |row: &Value| CharacterStyle { id: text(row, "id").into(), name: None, font_family: None, font_size: row["fontSize"].as_f64(), font_weight: row["fontWeight"].as_u64().map(|weight| weight as u32), italic: row["italic"].as_bool(), color: None, tracking: None };
    for case in corpus()["emphasis"].as_array().unwrap() {
        let mut doc = default_document();
        let template = doc.paragraph_styles[0].clone();
        doc.paragraph_styles = case["paragraphs"].as_object().unwrap().iter().map(|(id, weight)| semio_s_artifact_layout_layout_model::ParagraphStyle { id: id.clone(), font_weight: weight.as_u64().unwrap() as u32, ..template.clone() }).collect();
        doc.paragraph_styles.sort_by_key(|style| style.id != "body");
        doc.character_styles = case["characters"].as_array().unwrap().iter().map(character).collect();
        let story = TextStory { id: "story".into(), content: "abcdef".into(), style_runs: case["runs"].as_array().unwrap().iter().map(run).collect() };
        let emphasis = if case["emphasis"] == "bold" { TextEmphasis::Bold } else { TextEmphasis::Italic };
        let change = toggled_emphasis(&doc, &story, case["from"].as_u64().unwrap(), case["to"].as_u64().unwrap(), emphasis, |at| format!("new-{at}"));
        assert_eq!(change.runs, case["expected"].as_array().unwrap().iter().map(run).collect::<Vec<_>>(), "{}", text(case, "name"));
        let created: Vec<_> = change.created.iter().map(|style| (style.id.clone(), style.font_weight, style.italic, style.font_size)).collect();
        let wanted: Vec<_> = case["created"].as_array().unwrap().iter().map(character).map(|style| (style.id, style.font_weight, style.italic, style.font_size)).collect();
        assert_eq!(created, wanted, "{}", text(case, "name"));
    }
}

#[test]
fn a_face_pending_at_the_caret_follows_what_is_typed_there() {
    for case in corpus()["pending"].as_array().unwrap() {
        let mut session = TextEditSession::new("t".into(), "frame", "story", "Text".into(), text(case, "after"));
        let caret = case["caret"].as_u64().unwrap() as u32;
        session.selection = vec![caret, caret];
        let held = PendingFace { bold: Some(true), italic: None, from: case["from"].as_u64().unwrap() as u32, to: case["to"].as_u64().unwrap() as u32 };
        session.pending = Some(held);
        session.follow_pending(text(case, "before"));
        let expected = case["expected"].as_array().map(|range| PendingFace { from: range[0].as_u64().unwrap() as u32, to: range[1].as_u64().unwrap() as u32, ..held });
        assert_eq!(session.pending, expected, "{}", text(case, "name"));
        assert_eq!(TextEditSession::read(&session.write()), Some(session), "{}", text(case, "name"));
    }
}

#[test]
fn text_typed_at_a_caret_carries_the_face_a_splice_extends() {
    use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
    let mut doc = default_document();
    doc.paragraph_styles[0].font_weight = 400;
    doc.character_styles = vec![CharacterStyle { id: "strong".into(), name: None, font_family: None, font_size: None, font_weight: Some(700), italic: None, color: None, tracking: None }];
    for case in corpus()["carried"].as_array().unwrap() {
        let style_runs = case["runs"].as_array().unwrap().iter().map(|row| TextStyleRun { start: row[0].as_u64().unwrap(), end: row[1].as_u64().unwrap(), paragraph_style_id: None, character_style_id: row[3].as_str().map(str::to_owned) }).collect();
        let story = TextStory { id: "story".into(), content: "abcdef".into(), style_runs };
        let at = case["at"].as_u64().unwrap();
        assert_eq!(carries_at(&doc, &story, at, TextEmphasis::Bold), case["bold"].as_bool().unwrap(), "{}", text(case, "name"));
        let typed = semio_s_artifact_layout_layout_model::story_splice::splice(&story, at as usize, 0, "x").unwrap();
        assert_eq!(carries_at(&doc, &typed, at, TextEmphasis::Bold), case["bold"].as_bool().unwrap(), "{} after typing", text(case, "name"));
    }
}

#[test]
fn page_fields_are_tokens_in_the_field_and_characters_in_the_story() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_owned();
    for row in corpus["fields"]["stories"].as_array().unwrap() {
        assert_eq!(field_text(&text(&row["story"])), text(&row["shown"]), "{}", row["name"]);
        assert_eq!(story_text(&text(&row["shown"])), text(&row["story"]), "{}", row["name"]);
        for pair in row["units"].as_array().unwrap() {
            assert_eq!(u64::from(story_units(&text(&row["shown"]), pair[0].as_u64().unwrap() as u32)), pair[1].as_u64().unwrap(), "{} {pair}", row["name"]);
        }
    }
    for row in corpus["fields"]["edits"].as_array().unwrap() {
        assert_eq!(whole_tokens(&text(&row["before"]), &text(&row["after"])), text(&row["kept"]), "{}", row["name"]);
    }
}

#[test]
fn backspace_at_the_start_of_a_listed_paragraph_takes_it_out_of_the_list() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.paragraph_styles[0].list_kind = Some("bullet".into());
    document.stories[0].content = "one\ntwo\nthree".into();
    document.stories[0].style_runs.clear();
    let joined = StoryEdit { offset: 3, delete: 1, insert: String::new() };
    let end = list_end(&document, &document.stories[0], &joined, Some(4), "plain".into()).expect("the list ends");
    let created = end.created.expect("a style without the list");
    assert_eq!((created.id.as_str(), created.list_kind.as_deref(), created.font_size), ("plain", None, document.paragraph_styles[0].font_size));
    assert_eq!(end.runs.iter().map(|run| (run.start, run.end, run.paragraph_style_id.as_deref())).collect::<Vec<_>>(), [(4, 8, Some("plain"))]);
    assert!(list_end(&document, &document.stories[0], &joined, Some(3), "plain".into()).is_none(), "forward delete still joins the paragraphs");
    assert!(list_end(&document, &document.stories[0], &StoryEdit { offset: 0, delete: 1, insert: String::new() }, Some(1), "plain".into()).is_none());
    document.paragraph_styles.push(created);
    document.stories[0].style_runs = end.runs;
    assert!(list_end(&document, &document.stories[0], &joined, Some(4), "other".into()).is_none(), "a plain paragraph is joined as usual");
}

#[test]
fn only_another_authors_story_makes_the_field_adopt_it() {
    for case in corpus()["echoes"].as_array().unwrap() {
        let typed: Vec<&str> = case["typed"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        let mut session = TextEditSession::new("t".into(), "frame", "story", "Text".into(), typed[0]);
        for value in &typed[1..] {
            session.input(typed[0], value, 0);
        }
        assert_eq!(session.published_revision(text(case, "painted")) != 0, case["adopts"].as_bool().unwrap(), "{}", text(case, "name"));
        assert_eq!(TextEditSession::read(&session.write()), Some(session), "{}", text(case, "name"));
    }
}
