//! 📷️ 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `Fem2dViewer` implements
//! 👁️ Fem2d viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<Fem2dViewer>` (framework SDK) is
//! the sole runtime adapter, so this file can never structurally emit an artifact or draft mutation.
//! MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

use semio_plugin::Axis;
use crate::viewer::fem2d::modes::view;
use crate::viewer::fem2d::modes::view::windows::model;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_io::standards::v1::subsets::any::io::FEM2D_DIALECT;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FEM_2D_SCHEMA;
use semio_plugin::app::Dialect;
use semio_plugin::app::InteractionView;
use semio_plugin::ArtifactView;
use semio_os_kernel as store;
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
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Fem2dViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for Fem2dViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(Fem2dViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Fem2dViewer;

impl ArtifactViewer for Fem2dViewer {
    type Snapshot = Fem2dSnapshot;
    type Mutation = semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Fem2dViewCommand;

    const DIALECT: Dialect = FEM2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = FEM_2D_SCHEMA;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = store::ArtifactOperationWire::semantic::<Self::Snapshot>().with_batch_digest().with_original_pack_value_receiving().with_original_target(store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }


    /// 🌱️ A real, non-empty default scene: the artifact-side boot document (the bundled `fem2d`
    /// example DSL, falling back to the empty document on a parse error) the sibling editor boots on
    /// too — no editor import, this is `semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema`.
    fn reference_birth()->Option<fn()->Result<Fem2dSnapshot,semio_plugin::Fault>>{Some(||{
        semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().map_err(|error|semio_plugin::reference_birth_fault("fem2d bundled boot document",error))
    })}

    /// 👁️ Structurally read-only: the sole `Fem2dViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// pan, "jump to region") is a pure addition here, never a signature change.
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
            model::BODY_KEY => model::render(doc.snapshot, view_state.locale),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fem2d viewer unknown-body label admission failed")),
        }
        .map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_fem2d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(FEM2D_DIALECT)
        .document(["semio", "fem", "fem2d"])
        .icon_id("fem-app")
        .mode(view::FEM2D_VIEW_MODE_VIEW, semio_ui_locale::LocalizedLabel::native("View", "Ansicht"), "eye")
        .default_mode_id(view::FEM2D_VIEW_MODE_VIEW)
        .window_kind(model::WINDOW_KIND_ID, semio_ui_locale::LocalizedLabel::native("Model", "Modell"), model::BODY_KEY, semio_ui_contract::SurfaceKind::Canvas2d, "fem-model")
        .default_layout(semio_plugin::create_default_layout(&[model::WINDOW_KIND_ID.into()], Axis::Horizontal, None, None))
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
#[path = "🧪️tests/🚧️declared-action-law/🦀️.rs"]
mod declared_action_law;
