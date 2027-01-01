//! ♻️ Rewriting-only Trinity component.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginBuilder};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// ♻️ Rewriting editor and viewer runtime fleet.
    pub enum RewritingApps: PluginApp {
        RewritingEditor(VcsArtifactApp<EditorApp<semio_s_artifact_trinity_rewriting::editor::rewriting::TrinityRewritingPlayApp>, semio_s_artifact_stdio_semio_graph_member::SemioGraphMember>),
        RewritingViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_trinity_rewriting::viewer::rewriting::TrinityRewritingViewer>, semio_s_artifact_stdio_semio_graph_member::SemioGraphMember>),
    }
}

/// 🔌 Builds the Rewriting plugin surface.
pub fn plugin() -> Result<Plugin<RewritingApps>, PluginAssemblyError> {
    PluginBuilder::<_, RewritingApps>::new("trinity")
        .label(semio_plugin::LocalizedLabel::native("Trinity", "Trinity"))
        .version("0.1.0")
        .package_id("semio:trinity")
        .declare_artifact(semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::registration::artifact::<RewritingApps>())
        .editor_mutation_roster::<semio_s_artifact_trinity_rewriting::editor::rewriting::TrinityRewritingPlayApp>()
        .viewer_mutation_roster::<semio_s_artifact_trinity_rewriting::viewer::rewriting::TrinityRewritingViewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::schema::model::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist rewriting edits to the open document".into(), optional: false })
        .try_build()
}

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, plugin, RewritingApps);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewriting_roster_and_activation_are_closed() {
        let plugin = plugin().expect("registered Rewriting plugin");
        let mut ids: Vec<_> = plugin.manifest.apps.iter().map(|app| app.id.as_str()).collect();
        ids.sort_unstable();
        assert_eq!(ids, ["s.trinity.rewriting@1/*#editor", "s.trinity.rewriting@1/*#viewer"]);
        let events = &plugin.descriptor_extras().activation_events;
        assert_eq!(events.len(), 1);
        assert!(matches!(&events[0], ActivationEvent::OnArtifactKind { kind } if kind == &semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::schema::model::artifact_kind().id));
    }
}
