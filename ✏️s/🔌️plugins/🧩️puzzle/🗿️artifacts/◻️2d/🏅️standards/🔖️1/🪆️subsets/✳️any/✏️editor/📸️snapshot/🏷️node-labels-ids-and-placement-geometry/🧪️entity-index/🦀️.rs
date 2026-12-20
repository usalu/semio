//! 🗂️ The cached index preserves first-occurrence and kind priority.
use super::*;

#[test]
fn first_occurrence_and_kind_priority_match_the_original_label_rules() {
    let snapshot = semio_framework_pack_json::json!({
        "nodes": [
            {"id":"n", "text":"first", "handles":[{"id":"h", "handleKind":"port"}]},
            {"id":"n", "text":"second", "handles":[{"id":"h", "handleKind":"other"}]}
        ],
        "targetRegions":[{"id":"n", "label":"region"}],
        "edges":[{"id":"e", "source":"n:h", "target":"n:h"}]
    });
    let index = Puzzle2dEntityIndex::new(&snapshot);
    let label = |kinds: &[String], id: &str| index.label(&snapshot, kinds, id)
        .map(|value| value.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string());
    assert_eq!(label(&[], "n").as_deref(), Some("first"));
    assert_eq!(label(&[PUZZLE2D_GRANULARITY_TARGET_REGION.to_string()], "n").as_deref(), Some("region"));
    assert_eq!(label(&[PUZZLE2D_GRANULARITY_HANDLE.to_string()], "h").as_deref(), Some("first · port"));
    assert_eq!(label(&[PUZZLE2D_GRANULARITY_EDGE.to_string()], "e").as_deref(), Some("first → first"));
    assert_eq!(label(&[], "missing"), None);
    for id in ["n", "h", "e", "missing"] {
        let cold = puzzle2d_entity_label(&snapshot, &[], id)
            .map(|value| value.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string());
        assert_eq!(label(&[], id), cold);
    }
}
