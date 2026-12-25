//! 🔌️ Plugin root contract — typestate `Plugin::builder` registration for this owner.


#[path = "🤖️generated/📇️registry/🦀️.rs"]
pub mod graph_manifest;
use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp};
use semio_plugin::PluginBuilder;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for the flow editor and viewer surfaces; each surface owns its own app crate so the app machinery is never instantiated in one compilation unit.
    pub enum FlowApps: PluginApp {
        FlowEditor(semio_hub_flow_editor_app::FlowEditorApps),
        FlowViewer(semio_hub_flow_viewer_app::FlowViewerApps),
    }
}

impl From<VcsArtifactApp<EditorApp<crate::editor::flow::FlowPlayApp>, semio_s_artifact_stdio_semio_flow_member::SemioFlowMember>> for FlowApps {
    fn from(app: VcsArtifactApp<EditorApp<crate::editor::flow::FlowPlayApp>, semio_s_artifact_stdio_semio_flow_member::SemioFlowMember>) -> Self {
        Self::FlowEditor(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<crate::viewer::flow::FlowViewer>, semio_s_artifact_stdio_semio_flow_member::SemioFlowMember>> for FlowApps {
    fn from(app: VcsArtifactApp<ViewerApp<crate::viewer::flow::FlowViewer>, semio_s_artifact_stdio_semio_flow_member::SemioFlowMember>) -> Self {
        Self::FlowViewer(app.into())
    }
}
//#endregion 🗃️Apps

/// 🔌️ Builds the plugin surface for host registration. `.activation(…)`/`.execution(…)`/
/// `.requests(…)` (ticket 26/08/17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME M3, `📓️design-abi.md`
/// §5/§6) are this crate's proof-of-migration: the host activates one instance whenever a
/// `"computation.flow"` artifact (`crate::artifacts::flow::artifact_kind().id`) is opened, this plugin's
/// own actor runs `Isolated` (its 9 `🧩️extensions/` run `Linked` instead — see each extension's own
/// `bundle()`), and it asks the broker for document write access to persist edits.
pub fn plugin() -> Result<Plugin<FlowApps>, PluginAssemblyError> {
    PluginBuilder::<_, FlowApps>::new("flow")
        .label(semio_plugin::LocalizedLabel::native("Flow", "Flow"))
        .version("0.1.0")
        .package_id("semio:flow")
        .artifact(crate::artifacts::flow::declaration().map_err(PluginAssemblyError::definition)?)
        .editor::<crate::editor::flow::FlowPlayApp>(crate::editor::flow::create_flow_app())
        .editor_mutation_roster::<crate::editor::flow::FlowPlayApp>()
        .viewer::<crate::viewer::flow::FlowViewer>(crate::viewer::flow::create_flow_viewer())
        .viewer_mutation_roster::<crate::viewer::flow::FlowViewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: crate::artifacts::flow::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist flow graph edits to the open document".into(), optional: false })
        .requests(CapabilityRequest { id: CapabilityId("registry-query".into()), scope: "plugin".into(), reason: "list the artifacts of the open space".into(), optional: false })
        .requests(CapabilityRequest { id: CapabilityId("artifact-read".into()), scope: "plugin".into(), reason: "read and watch other artifacts of the open space".into(), optional: false })
        .requests(CapabilityRequest { id: CapabilityId("artifact-write".into()), scope: "plugin".into(), reason: "create and update other artifacts of the open space".into(), optional: false })
        .canvas_runtime_assets()
        .try_build()
}

//#region 🧪️SurfaceTests
#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
//#endregion 🧪️SurfaceTests

//#region 🪢️TaxonomyMounts
#[path = "🎟️capabilities/🦀️.rs"]
pub mod capabilities;
#[path = "🔧️setup/🦀️.rs"]
pub mod setup;
#[path = "🪪️manifest/🦀️.rs"]
pub mod manifest;
//#endregion 🪢️TaxonomyMounts

#[cfg(test)]
#[path = "🛂️manifest/🧪️tests/🔬️unit/🦀️.rs"]
mod graph_manifest_tests;
