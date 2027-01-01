//! 📷️ 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `Puzzle2dViewer` implements
//! 👁️ Puzzle 2d viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<Puzzle2dViewer>` (framework
//! SDK) is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

use crate::viewer::puzzle2d::modes::view;
use crate::viewer::puzzle2d::modes::view::windows::board;
use {crate::Puzzle2dSnapshot, crate::standards::v1::subsets::any::schema::records::PUZZLE2D_DIALECT, crate::standards::v1::subsets::any::schema::records::PUZZLE_2D_SCHEMA};
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
// 🕹️ `InteractionView` — see `✏️editor/🦀️.rs`'s identical import comment (missing top-level
// re-export from `semio_plugin`, flagged to the coordinator, not fixed here).
use semio_plugin::app::InteractionView;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
/// `#[derive(Default)]` is required by `artifact_app_laws::assert_viewer_never_mutates::<V>() where V::Command:
/// Default` (contract §2.5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Puzzle2dViewCommand {
    #[default]
    Noop,
}

semio_framework_value::artifact_retire_leaf!(Puzzle2dViewCommand);

impl protocol::OpBinary for Puzzle2dViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(Puzzle2dViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Puzzle2dViewer;

impl ArtifactViewer for Puzzle2dViewer {
    type Snapshot = Puzzle2dSnapshot;
    type Mutation = crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Puzzle2dViewCommand;

    const DIALECT: Dialect = PUZZLE2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = PUZZLE_2D_SCHEMA;



    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<NoConfig, NoConfigMutation>())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(NoPresence::default()), |_| true).expect("NoPresence is statically empty")))
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn reference_birth()->Option<fn()->Result<Puzzle2dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(Puzzle2dSnapshot::default())
    })}

    /// 👁️ Structurally read-only: the sole `Puzzle2dViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// pan/zoom) is a pure addition here, never a signature change.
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

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let node = match body_key {
            board::BODY_KEY => board::render(doc.snapshot, view_state.locale)?,
            board::FLAT_BODY_KEY => board::render_flat(doc.snapshot, view_state)?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "puzzle2d viewer unknown-body label admission failed"))?,
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_puzzle2d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(PUZZLE2D_DIALECT)
        .document(["semio", "puzzle", "2d"])
        .icon_id("puzzle")
        .mode_def(view::definition())
        .default_mode_id(view::PUZZLE2D_VIEW_MODE_VIEW)
        .window_kind_def(board::flat_definition())
        .window_kind_def(board::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests

//#endregion 🧪️Tests

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::Puzzle2dViewer>>(super::create_puzzle2d_viewer).await;
    }
}
