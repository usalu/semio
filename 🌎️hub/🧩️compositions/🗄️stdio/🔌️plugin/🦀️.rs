//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioApps: PluginApp {
        StdioMarkdownEditorApps(semio_hub_stdio_md_editor_apps::StdioMarkdownEditorApps),
        StdioMarkdownViewerApps(semio_hub_stdio_md_viewer_apps::StdioMarkdownViewerApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioApps>, PluginAssemblyError> {
    let (definitions, catalog) = semio_hub_stdio_catalog_definition::prepared_assembly()?;
    let registry = semio_s_artifact_stdio_contract::registry::ContributionRegistry::beside_prepared(vec![semio_s_artifact_stdio_binary::contribution(), semio_s_artifact_stdio_md::contribution(), semio_s_artifact_stdio_epw::contribution(), semio_s_artifact_stdio_idf::contribution()], &definitions)?;
    let plan = semio_s_plugin_stdio::AssemblyPlan::new(&registry, semio_s_plugin_stdio::AssemblyOwner { plugin_id: "stdio", package_id: semio_hub_stdio_catalog_definition::component_package_id()?, package_version: env!("CARGO_PKG_VERSION") })?;
    build(plan, Some(definitions), catalog)
}

fn build(plan: semio_s_plugin_stdio::AssemblyPlan, definitions: Option<Vec<semio_plugin::ArtifactDefinition>>, catalog: semio_framework::TopicContribution) -> Result<Plugin<StdioApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioApps>::new("stdio").label(semio_plugin::LocalizedLabel::native("Stdio", "Stdio")).version(env!("CARGO_PKG_VERSION")).package_id(semio_hub_stdio_catalog_definition::component_package_id()?).schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).schema_documents("stdio", semio_hub_stdio_catalog_definition::CATALOG_SCHEMA_DOCUMENTS);
    builder = match definitions { Some(definitions) => plan.apply_prepared(builder, definitions)?, None => plan.apply(builder) };
    builder = builder.registered::<semio_hub_stdio_md_editor_registration::MdEditorCreate>(semio_hub_stdio_md_editor_registration::md_editor_registration());
    builder = builder.registered::<semio_hub_stdio_md_viewer_registration::MdViewerCreate>(semio_hub_stdio_md_viewer_registration::md_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_md::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.contributes_topic(catalog).try_build()?;
    plugin.manifest.tags = vec!["stdio".into()];
    Ok(plugin)
}

#[cfg(test)]
#[path = "../🧪️tests/🧩️prepared-assembly/🦀️.rs"]
mod tests;
