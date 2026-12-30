//! 👁️ Block 5D viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `Block5dViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<Block5dViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_block_5d_model::{Block5dSnapshot, BLOCK5D_DIALECT, BLOCK_5D_SCHEMA};
use crate::modes::view;
use crate::modes::view::windows::{board, world};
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
// 🚧️ SDK GAP: `ArtifactViewer`/`Viewer`/`ViewEmit` are in the crate-root re-export list now
// (ticket 26/08/16 W0-F closed that gap), but `Dialect` itself is not — only reachable through
// `app`. Flagged in this packet's migration report, not fixable here (`🧰️framework/**` is
// outside this packet's lease).
use semio_plugin::app::Dialect;
use semio_plugin::{ArtifactViewer, ViewEmit, Viewer};
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Block5dViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for Block5dViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(Block5dViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Block5dViewer;

impl ArtifactViewer for Block5dViewer {
    type Snapshot = Block5dSnapshot;
    type Mutation = semio_s_artifact_block_5d_mutations::Block5dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Block5dViewCommand;

    const DIALECT: Dialect = BLOCK5D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BLOCK_5D_SCHEMA;

    /// 🔐️ The bounded store owners and DISPOSERS this read-only surface's close ladder drives — the same
    /// catalogue the sibling editor installs, narrowed to this surface's `NoConfig`/`NoPresence`/
    /// `NoTransient` lanes (the shape `🌊️flow`'s viewer declares).
    ///
    /// 🐛️ Left at the trait defaults (`None`) a mounted `ViewerApp` could never close: `close_step`
    /// faults `interactive-job.close-owned-disposer-missing` ("app owner did not provide the required
    /// bounded disposer for document-store") on its FIRST turn, and the `ArtifactStore` then reaches
    /// `Drop` without its terminal-empty witness. Read-only says nothing about ownership: a viewer
    /// allocates the same envelope and must retire it the same way.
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

    /// 📄️ Boots on the bundled `hexagonal-cut-concrete-forest-left` example document so the view's
    /// mesh window renders a real representation instead of the fallback mesh kind — the
    /// artifact-side `default_block5d_snapshot` the editor boots on too (no editor import: this is
    /// `crate::standards::v1::subsets::any::schema`).
    fn reference_birth()->Option<fn()->Result<Block5dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_block_5d_io::text::snapshot::default_block5d_snapshot())
    })}

    /// 👁️ Structurally read-only: the sole `Block5dViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// orbit, "jump to representation") is a pure addition here, never a signature change.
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
            world::BODY_KEY => world::render(doc.snapshot, view_state.locale)?,
            board::BODY_KEY => board::render(doc.snapshot, view_state.locale)?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}")))
                .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "block5d viewer unknown-body label admission failed"))?,
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_block5d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(BLOCK5D_DIALECT)
        .document(["semio", "block", "5d"])
        .icon_id("layers")
        .mode_def(view::definition())
        .default_mode_id(view::BLOCK5D_VIEW_MODE_VIEW)
        .window_kind_def(world::definition())
        .window_kind_def(board::definition())
        .default_layout(view::layout())
        .build_definition()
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

#[cfg(test)]
#[path = "🧪️tests/🚧️declared-action-law/🦀️.rs"]
mod declared_action_law;
