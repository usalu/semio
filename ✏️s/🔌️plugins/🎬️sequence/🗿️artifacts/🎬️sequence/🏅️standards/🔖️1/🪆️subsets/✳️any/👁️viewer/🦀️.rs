//! 👁️ Sequence viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `SequenceViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<SequenceViewer>` (framework
//! SDK) is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

use crate::viewer::sequence::modes::view;
use crate::viewer::sequence::modes::view::windows::main;
use crate::{SequenceSnapshot, SEQUENCE_DIALECT, SEQUENCE_DOCUMENT_SCHEMA};
use semio_plugin::app::InteractionView;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ComponentTree;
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
use semio_plugin::UiAssemblyResult;
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum SequenceViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for SequenceViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(SequenceViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct SequenceViewer;

impl ArtifactViewer for SequenceViewer {
    /// 🧩️ Composes `s.stdio.semio@v1/*` children, so every bundle of this surface opens them through the same roster.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = SequenceSnapshot;
    type Mutation = crate::mutations::SequenceMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = SequenceViewCommand;

    const DIALECT: Dialect = SEQUENCE_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = SEQUENCE_DOCUMENT_SCHEMA;

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("sequence.child.projection"), error.to_string()))
    }

    /// 🌱️ The derivable `content` member — see `crate::genesis_sequence_child_pack`.
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_sequence_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<SequenceSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::snapshot::schema::default_persisted_snapshot())
    })}

    /// 👁️ Structurally read-only: the sole `SequenceViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// pan, "focus step") is a pure addition here, never a signature change.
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

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> UiAssemblyResult<ComponentTree> {
        let child_id = &doc.snapshot.content.child_id;
        let dialect = doc.children.dialect("content", child_id).ok_or_else(|| semio_plugin::PluginAssemblyError::new("sequence.child-content", "published Sequence child dialect is missing"))?;
        if dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "flow" {
            return Err(semio_plugin::PluginAssemblyError::new("sequence.child-content", "published Sequence child dialect is not s.stdio.semio@v1/flow"));
        }
        let content = doc.children.typed_read::<semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot>("content", child_id)
            .map_err(|error| semio_plugin::PluginAssemblyError::new("sequence.child-content", format!("{error:?}")))?;
        let (steps, edges) = crate::working_from_sequence_content_snapshot(&content);
        let scene = neural_engine::ColdOwner::new(crate::SequenceWorkingScene { steps, edges });
        match body_key {
            main::SEQUENCE_VIEW_BODY_MAIN => main::render(&scene, view_state.locale),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "sequence viewer diagnostic admission failed")),
        }
        .map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_sequence_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(SEQUENCE_DIALECT)
        .document(["semio", "sequence"])
        .icon_id("sequence")
        .mode_def(view::definition())
        .default_mode_id(view::SEQUENCE_VIEW_MODE_VIEW)
        .window_kind_def(main::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems2
pub mod artifact_items_2 {
//#region 🔖️Constants
/// 🪪️ The canonical dialect for this artifact's one subset (`✳️any`) — lives at the ARTIFACT level
/// (not under `editor`/`viewer`) specifically so the sibling `viewer` module can read it without ever
/// importing through the `editor` module (contract §1/§7.4). `artifact_kind` matches this schema's own
/// `#[artifact_schema(id = "s.sequence.sequence")]` / `definition()`'s `s.sequence.schema.artifact`
/// capability row; `standard`/`subset` match this file's own `🏅️standards/🔖️1/🪆️subsets/✳️any`
/// location — i.e. the canonical surface id is `s.sequence.sequence@1/*#editor` /
/// `s.sequence.sequence@1/*#viewer`, the contract §1 grammar.
pub const SEQUENCE_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.sequence.sequence", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId::ANY };
//#endregion 🔖️Constants
}
//#endregion 🧩️ArtifactItems2

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::SequenceViewer>>(super::create_sequence_viewer).await;
    }
}
