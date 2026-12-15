//! 🧩️ Owns Bitmap artifact declaration instantiation for the WFC fleet.

/// 🗂️ Declares the Bitmap artifact for the mounted WFC apps.
pub fn artifact() -> semio_plugin::declarations::ArtifactDeclaration<semio_hub_wfc_apps::WfcApps> {
    semio_s_artifact_wfc_bitmap::artifact::<semio_hub_wfc_apps::WfcApps>()
}

/// 🧬️ Registers the Bitmap editor and viewer mutation rosters.
pub fn register_mutation_rosters(builder: semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_wfc_apps::WfcApps>) -> semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_wfc_apps::WfcApps> {
    builder.editor_mutation_roster::<semio_s_artifact_wfc_bitmap::editor::bitmap::BitmapEditor>()
        .viewer_mutation_roster::<semio_s_artifact_wfc_bitmap::viewer::bitmap::BitmapViewer>()
}
