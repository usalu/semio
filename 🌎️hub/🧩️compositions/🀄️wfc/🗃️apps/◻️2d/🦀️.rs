//! 🪪️ WFC 2d artifact declaration in its own compilation unit.

/// 🧩️ Declares the WFC 2d artifact for the shared app fleet.
pub fn artifact() -> semio_plugin::declarations::ArtifactDeclaration<semio_hub_wfc_apps::WfcApps> {
    semio_s_artifact_wfc_2d::artifact::<semio_hub_wfc_apps::WfcApps>()
}

/// 🧬️ Registers editor and viewer mutation rosters for WFC 2d.
pub fn register_mutation_rosters(builder: semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_wfc_apps::WfcApps>) -> semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_wfc_apps::WfcApps> {
    builder
        .editor_mutation_roster::<semio_s_artifact_wfc_2d::editor::wfc2d::Wfc2dEditor>()
        .viewer_mutation_roster::<semio_s_artifact_wfc_2d::viewer::wfc2d::Wfc2dViewer>()
}
