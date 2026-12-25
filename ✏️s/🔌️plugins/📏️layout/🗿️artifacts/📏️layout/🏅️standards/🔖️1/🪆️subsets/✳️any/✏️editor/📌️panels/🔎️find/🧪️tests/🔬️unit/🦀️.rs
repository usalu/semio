use super::*;
use crate::terminology::layout_labels;
use semio_s_artifact_layout_layout_model::Frame;

#[test]
fn the_status_counts_matches_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let story_id = document.pages.iter().flat_map(|page| &page.frames).find_map(|frame| match frame { Frame::Text { story_id, .. } => Some(story_id.clone()), _ => None }).unwrap();
    document.stories.retain(|story| story.id == story_id);
    (document.stories[0].content, document.stories[0].style_runs) = (fixture["content"].as_str().unwrap().into(), Vec::new());
    for case in fixture["cases"].as_array().unwrap() {
        let state = LayoutFindState { query: case["query"].as_str().unwrap().into(), story_id: story_id.clone(), at: case["at"].as_u64().unwrap() as u32, length: case["length"].as_u64().unwrap() as u32, ..Default::default() };
        for (locale, key) in [(semio_plugin::Locale::En, "en"), (semio_plugin::Locale::De, "de")] {
            let labels = layout_labels(&semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native));
            assert_eq!(status(&document, &state, labels), case[key].as_str().unwrap(), "{case}");
        }
    }
}
