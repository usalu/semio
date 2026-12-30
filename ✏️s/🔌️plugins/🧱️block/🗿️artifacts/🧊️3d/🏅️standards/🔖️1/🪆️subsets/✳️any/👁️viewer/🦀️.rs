//! 👁️ Block 3D viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `Block3dViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<Block3dViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact or draft mutation.
//! MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use crate::modes::view;
use crate::modes::view::windows::world;
use semio_s_artifact_block_3d_model::{Block3dSnapshot, BLOCK3D_DIALECT, BLOCK_3D_SCHEMA};
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
// 🚧️ SDK GAP: see the identical note in `✏️editor/🦀️.rs` — `Dialect`/`InteractionView` are
// only reachable through `app`, not yet in the crate-root re-export list (`ArtifactViewer`/`Viewer`/
// `ViewEmit` are — closed by W0-F).
use semio_plugin::app::{Dialect, InteractionView};
use semio_plugin::{ArtifactViewer, ViewEmit, Viewer};
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Block3dViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for Block3dViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(Block3dViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Block3dViewer;

impl ArtifactViewer for Block3dViewer {
    type Snapshot = Block3dSnapshot;
    type Members = semio_s_artifact_stdio_semio_kit_member::SemioKitMember;
    type Mutation = semio_s_artifact_block_3d_mutations::Block3dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Block3dViewCommand;

    /// 🌱️ Restores only the content-addressed catalog named by the current snapshot.
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
        Ok(semio_s_artifact_block_3d_model::genesis_catalog_pack(snapshot, slot, child_id))
    }

    const DIALECT: Dialect = BLOCK3D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_3D_SCHEMA;

    /// 🔐️ The document-store disposal catalogue — the SAME one the sibling editor installs
    /// (`♻️retirement/document_store_owners`), because a viewer owns exactly the same document.
    ///
    /// 🐛️ Left at the trait default (`None`) this surface could never close: every close ladder of a
    /// mounted `ViewerApp<Block3dViewer>` failed with `interactive-job.close-owned-disposer-missing`
    /// ("app owner did not provide the required bounded disposer for document-store") and the store
    /// then reached `Drop` without its terminal-empty witness. Read-only says nothing about
    /// ownership: a viewer allocates the same envelope and must retire it the same way.
    /// 🔐️ The bounded store DISPOSERS this surface's close ladder drives. Owners alone are not enough:
    /// `drive_artifact_owned_disposer` faults `interactive-job.close-owned-disposer-missing` ("app owner
    /// did not provide the required bounded disposer for document-store") on the FIRST close turn when a
    /// lane's disposer is `None`, so a mounted `ViewerApp<Block3dViewer>` still could not close with the
    /// owners installed. Same catalogue the sibling editor installs, narrowed to this surface's
    /// `NoConfig`/`NoPresence`/`NoTransient` lanes (the shape `🌊️flow`'s viewer declares).
    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    /// 🔁️ A saved document may hold history without a head, as an undone example switch does, so the store replays it.
    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(semio_os_kernel::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), semio_os_kernel::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners(grant))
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

    /// 🚀️ Boots on the `hexagonal-cut-concrete-forest-left` fixture rather than the empty document —
    /// a viewer has no `setActiveExample` action at all (its sole command is `Noop`), so an empty boot
    /// document made this surface permanently blank. See `dsl::block3d_boot_snapshot`.
    fn reference_birth()->Option<fn()->Result<Block3dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot())
    })}

    /// 👁️ Structurally read-only: the sole `Block3dViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// orbit, "jump to representation") is a pure addition here, never a signature change.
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
            world::BODY_KEY => world::render(doc.snapshot, view_state.locale)?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block3d viewer unknown-body label admission failed"))?,
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_block3d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(BLOCK3D_DIALECT).document(["semio", "block", "3d"]).icon_id("box").mode_def(view::definition()).default_mode_id(view::BLOCK3D_VIEW_MODE_VIEW).window_kind_def(world::definition()).default_layout(view::layout()).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🪢️Mounts
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod modes {
    #[path = "🎭️modes/👁️view/🦀️.rs"]
    pub mod view;
}
#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
//#endregion 🪢️Mounts
