//! 🧰️ ISO 16757 standard windows: the shared checks window over the entity kinds of ISO 16757 and the catalogue tree helpers of the artifact panel.

use semio_framework_value::DslValue;
use semio_s_artifact_norm_iso16757_scene::ENTITY_KINDS;
use semio_s_plugin_norm_app_surface::StandardWindows;
use std::sync::OnceLock;

semio_s_plugin_norm_results_config::norm_results_window_config_owner!(ChecksWindowConfigOwner, "norm-iso16757-checks");

/// 🧰️ The standard windows of ISO 16757.
pub fn standard() -> &'static StandardWindows {
    static STANDARD: OnceLock<StandardWindows> = OnceLock::new();
    STANDARD.get_or_init(|| StandardWindows::new("iso16757", ENTITY_KINDS.iter().map(|kind| (kind.collection, kind.label_en, kind.label_de))))
}

pub use crate::handcrafted::projection::tree_of;

/// 🌲️ The catalogue tree of the host's document.
pub fn tree(host: &crate::Host) -> DslValue {
    tree_of(host.document())
}
