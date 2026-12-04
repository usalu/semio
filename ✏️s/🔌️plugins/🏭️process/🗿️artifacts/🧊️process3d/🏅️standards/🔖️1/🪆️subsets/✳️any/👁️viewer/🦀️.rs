//! 👁️ Process 3D viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `Process3dViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<Process3dViewer>` (framework
//! SDK) is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling `editor` module (`policyViewerPurityBreaches`).

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

//#region 🧩️Modules
#[path = "🧵️copy-encoding/🦀️.rs"]
mod copy_encoding;
#[path = "🧵️copy-work/🦀️.rs"]
mod copy_work;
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
            #[path = "."]
            pub mod workpiece {
                #[path = "🎭️modes/👁️view/🪟️windows/🪚️workpiece/🦀️.rs"]
                mod component;
                pub use component::*;
            }
        }
    }
}
#[path = "🌱️initialization/🦀️.rs"]
mod initialization;
pub use initialization::{Process3dViewerDeclarations, Process3dViewerNativeRegistration};
//#endregion 🧩️Modules

use crate::modes::view;
use crate::modes::view::windows::workpiece;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::PROCESS3D_DIALECT, snapshot::PROCESS_3D_SCHEMA};
use semio_plugin::app::InteractionView;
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
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Process3dViewCommand {
    Noop,
}

semio_framework_value::artifact_retire_leaf!(Process3dViewCommand);

impl protocol::OpBinary for Process3dViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(Process3dViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Process3dViewer;

impl ArtifactViewer for Process3dViewer {
    /// 📶️ Refresh the viewer workpiece when a retained operation advances or closes.
    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope {
        semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec![workpiece::PROCESS3D_VIEW_BODY_MAIN.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }

    /// 🧩️ The same member roster the editor declares — see `Process3dPlayApp`'s `Members`.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = Process3dSnapshot;
    type Mutation = Process3dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Process3dViewCommand;

    const DIALECT: Dialect = PROCESS3D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = PROCESS_3D_SCHEMA;

    /// 🧊️ The viewer restores history-bearing documents through the same shared cold semantic issuer as the editor, so replay preparation is installed.
    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = store::ArtifactOperationWire::semantic::<Self::Snapshot>().with_batch_digest().with_original_pack_value_receiving().with_original_target(store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(semio_s_artifact_process_process3d_host::process3d_envelope_decode_owner_bundle())
    }

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_s_artifact_process_process3d_model::snapshot::process3d_child_restore_projection(snapshot)
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        semio_s_artifact_process_process3d_model::snapshot::genesis_process3d_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<Process3dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document())
    })}

    fn build_retained_copy_job(
        request: &mut Option<semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::ViewerApp<Self>>>,
        body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>,
        construction: &mut semio_framework_job::OriginalConstructionAdmission,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Option<Result<bool, semio_framework_job::OriginalTurnFailure>> {
        Some(semio_plugin::plugin_app_close_prelude::semio_plugin_decl_app::tool_contract::admit_reserved_work::<semio_plugin::ViewerApp<Self>, copy_work::ProcessCopyWork>(request, body, construction, cx))
    }

    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<[(&str, semio_ui_locale::LocalizedLabel); 1]> = std::sync::LazyLock::new(|| [
            ("clipboard.copy.too-large", semio_ui_locale::LocalizedLabel::native("The process is too large to copy.", "Der Prozess ist zu groß zum Kopieren.")),
        ]);
        &*NOTICES
    }

    /// 📋️ Copies the complete ordered timeline because the viewer has no step selection surface.
    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some(semio_s_artifact_process_process3d_model::clipboard::media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&doc.snapshot.step_payloads)
    }

    /// 👁️ Structurally read-only: the sole `Process3dViewCommand::Noop` variant never carries a
    /// config change, so this always returns the empty `ViewEmit` — no config mutation, no effect,
    /// no dirty scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only
    /// action (camera orbit, "jump to step") is a pure addition here, never a signature change.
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
        match body_key {
            workpiece::PROCESS3D_VIEW_BODY_MAIN => {
                use semio_plugin::{Buildable, HasBase, HasChildren};
                let node = workpiece::render(doc.snapshot, view_state.locale)?;
                let node = if doc.operations().is_empty() { node } else {
                    let controller = semio_plugin::surface_app_id(&PROCESS3D_DIALECT.into(), semio_plugin::AppRole::Viewer);
                    let progress = semio_plugin::app::operation_progress::operation_progress_controls(doc.operations(), &controller, view_state.locale)?;
                    semio_plugin::plugin_app_close_prelude::column().try_id(format!("{body_key}.with-progress"))
                        .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "process viewer progress container"))?
                        .try_children([progress, node]).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "process viewer progress children"))?
                        .try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "process viewer progress build"))?
                };
                Ok(semio_plugin::built_to_component_tree(node))
            },
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_process3d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(PROCESS3D_DIALECT)
        .document(["semio", "process", "3d"])
        .icon_id("hammer")
        .mode_def(view::definition())
        .default_mode_id(view::PROCESS3D_VIEW_MODE_VIEW)
        .window_kind_def(workpiece::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
