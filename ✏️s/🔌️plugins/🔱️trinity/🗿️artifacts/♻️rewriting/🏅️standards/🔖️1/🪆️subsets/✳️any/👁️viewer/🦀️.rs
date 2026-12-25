//! 👁️ Trinity Rewriting viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `TrinityRewritingViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<TrinityRewritingViewer>`
//! (framework SDK) is the sole runtime adapter, so this file can never structurally emit an artifact
//! or draft mutation. MUST NOT import anything from the sibling editor module
//! (`policyViewerPurityBreaches`).

use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::viewer::rewriting::modes::view;
use crate::viewer::rewriting::modes::view::windows::rule;
use crate::viewer::rewriting::rule_canvas;
use crate::viewer::rewriting::rule_views::RuleSide;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::model::{REWRITE_RULE_SCHEMA, TRINITY_REWRITING_DIALECT};
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::{Label, LocalizedLabel};
use semio_plugin::plugin_app_close_prelude::SurfaceKind as SemanticSurfaceKind;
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
pub enum TrinityRewritingViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for TrinityRewritingViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(TrinityRewritingViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct TrinityRewritingViewer;

impl ArtifactViewer for TrinityRewritingViewer {
    /// 🧩️ The same member roster the editor declares — see `TrinityRewritingPlayApp`'s `Members`.
    type Members = semio_s_artifact_stdio_semio_graph_member::SemioGraphMember;
    type Snapshot = RewritingSnapshot;
    type Mutation = RewriteRuleMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = TrinityRewritingViewCommand;

    const DIALECT: Dialect = TRINITY_REWRITING_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::standards::v1::subsets::any::schema::snapshot::rewriting_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::standards::v1::subsets::any::schema::snapshot::rewriting_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(crate::standards::v1::subsets::any::io::binary::mutations::build_document_store_owners(grant))
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
        crate::standards::v1::subsets::any::content::genesis_working_child_pack(snapshot, slot, child_id)
    }

    fn reference_birth()->Option<fn()->Result<RewritingSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::standards::v1::subsets::any::content::empty_rule_state())
    })}

    /// 👁️ Structurally read-only: the sole `TrinityRewritingViewCommand::Noop` variant never carries a
    /// config change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no
    /// dirty scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action is
    /// a pure addition here, never a signature change.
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
            rule::BODY_KEY => rule::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            rule_canvas::BODY_LEFT => rule_canvas::render(doc.snapshot, RuleSide::Left, view_state.locale).map(semio_plugin::built_to_component_tree),
            rule_canvas::BODY_RIGHT => rule_canvas::render(doc.snapshot, RuleSide::Right, view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_trinity_rewriting_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(TRINITY_REWRITING_DIALECT)
        .document(["semio", "trinity", "rewriting"])
        .icon_id("trinity-rewriting")
        .mode_def(view::definition())
        .default_mode_id(view::TRINITY_REWRITING_VIEW_MODE_VIEW)
        .window_kind(rule_canvas::WINDOW_LEFT, LocalizedLabel::native("Rule left side", "Regel linke Seite"), rule_canvas::BODY_LEFT, SemanticSurfaceKind::NodeGraph, "trinity-lhs")
        .window_kind(rule_canvas::WINDOW_RIGHT, LocalizedLabel::native("Rule right side", "Regel rechte Seite"), rule_canvas::BODY_RIGHT, SemanticSurfaceKind::NodeGraph, "trinity-rhs")
        .window_kind_def(rule::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests

//#endregion 🧪️Tests
