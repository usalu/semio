use super::file::ImportCubeFile;
use super::*;

#[test]
fn a_picked_cube_reaches_the_draft_or_the_named_layers_and_a_broken_one_is_refused() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let document = RasterSnapshot::default();
    let history = semio_plugin::HistoryView::empty();
    let config = RasterConfig::default();
    let run = |layer_ids: Vec<String>, text: &str| {
        let command = ImportCubeFile { layer_ids, payload: text.into() };
        super::file::handle(&command, &ArtifactView::new(&document, &history), &ConfigView { snapshot: &config, window: None })
    };
    for text in fixture["accepted"].as_array().unwrap() {
        assert_eq!(run(Vec::new(), text.as_str().unwrap()).expect("a cube").config_mutations.len(), 1, "{text}");
        assert_eq!(run(vec!["grade".into()], text.as_str().unwrap()).expect("a cube").effects.len(), 1, "{text}");
    }
    for text in fixture["refused"].as_array().unwrap() {
        assert!(run(Vec::new(), text.as_str().unwrap()).is_err(), "{text}");
    }
}
