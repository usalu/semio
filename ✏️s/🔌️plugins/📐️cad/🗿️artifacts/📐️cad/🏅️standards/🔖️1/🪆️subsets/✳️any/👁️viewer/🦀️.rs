//! 👁️ CAD viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `CadViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<CadViewer>` (framework SDK) is
//! the sole runtime adapter, so this file can never structurally emit an artifact or draft mutation.
//! MUST NOT import anything from the sibling `✏️editor` module (`policyViewerPurityBreaches`).

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

//#region 🧩️Modules
#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod modes {
    #[path = "."]
    pub mod view {
        #[path = "🎭️modes/👁️view/🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "."]
        pub mod windows {
            #[path = "🎭️modes/👁️view/🪟️windows/📐️shape/🦀️.rs"]
            pub mod shape;
        }
    }
}
//#endregion 🧩️Modules

use semio_s_artifact_cad_cad_inferences::forest_play_scene;
use crate::modes::view;
use crate::modes::view::windows::shape;
use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot, snapshot::CAD_DIALECT, snapshot::CAD_DOCUMENT_SCHEMA};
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
// 🚧️ SDK GAP: see the identical note in `✏️editor/🦀️.rs` — `ArtifactViewer`/`Viewer`/
// `ViewEmit`/`Dialect` are only reachable through `app`, not yet in the crate-root re-export list.
use semio_plugin::app::{ArtifactViewer, Dialect, ViewEmit, Viewer};
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum CadViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for CadViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(CadViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct CadViewer;

impl ArtifactViewer for CadViewer {
    type Snapshot = CadSnapshot;
    type Mutation = semio_s_artifact_cad_cad_mutations::CadMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = CadViewCommand;
    /// 🧩️ Same composed `s.stdio.semio` roster as the editor — a viewer opens the same archives.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;

    const DIALECT: Dialect = CAD_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = CAD_DOCUMENT_SCHEMA;

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_s_artifact_cad_cad_model::snapshot::cad_child_restore_projection(snapshot)
    }

    /// 📦️ Prepares local pane Models through the same declared Semio member roster.
    fn local_member_genesis() -> Option<store::os_store::member_open::LocalMemberGenesisLauncher<Self::Snapshot, <Self::Members as store::MemberFactory>::Open>> {
        Some(store::os_store::member_open::LocalMemberGenesisLauncher {
            birth_demands: semio_s_artifact_cad_cad_play::local_model_genesis_birth_demands::<<Self::Members as store::MemberFactory>::Open>(),
            launch: |parent, parent_id, request, cx, output| semio_s_artifact_cad_cad_play::launch_local_model_genesis(
                parent, parent_id, request, cx, output,
                semio_s_artifact_stdio_semio::LOCAL_MODEL_MEMBER_SCHEMA,
                semio_s_artifact_stdio_semio::start_local_model_member,
                semio_s_artifact_stdio_semio::local_model_member_demands,
            ),
        })
    }

    /// 🌱️ See [`crate::cad_genesis_child_pack`].
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        semio_s_artifact_cad_cad_play::cad_genesis_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<CadSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(forest_play_scene())
    })}

    /// 👁️ Structurally read-only: the sole `CadViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// orbit, "jump to pane") is a pure addition here, never a signature change.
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
        match body_key {
            shape::BODY_KEY => shape::render(doc.snapshot, &doc.children, view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_cad_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(CAD_DIALECT).document(["semio", "cad"]).icon_id("box").mode_def(view::definition()).default_mode_id(view::CAD_VIEW_MODE_VIEW).window_kind_def(shape::definition()).default_layout(view::layout()).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
