//! 🧰️ VDI 3805 standard windows: the shared checks window over the entity kinds of VDI 3805 and the catalogue tree helpers of the artifact panel.

use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_norm_vdi3805_scene::ENTITY_KINDS;
use semio_s_plugin_norm_app_surface::StandardWindows;
use std::sync::OnceLock;

semio_s_plugin_norm_results_config::norm_results_window_config_owner!(ChecksWindowConfigOwner, "norm-vdi3805-checks");

/// 🧰️ The standard windows of VDI 3805.
pub fn standard() -> &'static StandardWindows {
    static STANDARD: OnceLock<StandardWindows> = OnceLock::new();
    STANDARD.get_or_init(|| StandardWindows::new("vdi3805", ENTITY_KINDS.iter().map(|kind| (kind.collection, kind.label_en, kind.label_de))))
}

/// 🌲️ The value tree the outline reads: the nested product rows under their dotted document path and the id-keyed geometries and curves lifted to row lists, so every entity group is a list of rows with an `id`.
pub fn tree(host: &crate::Host) -> DslValue {
    let document = host.document();
    DslValue::Object(vec![
        (semio_s_artifact_norm_vdi3805_scene::PRODUCTS.to_owned(), DslValue::Array(document.catalog.products.iter().map(ToValue::to_value).collect())),
        (semio_s_artifact_norm_vdi3805_scene::GEOMETRY.to_owned(), DslValue::Array(document.geometry.values().map(ToValue::to_value).collect())),
        (semio_s_artifact_norm_vdi3805_scene::CURVES.to_owned(), DslValue::Array(document.curves.values().map(ToValue::to_value).collect())),
    ])
}
