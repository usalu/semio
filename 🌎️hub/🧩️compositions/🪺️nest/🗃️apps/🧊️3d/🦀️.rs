//! 🪪️ Nest 3d artifact declaration in its own compilation unit.

/// 🧩️ Declares the Nest 3d artifact for the shared app fleet.
pub fn artifact() -> semio_plugin::declarations::ArtifactDeclaration<semio_hub_nest_apps::NestApps> {
    semio_s_artifact_nest_3d::artifact::<semio_hub_nest_apps::NestApps>()
}

/// 🧬️ Registers editor and viewer mutation rosters for Nest 3d.
pub fn register_mutation_rosters(builder: semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_nest_apps::NestApps>) -> semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_nest_apps::NestApps> {
    builder
        .editor_mutation_roster::<semio_s_artifact_nest_3d::editor::nest3d::Nest3dEditor>()
        .viewer_mutation_roster::<semio_s_artifact_nest_3d::viewer::nest3d::Nest3dViewer>()
}
