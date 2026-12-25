//! 🪪️ Nest 2d artifact declaration in its own compilation unit.

/// 🧩️ Declares the Nest 2d artifact for the shared app fleet.
pub fn artifact() -> semio_plugin::declarations::ArtifactDeclaration<semio_hub_nest_apps::NestApps> {
    semio_s_artifact_nest_2d::artifact::<semio_hub_nest_apps::NestApps>()
}

/// 🧬️ Registers editor and viewer mutation rosters for Nest 2d.
pub fn register_mutation_rosters(builder: semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_nest_apps::NestApps>) -> semio_plugin::PluginBuilder<semio_plugin::app::Ready, semio_hub_nest_apps::NestApps> {
    builder
        .editor_mutation_roster::<semio_s_artifact_nest_2d::editor::nest2d::Nest2dEditor>()
        .viewer_mutation_roster::<semio_s_artifact_nest_2d::viewer::nest2d::Nest2dViewer>()
}
