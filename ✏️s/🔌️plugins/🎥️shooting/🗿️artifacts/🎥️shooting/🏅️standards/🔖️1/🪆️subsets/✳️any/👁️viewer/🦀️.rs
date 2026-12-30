//! 👁️ Shooting viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `ShootingViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<ShootingViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact or draft mutation.
//! MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

use crate::viewer::shooting::modes::view;
use crate::viewer::shooting::modes::view::windows::{drawing, scene};
use crate::{ShootingSnapshot, SHOOTING_DIALECT, SHOOTING_DOCUMENT_SCHEMA};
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
use semio_plugin::{DomainTopology, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, MergeMode, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode};
use std::collections::{BTreeMap, HashMap};
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert, `Default`-derived variant — real per-command payload modules the way
/// `✏️editor/🎮️commands/*` carries them would be pure ceremony for a surface that never dispatches
/// anything through `handle`. `Default` is required by `artifact_app_laws::assert_viewer_never_mutates`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum ShootingViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for ShootingViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(ShootingViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
/// 🪪️ The surface id the shot chooser addresses.
const SHOOTING_VIEW_CONTROLLER_ID: &str = "s.shooting.shooting@1/*#viewer";

/// 🧭️ Both window bodies, drawn for the chosen shots.
fn render_body(body_key: &str, snapshot: &ShootingSnapshot, chosen: &[String], locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    match body_key {
        scene::BODY_KEY => scene::render(snapshot, drawing::chosen_shot(snapshot, chosen), locale),
        drawing::BODY_KEY => drawing::render(snapshot, chosen, locale),
        _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("shooting.viewer.ui.capacity", "viewer label admission failed")),
    }
    .map(semio_plugin::built_to_component_tree)
}

#[derive(Default, Clone, Copy)]
pub struct ShootingViewer;

type ShootingViewerDocumentPreparation = store::ColdMutationApplyFactory<ShootingSnapshot, crate::standards::v1::subsets::any::schema::mutations::ShootingMutation>;

impl ArtifactViewer for ShootingViewer {
    type Snapshot = ShootingSnapshot;
    type Mutation = crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = ShootingViewCommand;

    const DIALECT: Dialect = SHOOTING_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = SHOOTING_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<ShootingSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot())
    })}

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot, Self::Mutation, ShootingViewerDocumentPreparation>(
            semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 },
            0,
        )
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(
            grant,
            semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 },
            0,
            ShootingViewerDocumentPreparation::default,
        ))
    }

    /// 👁️ Structurally read-only: the sole `ShootingViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// orbit, "jump to shot") is a pure addition here, never a signature change.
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

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
        let ordered = doc.snapshot.shots.iter().map(|shot| TopologyNode { id: shot.id.clone(), granularity: drawing::SHOT_GRANULARITY.into(), parent: None }).collect();
        Ok(InteractionTopology { domains: BTreeMap::from([(drawing::SHOT_DOMAIN.to_string(), DomainTopology { ordered })]) })
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(body_key, doc.snapshot, &[], view_state.locale)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        render_body(body_key, doc.snapshot, &interaction.selection(drawing::SHOT_DOMAIN).ids, view_state.locale).map(Some).map_err(Into::into)
    }

    fn window_measures_with_request_context(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel, _transient: &semio_plugin::TransientView<'_, Self::Transient>, interaction: &semio_plugin::app::InteractionView<'_>) -> HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        HashMap::from([(drawing::WINDOW_KIND_ID.to_string(), drawing::window_measures(doc.snapshot, &interaction.selection(drawing::SHOT_DOMAIN).ids, SHOOTING_VIEW_CONTROLLER_ID, view_state.locale))])
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_shooting_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(SHOOTING_DIALECT).document(["semio", "shooting"]).icon_id("camera").mode_def(view::definition()).default_mode_id(view::SHOOTING_VIEW_MODE_VIEW).window_kind_def(scene::definition())
        .window_kind_def(drawing::definition())
        .default_layout(view::layout())
        .interaction(InteractionDefinition {
            id: drawing::SHOT_DOMAIN.into(),
            label: semio_ui_locale::LocalizedLabel::native("Shots", "Aufnahmen"),
            granularities: vec![GranularityDefinition { id: drawing::SHOT_GRANULARITY.into(), label: semio_ui_locale::LocalizedLabel::native("Shot", "Aufnahme"), icon_id: "image".into() }],
            hierarchy: HierarchyProvider::Flat,
            hover: HoverSpec::default(),
            selection: SelectionSpec { modes: vec![SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: false },
        })
        .window_kind_interactions(drawing::WINDOW_KIND_ID, vec![InteractionRef::new(drawing::SHOT_DOMAIN)])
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
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};

/// 🪪️ This artifact's dialect (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1
/// canonical surface id grammar) — lives at the ARTIFACT level (not under `editor`/`viewer`) so a
/// viewer file can read it without ever importing through the sibling editor module.
/// `artifact_kind = "s.shooting.shooting"` matches the descriptor `definition()`'s own
/// `"s.shooting.schema.artifact"` capability row already keys off; `standard`/`subset` match this
/// file's own `🏅️standards/🔖️1/🪆️subsets/✳️any` location — i.e. the canonical surface id is
/// `s.shooting.shooting@1/*#editor` / `s.shooting.shooting@1/*#viewer`.
pub const SHOOTING_DIALECT: Dialect = Dialect { artifact_kind: "s.shooting.shooting", standard: StandardId("1"), subset: SubsetId::ANY };
}
//#endregion 🧩️ArtifactItems2

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::ShootingViewer>>(super::create_shooting_viewer).await;
    }
}
