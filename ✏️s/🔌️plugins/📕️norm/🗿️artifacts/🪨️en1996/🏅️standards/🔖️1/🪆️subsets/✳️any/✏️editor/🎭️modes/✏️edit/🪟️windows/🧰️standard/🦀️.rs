//! 🧰️ EN 1996 standard windows: the shared checks, outliner and properties windows over the entity kinds of EN 1996.

use semio_s_artifact_norm_en1996_scene_kit::ENTITY_KINDS;
use semio_s_plugin_norm_app_surface::StandardWindows;
use std::sync::OnceLock;

semio_s_plugin_norm_results_config::norm_results_window_config_owner!(ChecksWindowConfigOwner, "norm-en1996-checks");

/// 🧰️ The standard windows of EN 1996.
pub fn standard() -> &'static StandardWindows {
    static STANDARD: OnceLock<StandardWindows> = OnceLock::new();
    STANDARD.get_or_init(|| StandardWindows::new("en1996", ENTITY_KINDS.iter().map(|kind| (kind.collection, kind.label_en, kind.label_de))))
}
