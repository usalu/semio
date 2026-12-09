//! 🧰️ DIN EN 16798 standard windows: the shared checks, outliner and properties windows over the entity kinds of DIN EN 16798.

use semio_s_artifact_norm_din16798_scene::ENTITY_KINDS;
use semio_s_plugin_norm_app_surface::StandardWindows;
use std::sync::OnceLock;

semio_s_plugin_norm_results_config::norm_results_window_config_owner!(ChecksWindowConfigOwner, "norm-din16798-checks");

/// 🧰️ The standard windows of DIN EN 16798.
pub fn standard() -> &'static StandardWindows {
    static STANDARD: OnceLock<StandardWindows> = OnceLock::new();
    STANDARD.get_or_init(|| StandardWindows::new("din16798", ENTITY_KINDS.iter().map(|kind| (kind.collection, kind.label_en, kind.label_de))))
}
