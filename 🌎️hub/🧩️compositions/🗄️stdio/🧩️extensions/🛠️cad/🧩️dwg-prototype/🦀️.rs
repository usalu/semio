//! 🖊️ Prototype-only DWG composition for the existing Stdio CAD runtime identity: the DWG editors and viewers and nothing else.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};
use semio_s_artifact_stdio_dwg_editor::editor::dwg_ac1024::{create_dwg_ac1024_editor, DwgAc1024Editor};
use semio_s_artifact_stdio_dwg_editor::viewer::dwg_ac1024::{create_dwg_ac1024_viewer, DwgAc1024Viewer};
use semio_s_artifact_stdio_dwg_editor_ac1018::editor::dwg_ac1018::{create_dwg_ac1018_editor, DwgAc1018Editor};
use semio_s_artifact_stdio_dwg_editor_ac1018::viewer::dwg_ac1018::{create_dwg_ac1018_viewer, DwgAc1018Viewer};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Mounted dispatch of the DWG editors and viewers.
    pub enum StdioDwgApps: PluginApp {
        DwgAc1018Editor(VcsArtifactApp<EditorApp<DwgAc1018Editor>>),
        DwgAc1018Viewer(VcsArtifactApp<ViewerApp<DwgAc1018Viewer>>),
        DwgAc1024Editor(VcsArtifactApp<EditorApp<DwgAc1024Editor>>),
        DwgAc1024Viewer(VcsArtifactApp<ViewerApp<DwgAc1024Viewer>>),
    }
}

macro_rules! app_create {
    ($name:ident, $app:ty, $instance:ident) => {
        /// 🏭️ Builds the instances of one DWG app.
        pub struct $name;

        impl AppCreate for $name {
            type App = StdioDwgApps;
            fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
                $instance::<$app, Self::App>(def, actor, mounted_policy, identity)
            }
        }
    };
}

app_create!(DwgAc1018EditorCreate, DwgAc1018Editor, editor_instance);
app_create!(DwgAc1018ViewerCreate, DwgAc1018Viewer, viewer_instance);
app_create!(DwgAc1024EditorCreate, DwgAc1024Editor, editor_instance);
app_create!(DwgAc1024ViewerCreate, DwgAc1024Viewer, viewer_instance);

/// 🔌️ Builds the DWG contribution from the artifact-owned registrations.
pub fn plugin() -> Result<Plugin<StdioDwgApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioDwgApps>::new("stdio-cad")
        .label(semio_plugin::LocalizedLabel::native("Stdio CAD", "Stdio CAD"))
        .version(env!("CARGO_PKG_VERSION"))
        .package_id("semio:stdio-cad")
        .schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS)
        .depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.host_artifact(semio_s_artifact_stdio_dwg::declaration(semio_s_artifact_stdio_dwg::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.registered::<DwgAc1018EditorCreate>(editor_registration::<DwgAc1018Editor>(create_dwg_ac1018_editor()));
    builder = builder.registered::<DwgAc1018ViewerCreate>(viewer_registration::<DwgAc1018Viewer>(create_dwg_ac1018_viewer()));
    builder = builder.registered::<DwgAc1024EditorCreate>(editor_registration::<DwgAc1024Editor>(create_dwg_ac1024_editor()));
    builder = builder.registered::<DwgAc1024ViewerCreate>(viewer_registration::<DwgAc1024Viewer>(create_dwg_ac1024_viewer()));
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_dwg::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    builder.try_build()
}

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, plugin, StdioDwgApps);
