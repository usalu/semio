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
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioApps>::new("stdio").label(semio_plugin::LocalizedLabel::native("Stdio", "Stdio")).version(env!("CARGO_PKG_VERSION")).package_id(semio_hub_stdio_catalog::component_package_id()?).schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).schema_documents("stdio", semio_hub_stdio_catalog::CATALOG_SCHEMA_DOCUMENTS);
    let registry = semio_hub_stdio_catalog::selected_registry()?;
    let plan = semio_s_plugin_stdio::AssemblyPlan::new(&registry, semio_s_plugin_stdio::AssemblyOwner { plugin_id: "stdio", package_id: semio_hub_stdio_catalog::component_package_id()?, package_version: env!("CARGO_PKG_VERSION") })?;
    let catalog = semio_hub_stdio_catalog::artifact_catalog_contribution(plan.assemblies())?;
    builder = plan.apply(builder);
    builder = builder.registered::<semio_hub_stdio_md_editor_registration::MdEditorCreate>(semio_hub_stdio_md_editor_registration::md_editor_registration());
    builder = builder.registered::<semio_hub_stdio_md_viewer_registration::MdViewerCreate>(semio_hub_stdio_md_viewer_registration::md_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_md::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    builder.contributes_topic(catalog).try_build()
}
