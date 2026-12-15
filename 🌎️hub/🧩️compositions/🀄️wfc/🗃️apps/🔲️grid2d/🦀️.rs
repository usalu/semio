//! 🧩️ Owns Grid2D artifact declaration instantiation for the WFC fleet.

/// 🗂️ Declares the Grid2D artifact for the mounted WFC apps.
pub fn artifact() -> semio_plugin::declarations::ArtifactDeclaration<semio_hub_wfc_apps::WfcApps> {
    semio_s_artifact_wfc_grid2d::artifact::<semio_hub_wfc_apps::WfcApps>()
}

/// 🧬️ Registers the Grid2d editor and viewer mutation rosters.
pub fn register_mutation_rosters(builder: semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_wfc_apps::WfcApps>) -> semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_wfc_apps::WfcApps> {
    builder.editor_mutation_roster::<semio_s_artifact_wfc_grid2d::editor::grid2d::Grid2dEditor>()
        .viewer_mutation_roster::<semio_s_artifact_wfc_grid2d::viewer::grid2d::Grid2dViewer>()
}
