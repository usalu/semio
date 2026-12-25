//! 🎫️ (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `Puzzle5dViewer`
//! 👁️ Puzzle 5D viewer — the read-only counterpart of the sibling editor module for this subset
//! implements `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<Puzzle5dViewer>`
//! (framework SDK) is the sole runtime adapter, so this file can never structurally emit an artifact
//! or draft mutation. MUST NOT import anything from the sibling editor module
//! (`policyViewerPurityBreaches`).
//!
//! 🧬️ `Snapshot`/`Mutation` are the real ARTIFACT-level types (`Puzzle5dSnapshot`/`Puzzle5dMutation`,
//! shared with the editor per contract §2.2's decode-only rule) — NOT the editor's own
//! `Puzzle5dPlaySnapshot` newtype (a `semio_framework_pack_json::Value` wrapper the play app's command layer
//! mutates); that distinction is this artifact's own pre-existing quirk, not introduced here.

use crate::Puzzle5dMutation;

use crate::Puzzle5dSnapshot;

use crate::PUZZLE5D_DIALECT;

use crate::PUZZLE_5D_SCHEMA;
use crate::viewer::puzzle5d::modes::view;
use crate::viewer::puzzle5d::modes::view::windows::board2d;
use crate::viewer::puzzle5d::modes::view::windows::world3d;
use semio_plugin::app::Dialect;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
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
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way the sibling editor's
/// `🎮️commands/*` carries them would be pure ceremony for a surface that never dispatches anything
/// through `handle`.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puzzle5dViewCommand {
    #[default]
    Noop,
}

semio_framework_value::artifact_retire_leaf!(Puzzle5dViewCommand);

impl protocol::OpBinary for Puzzle5dViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(Puzzle5dViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Puzzle5dViewer;

impl ArtifactViewer for Puzzle5dViewer {
    type Members = semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::Puzzle5dMembers;

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_os_kernel::semio_framework_composition_admission::ChildRestoreProjection<'_>, semio_plugin::Fault> {
        semio_os_kernel::semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot)
            .map_err(|error| semio_plugin::Fault::from(error.to_string()))
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
        let document = snapshot;
        semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::genesis_kind_catalogs_pack(
            &document.kind_catalogs, &document.kind_catalogs_extra, slot, child_id,
        )
    }

    type Snapshot = Puzzle5dSnapshot;
    type Mutation = Puzzle5dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Puzzle5dViewCommand;

    const DIALECT: Dialect = PUZZLE5D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = PUZZLE_5D_SCHEMA;



    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(
            |(mut owners, progress)| {
                owners.operation_wire.source = semio_s_artifact_puzzle_5d_mut_any_5::standards::v1::subsets::any::io::binary::mutations::prepared_operation_wire_source;
                owners.operation_wire = owners.operation_wire.with_original_binary_receiving();
                (owners, progress)
            },
        ))
    }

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

    fn reference_birth()->Option<fn()->Result<Puzzle5dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(Puzzle5dSnapshot::default())
    })}

    /// 👁️ Structurally read-only: the sole `Puzzle5dViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// orbit, "jump to part") is a pure addition here, never a signature change.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let node = match body_key {
            world3d::BODY_KEY => world3d::render(doc.snapshot, view_state.locale)?,
            board2d::BODY_KEY => board2d::render(doc.snapshot, view_state.locale)?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "puzzle5d viewer unknown-body label admission failed"))?,
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_puzzle5d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(PUZZLE5D_DIALECT)
        .document(["semio", "puzzle", "5d"])
        .icon_id("puzzle")
        .mode_def(view::definition())
        .default_mode_id(view::PUZZLE5D_VIEW_MODE_VIEW)
        .window_kind_def(world3d::definition())
        .window_kind_def(board2d::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🧩️ArtifactItems3
pub mod artifact_items_3 {
/// 🪪️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.1/§7.4 — lives at the
/// ARTIFACT level (not under `editor`/`viewer`) specifically so a viewer file can read it without
/// ever importing through the sibling editor module. `artifact_kind` matches this file's own
/// `"s.puzzle5d.schema.artifact"` capability row descriptor (`s.puzzle.puzzle5d`), `standard`/
/// `subset` match this file's own `🏅️standards/🔖️1/🪆️subsets/✳️any` location — canonical surface id
/// `s.puzzle.puzzle5d@1/*#editor` / `s.puzzle.puzzle5d@1/*#viewer`.
pub const PUZZLE5D_DIALECT: semio_plugin::app::Dialect =
    semio_plugin::app::Dialect { artifact_kind: "s.puzzle.puzzle5d", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };
}
//#endregion 🧩️ArtifactItems3

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::Puzzle5dViewer>>(super::create_puzzle5d_viewer).await;
    }
}
