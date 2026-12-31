//! 👁️ The read-only viewer of `s.nest.nest3d`: the layout beside its report. It imports nothing of the editor and can emit no mutation.

#![allow(clippy::result_large_err)]

#[path = "🪆️children/🦀️.rs"]
pub mod children;

#[path = "🎭️modes/👁️view/🦀️.rs"]
pub mod view;

pub use crate::scene::NEST_3D_DIALECT;

use crate::{Nest3dMutation, Nest3dSnapshot};
use crate::schema::snapshot::NEST3D_DOCUMENT_SCHEMA;
use semio_plugin::{ArtifactView, ArtifactViewer, ConfigView, Fault, NoConfig, NoConfigMutation, NoPresence, NoPresenceMutation, NoTransient, NoTransientMutation, ViewEmit, Viewer};
use view::windows::{layout, report};

/// 👁️ The viewer declares no actions, so its command channel has exactly one inert variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Nest3dViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for Nest3dViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(Self::Noop)
    }
}

/// 👁️ The viewer.
#[derive(Default, Clone, Copy)]
pub struct Nest3dViewer;

impl ArtifactViewer for Nest3dViewer {
    type Members = semio_s_artifact_stdio_semio_mesh_member::SemioMeshMember;
    type Snapshot = Nest3dSnapshot;
    type Mutation = Nest3dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Nest3dViewCommand;

    const DIALECT: semio_framework_artifact_reference::Dialect = NEST_3D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = NEST3D_DOCUMENT_SCHEMA;

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::from(format!("nest 3d child projection failed: {error}")))
    }

    fn child_restore_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> {
        Some(semio_plugin::child_projection_paid_demand())
    }

    fn child_restore_row_scoped<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::ChildRestoreProjection<'a>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        semio_plugin::child_row_from_snapshot_scoped_paid(snapshot, index, frame, effect, progress)
    }

    fn child_restore_projection_paid<'a>(snapshot: &'a Self::Snapshot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
        semio_plugin::child_projection_from_snapshot_paid(snapshot, effect, progress)
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = store::os_store::original_edit::with_original_edit_message(owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving());
            (owners, progress)
        }))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn reference_birth() -> Option<fn() -> Result<Nest3dSnapshot, Fault>> {
        Some(|| Ok(crate::examples::mixed_carton_pallet::snapshot()))
    }

    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &semio_framework_2d_compute::EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        if body_key == layout::BODY {
            let children = children::capture(doc.snapshot, &doc.children);
            layout::render_with_children(doc.snapshot, view_state.locale, Some(&children)).map(semio_plugin::built_to_component_tree)
        } else if body_key == report::BODY && crate::scene::has_linked_meshes(doc.snapshot) {
            let children = children::capture(doc.snapshot, &doc.children);
            report::render_with_children(doc.snapshot, view_state.locale, Some(&children)).map(semio_plugin::built_to_component_tree)
        } else {
            render_body(body_key, doc.snapshot, view_state.locale)
        }
    }
}

/// 🖼️ Every body of the viewer.
pub fn render_body(body_key: &str, document: &Nest3dSnapshot, locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    match body_key {
        layout::BODY => layout::render(document, locale).map(semio_plugin::built_to_component_tree),
        report::BODY => report::render(document, locale).map(semio_plugin::built_to_component_tree),
        _ => semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(semio_plugin::surface_name(locale, "Unknown view", "Unbekannte Ansicht"))),
    }
}

/// 🚀️ The viewer definition.
pub fn create_nest3d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(NEST_3D_DIALECT)
        .document(["semio", "nest", "3d"])
        .icon_id("box")
        .mode_def(view::definition())
        .default_mode_id(view::NEST_3D_VIEW_MODE_ID)
        .window_kind_def(layout::definition())
        .window_kind_def(report::definition())
        .default_layout(view::layout())
        .build_definition()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
