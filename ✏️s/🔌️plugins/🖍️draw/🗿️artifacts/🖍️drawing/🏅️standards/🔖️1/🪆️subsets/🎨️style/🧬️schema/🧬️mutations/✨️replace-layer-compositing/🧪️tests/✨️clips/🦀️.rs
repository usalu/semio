//! 🧪️ `replace-layer-compositing` fixture — `✨️clips`: the committed JSON quartet is the source of truth.

use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_mutations::{inverse_drawing_mutation, DrawingMutation};
use semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧫️fixtures/🧬️mutations/✨️replace-layer-compositing/✨️clips/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧫️fixtures/🧬️mutations/✨️replace-layer-compositing/✨️clips/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧫️fixtures/🧬️mutations/✨️replace-layer-compositing/✨️clips/🦠️mutation/🔣️.json"));

fn snapshot(source: &str) -> DrawingSnapshot {
    serde_json::from_str(source).expect("snapshot decodes")
}
fn mutation() -> DrawingMutation {
    serde_json::from_str(*MUTATION).expect("mutation decodes")
}

/// ▶️ The mutation carries `before` to exactly the committed `after`.
#[semio_framework_async_macros::async_test]
async fn applies_to_committed_after() {
    let mut document = snapshot(*BEFORE);
    apply_drawing_mutation(&mut document, &mutation()).expect("replace-layer-compositing applies");
    assert_eq!(document, snapshot(*AFTER));
}

/// ↩️ The inverse removes the facet the mutation installed.
#[semio_framework_async_macros::async_test]
async fn the_inverse_restores_the_group() {
    let base = snapshot(*BEFORE);
    let undo = inverse_drawing_mutation(&base, &mutation()).expect("inverse exists");
    let mut document = base.clone();
    apply_drawing_mutation(&mut document, &mutation()).expect("applies");
    for step in &undo {
        apply_drawing_mutation(&mut document, step).expect("inverse applies");
    }
    assert_eq!(layer_base(find_drawing_layer(&document, "group-a").expect("group survives")).attributes.compositing, None);
    assert_eq!(document, base);
}
