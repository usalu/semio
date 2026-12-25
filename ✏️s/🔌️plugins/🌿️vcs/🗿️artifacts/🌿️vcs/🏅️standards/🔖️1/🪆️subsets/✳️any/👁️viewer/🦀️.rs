//! 🌿️ VCS viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `VcsViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<VcsViewer>` (framework SDK) is
//! the sole runtime adapter, so this file can never structurally emit an artifact or draft mutation.
//! MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

use crate::viewer::vcs::modes::view;
use crate::viewer::vcs::modes::view::windows::history;
use crate::{VcsSnapshot, VCS_DIALECT, VCS_DOCUMENT_SCHEMA};
use semio_plugin::ArtifactView;
use semio_plugin::ComponentTree;
use semio_plugin::ConfigView;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::UiAssemblyResult;
// 🚧️ SDK GAP: `InteractionView` is only reachable through `app`, not yet in the crate-root
// re-export list (same gap the sibling editor surface's own note documents).
use semio_plugin::app::InteractionView;
use {semio_plugin::ArtifactViewer,semio_framework_artifact_reference::Dialect,semio_plugin::ViewEmit,semio_plugin::Viewer};
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert, `Default`-deriving variant — real per-command payload modules the way
/// `✏️editor/🎮️commands/*` carries them would be pure ceremony for a surface that never dispatches
/// anything through `handle`. `Default` is required by `artifact_app_laws::assert_viewer_never_mutates::<V>()`
/// (contract §2.5) to synthesize a representative command with no caller-supplied value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum VcsViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for VcsViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(VcsViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct VcsViewer;

impl ArtifactViewer for VcsViewer {
    type Snapshot = VcsSnapshot;
    type Mutation = crate::VcsDemoMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = VcsViewCommand;

    const DIALECT: Dialect = VCS_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = VCS_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<VcsSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::standards::v1::subsets::any::schema::empty_vcs_snapshot())
    })}

    /// 👁️ Structurally read-only: the sole `VcsViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (e.g. a
    /// checkpoint-tree hover/expand toggle) is a pure addition here, never a signature change.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &semio_plugin::ViewModel) -> UiAssemblyResult<ComponentTree> {
        match body_key {
            history::BODY_KEY => history::render(doc.snapshot, doc.history).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_vcs_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(VCS_DIALECT).document(["semio", "vcs"]).icon_id("git-branch").mode_def(view::definition()).default_mode_id(view::VCS_VIEW_MODE_VIEW).window_kind_def(history::definition()).default_layout(view::layout()).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems5
pub mod artifact_items_5 {
/// 🧩️ App fleet capable of hosting this artifact's editor and viewer.
pub trait VcsApplication:
    semio_plugin::PluginApp + From<semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<crate::editor::vcs::VcsPlayApp>>> + From<semio_plugin::VcsArtifactApp<semio_plugin::ViewerApp<crate::viewer::vcs::VcsViewer>>>
{
}
impl<A> VcsApplication for A where
    A: semio_plugin::PluginApp
        + From<semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<crate::editor::vcs::VcsPlayApp>>>
        + From<semio_plugin::VcsArtifactApp<semio_plugin::ViewerApp<crate::viewer::vcs::VcsViewer>>>
{
}
}
//#endregion 🧩️ArtifactItems5

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::VcsViewer>>(super::create_vcs_viewer).await;
    }
}
