//! 🔌️ Plugin root contract — typestate `Plugin::builder` registration for this owner.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp};
use semio_plugin::PluginBuilder;
use semio_plugin_instance_construction::OriginalVcsApp;
pub use semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for the raster editor and viewer surfaces.
    pub enum RasterApps: PluginApp {
        RasterEditor(semio_hub_raster_editor_app::RasterEditorApps),
        RasterViewer(semio_hub_raster_viewer_app::RasterViewerApps),
    }
}

impl From<OriginalVcsApp<EditorApp<semio_s_artifact_raster_raster_editor::RasterPlayApp>,semio_os_kernel::NoMembers>> for RasterApps {
    fn from(app: OriginalVcsApp<EditorApp<semio_s_artifact_raster_raster_editor::RasterPlayApp>,semio_os_kernel::NoMembers>) -> Self {
        Self::RasterEditor(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_raster_raster_viewer::RasterViewer>>> for RasterApps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_raster_raster_viewer::RasterViewer>>) -> Self {
        Self::RasterViewer(app.into())
    }
}
//#endregion 🗃️Apps

/// 🔌️ Builds the plugin surface for host registration. `.artifact(…)` (ticket
/// 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE W1b) replaces the old `.setup(engine::register)`
/// escape hatch; `.setup()` itself is gone (W1c) — `RasterPlayApp::app_schema()` now answers the one
/// thing it used to survive for, registered automatically by `.editor(...)` below. Ticket
/// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET: `.document_app(...)` (single mutation-capable
/// surface) split into `.editor(...)` + `.viewer(...)` (contract §2.4) — the same dialect, two roles.
/// `.activation(…)`/`.execution(…)`/`.requests(…)` (ticket
/// 26/08/17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME M1, `📓️design-abi.md` §3/§6): the host
/// activates one instance whenever a `"2d.raster"` artifact
/// (`crate::artifacts::raster::artifact_kind().id`) is opened, this plugin's actor runs `Isolated`
/// (no cross-plugin extension attachment, the SDK default holds), and it asks the broker for
/// document write access because `RasterPlayApp` persists edits back to the open document.
///
/// 📚️ The navbar dropdown reads `RasterPlayApp::examples()`, the artifact catalogue `.editor`
/// stamps onto the manifest.
pub fn plugin() -> Result<Plugin<RasterApps>, PluginAssemblyError> {
    semio_os_kernel::io::io_mechanism::io_register(crate::artifacts::raster_formats::image_hub::io_entries()).map_err(|error| PluginAssemblyError::new("raster.io-registration", error.to_string()))?;
    PluginBuilder::<_, RasterApps>::new("raster")
        .label(semio_plugin::LocalizedLabel::native("Raster", "Raster"))
        .version("0.1.0")
        .package_id("semio:raster")
        .artifact(crate::artifacts::raster::declaration(crate::artifacts::raster_formats::io_registry::entries()).map_err(PluginAssemblyError::definition)?)
        .native_editor::<semio_s_artifact_raster_raster_editor::RasterPlayApp,semio_s_artifact_raster_raster_editor::RasterNativeRegistration>(semio_s_artifact_raster_raster_editor::create_raster_app())?
        .editor_mutation_roster::<semio_s_artifact_raster_raster_editor::RasterPlayApp>()
        .viewer::<semio_s_artifact_raster_raster_viewer::RasterViewer>(semio_s_artifact_raster_raster_viewer::create_raster_viewer())
        .viewer_mutation_roster::<semio_s_artifact_raster_raster_viewer::RasterViewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: crate::artifacts::raster::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .quota(semio_plugin::kernel::QuotaSchema { memory_bytes: Some(1 << 30), ..Default::default() })
        .requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist raster edits to the open document".into(), optional: false })
        .try_build()
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
//#endregion 🧪️Tests
