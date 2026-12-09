//! 🧰️ ISO 16757 standard windows: the shared checks window over the entity kinds of ISO 16757 and the catalogue tree helpers of the artifact panel.

use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_artifact_norm_iso16757_scene::ENTITY_KINDS;
use semio_s_plugin_norm_app_surface::StandardWindows;
use std::sync::OnceLock;

semio_s_plugin_norm_results_config::norm_results_window_config_owner!(ChecksWindowConfigOwner, "norm-iso16757-checks");

/// 🧰️ The standard windows of ISO 16757.
pub fn standard() -> &'static StandardWindows {
    static STANDARD: OnceLock<StandardWindows> = OnceLock::new();
    STANDARD.get_or_init(|| StandardWindows::new("iso16757", ENTITY_KINDS.iter().map(|kind| (kind.collection, kind.label_en, kind.label_de))))
}

/// 🌳️ The outline tree of a catalogue: the catalogue lists lifted to the top level beside the geometry objects (the object map flattened to rows) and the dictionary lists, so every registry collection is a top-level list of rows with an `id`.
pub fn tree_of(document: &Iso16757Snapshot) -> DslValue {
    let tree = document.to_value();
    let lifted = |path: &[&str]| path.iter().try_fold(&tree, |value, key| value.get(key)).cloned().unwrap_or(DslValue::Array(Vec::new()));
    let objects = match lifted(&["geometry", "objects"]) {
        DslValue::Object(entries) => DslValue::Array(entries.into_iter().map(|(_, row)| row).collect()),
        other => other,
    };
    DslValue::object([
        ("productGroups".to_string(), lifted(&["catalogue", "productGroups"])),
        ("productClasses".to_string(), lifted(&["catalogue", "productClasses"])),
        ("productSeries".to_string(), lifted(&["catalogue", "productSeries"])),
        ("products".to_string(), lifted(&["catalogue", "products"])),
        ("productIndexes".to_string(), lifted(&["catalogue", "productIndexes"])),
        ("propertyDefinitions".to_string(), lifted(&["catalogue", "propertyDefinitions"])),
        ("geometryObjects".to_string(), objects),
        ("subjects".to_string(), lifted(&["dictionary", "subjects"])),
    ])
}

/// 🌲️ The catalogue tree of the host's document.
pub fn tree(host: &crate::Host) -> DslValue {
    tree_of(host.document())
}
