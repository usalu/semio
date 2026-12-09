//! 🧰️ DIN V 18599 standard windows: the shared checks, outliner and properties windows over the entity kinds of DIN V 18599.

use semio_s_artifact_norm_din18599_scene::ENTITY_KINDS;
use semio_s_plugin_norm_app_surface::StandardWindows;
use std::sync::OnceLock;

semio_s_plugin_norm_results_config::norm_results_window_config_owner!(ChecksWindowConfigOwner, "norm-din18599-checks");

/// 🧰️ The standard windows of DIN V 18599.
pub fn standard() -> &'static StandardWindows {
    static STANDARD: OnceLock<StandardWindows> = OnceLock::new();
    STANDARD.get_or_init(|| StandardWindows::new("din18599", ENTITY_KINDS.iter().map(|kind| (kind.collection, kind.label_en, kind.label_de))))
}
