//! 🧩️ Owns Grid3D artifact declaration instantiation for the WFC fleet.

/// 🗂️ Declares the Grid3D artifact for the mounted WFC apps.
pub fn artifact() -> semio_plugin::declarations::ArtifactDeclaration<semio_hub_wfc_apps::WfcApps> {
    semio_s_artifact_wfc_grid3d::artifact::<semio_hub_wfc_apps::WfcApps>()
}

/// 🧬️ Registers the Grid3d editor and viewer mutation rosters.
pub fn register_mutation_rosters(builder: semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_wfc_apps::WfcApps>) -> semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_wfc_apps::WfcApps> {
    builder.editor_mutation_roster::<semio_s_artifact_wfc_grid3d::editor::grid3d::Grid3dEditor>()
        .viewer_mutation_roster::<semio_s_artifact_wfc_grid3d::viewer::grid3d::Grid3dViewer>()
}
