use super::*;
use semio_s_artifact_layout_layout_model::story_splice::splice;
use semio_s_artifact_layout_layout_model::TextStyleRun;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn request<'a>(action: FindAction, query: Option<&'a str>, replacement: Option<&'a str>) -> FindRequest<'a> {
    FindRequest { action, query, replacement, match_case: None, whole_word: None }
}

fn apply(document: &mut LayoutSnapshot, mutations: &[LayoutMutation]) {
    for mutation in mutations {
        let LayoutMutation::EditStory(leaf) = mutation else { panic!("{mutation:?}") };
        let story = document.stories.iter_mut().find(|story| story.id == leaf.id).unwrap();
        *story = splice(story, leaf.offset, leaf.delete, &leaf.insert).unwrap();
    }
}

#[test]
fn matches_follow_the_shared_fixture() {
    for case in fixture()["matches"].as_array().unwrap() {
        let found: Vec<[u64; 2]> = matches(case["text"].as_str().unwrap(), case["query"].as_str().unwrap(), case["matchCase"] == true, case["wholeWord"] == true).into_iter().map(|(at, length)| [at as u64, length as u64]).collect();
        assert_eq!(serde_json::json!(found), case["found"], "{}", case["name"]);
    }
}

#[test]
fn replace_all_keeps_the_style_of_each_match_start() {
    for case in fixture()["replaceAll"].as_array().unwrap() {
        let runs = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|row| TextStyleRun { start: row[0].as_u64().unwrap(), end: row[1].as_u64().unwrap(), paragraph_style_id: None, character_style_id: Some(row[2].as_str().unwrap().into()) }).collect::<Vec<_>>();
        let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
        document.stories = vec![TextStory { id: "s".into(), content: case["content"].as_str().unwrap().into(), style_runs: runs(&case["runs"]) }];
        let step = run(request(FindAction::ReplaceAll, case["query"].as_str(), case["replacement"].as_str()), &document, None, Locale::En).unwrap();
        apply(&mut document, &step.mutations);
        assert_eq!((document.stories[0].content.as_str(), &document.stories[0].style_runs), (case["result"].as_str().unwrap(), &runs(&case["resultRuns"])), "{}", case["name"]);
    }
}

#[test]
fn next_previous_and_replace_walk_the_placed_stories() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let story_id = document.pages.iter().flat_map(|page| &page.frames).find_map(|frame| match frame { Frame::Text { story_id, .. } => Some(story_id.clone()), _ => None }).unwrap();
    document.stories.retain(|story| story.id == story_id);
    (document.stories[0].content, document.stories[0].style_runs) = ("😀 one one".into(), Vec::new());
    let find = |action, query, replacement, document: &LayoutSnapshot, stored: Option<&LayoutFindState>| run(request(action, query, replacement), document, stored, Locale::De).unwrap();
    let first = find(FindAction::Next, Some("one"), None, &document, None);
    assert_eq!((first.state.at, first.notice.as_str()), (2, "Treffer 1 von 2."));
    assert_eq!(highlight(&document, &first.state), Some((story_id.clone(), 5, 8)), "the highlight counts bytes");
    assert_eq!(position(&document, &first.state), (Some(1), 2));
    let second = find(FindAction::Next, None, None, &document, Some(&first.state));
    assert_eq!(second.state.at, 6);
    assert_eq!(find(FindAction::Next, None, None, &document, Some(&second.state)).state.at, 2, "next wraps");
    assert_eq!(find(FindAction::Previous, None, None, &document, Some(&first.state)).state.at, 6, "previous wraps");
    let replaced = find(FindAction::Replace, None, Some("onesie"), &document, Some(&first.state));
    apply(&mut document, &replaced.mutations);
    assert_eq!(document.stories[0].content, "😀 onesie one");
    assert_eq!(replaced.state.at, 9, "the replacement itself is not found again");
    assert!(run(request(FindAction::Next, None, None), &document, None, Locale::En).is_err());
}

#[test]
fn only_a_new_query_searches_and_overflow_text_is_said() {
    let write = |field: &str, value: &str| SetFind { field: field.into(), value: value.into() };
    assert!(write("query", "one").request().is_some());
    assert!(write("query", "").request().is_none() && write("replacement", "one").request().is_none());
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut step = run(request(FindAction::Next, Some("absent"), None), &document, None, Locale::En).unwrap();
    assert!(step.target.is_none() && step.probe.is_none());
    let notice = step.notice.clone();
    located(&mut step, &document, None, Locale::En);
    assert!(step.notice.starts_with(&notice) && step.notice.contains("overflow"));
}
