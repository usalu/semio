//! 🕰️ Choosing a font: done, undone, redone and interleaved with another author's edits of the same text.
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation;
use semio_s_artifact_draw_drawing_mutations::{inverse_drawing_mutation, DrawingMutation};
use std::collections::BTreeMap;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧵️replace-text-path/🧵️follows/📸️snapshot/⬅️before/🔣️.json"));
static LAW: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("🧫️fixtures/🔣️.json"));

#[semio_framework_async_macros::async_test]
async fn a_chosen_font_is_done_undone_and_redone_beside_another_authors_edits() {
    let law: serde_json::Value = serde_json::from_str(*LAW).expect("law decodes");
    let mut document: DrawingSnapshot = serde_json::from_str(*BEFORE).expect("snapshot decodes");
    let mut kept = BTreeMap::<String, (DrawingMutation, Vec<DrawingMutation>)>::new();
    for step in law["steps"].as_array().unwrap() {
        if !step["apply"].is_null() {
            let mutation: DrawingMutation = serde_json::from_value(step["apply"].clone()).expect("mutation decodes");
            if let Some(name) = step["keep"].as_str() {
                kept.insert(name.to_string(), (mutation.clone(), inverse_drawing_mutation(&document, &mutation).expect("inverse")));
            }
            apply_drawing_mutation(&mut document, &mutation).expect("applies");
        } else if let Some(name) = step["undo"].as_str() {
            for mutation in &kept[name].1 {
                apply_drawing_mutation(&mut document, mutation).expect("undo applies");
            }
        } else {
            apply_drawing_mutation(&mut document, &kept[step["redo"].as_str().unwrap()].0).expect("redo applies");
        }
        let Some(DrawingLayerNode::Text(text)) = find_drawing_layer(&document, law["layerId"].as_str().unwrap()) else { panic!("text layer") };
        let font = text.font.as_ref().map(|font| serde_json::json!({ "family": font.family.to_string_owner() }));
        assert_eq!((font.unwrap_or(serde_json::Value::Null), text.content.to_string_owner()), (step["font"].clone(), step["content"].as_str().unwrap().to_string()), "{}", step["name"]);
    }
}
