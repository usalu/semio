//! 👁️ Sourcing viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `SourcingViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<SourcingViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

use crate::{CurationSnapshot, SOURCING_CURATION_SCHEMA, SOURCING_DIALECT};
use crate::viewer::sourcing::modes::view;
use crate::viewer::sourcing::modes::view::windows::pool;
use {semio_plugin::ArtifactView,semio_plugin::ArtifactViewer,semio_plugin::ConfigView,semio_framework_artifact_reference::Dialect,semio_plugin::Fault,semio_plugin::NoConfig,semio_plugin::NoConfigMutation,semio_plugin::NoPresence,semio_plugin::NoPresenceMutation,semio_plugin::NoTransient,semio_plugin::NoTransientMutation,semio_plugin::ViewEmit,semio_plugin::Viewer};
// 🚧️ SDK GAP: same note as the editor's own import block — `InteractionView` is only reachable
// through `app`, not yet in the crate-root re-export list (w0-f Gap 1 only closed the surface
// traits/builders/adapters, not this pre-existing type).
use semio_plugin::app::InteractionView;
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::{GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, MergeMode, SelectionMethod, SelectionMode, SelectionSpec};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_sourcing_curation_domain::standards::v1::subsets::any::schema::domain::{self, SOURCING_OBJECT_GRANULARITY, SOURCING_ROWS_DOMAIN};

/// 🆔️ The `source_app` a viewer copy stamps on its clipboard fragment.
pub const SOURCING_VIEWER_CONTROLLER_ID: &str = "sourcing-curation-viewer";

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
/// `Default` is required by `artifact_app_laws::assert_viewer_never_mutates::<V>()` (contract §2.5) to
/// synthesize a representative command with zero caller-supplied arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, semio_framework_value::RetireOwned)]
pub enum SourcingViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for SourcingViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(SourcingViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct SourcingViewer;

impl ArtifactViewer for SourcingViewer {
    /// 🧩️ Composes `s.stdio.semio@v1/*` children, so every bundle of this surface opens them through the same roster.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    /// 📜️ Snapshot/decode-only Mutation are the SAME artifact-level types the sibling editor uses
    /// (contract §2.2) — they already live outside both surfaces, under `crate`.
    type Snapshot = CurationSnapshot;
    type Mutation = crate::SourcingMutation;
    /// 👁️ A viewer needs no persisted per-session state to render a read-only catalogue table —
    /// framework `NoConfig`/`NoPresence`/`NoTransient` throughout, an intentional simplification, not
    /// a bug (mirrors the cad pilot's viewer, contract §2.2/§8).
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = SourcingViewCommand;

    const DIALECT: Dialect = SOURCING_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = SOURCING_CURATION_SCHEMA;

    fn reference_birth()->Option<fn()->Result<CurationSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::standards::v1::subsets::any::io::text::snapshot::default_document())
    })}

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::curation_child_restore_projection(snapshot)
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_catalog_pack(snapshot, slot, child_id)
    
})())
}

    /// 🧊️ Quotes the cold-replay owner catalog the viewer admits, so a document that carries curation history initializes through the framework replay instead of refusing for want of a native semantic producer.
    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    /// 🗃️ Admits the cold-replay owner catalog with the same ordinal binary receiving and whole-document conflict target the editor declares, because a viewer owns exactly the same document.
    fn build_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_ordinal_binary_receiving().with_original_target(store::os_store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }

    /// 👁️ Structurally read-only: the sole `SourcingViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (e.g. a
    /// local sort/search toggle) is a pure addition here, never a signature change.
    fn handle(_command: &Self::Command, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>, _view_state: Option<&semio_plugin::ViewModel>, _engines: &EngineHandles) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
    ) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            pool::BODY_KEY => pool::render(doc.snapshot, &[], view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(format!("Unknown body: {body_key}"))),
        }
    }

    /// 🕹️ Paints the framework interaction selection of the `rows` domain, so a picked pool row reads selected in the viewer exactly as in the editor.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        match body_key {
            pool::BODY_KEY => pool::render(doc.snapshot, &interaction.selection(SOURCING_ROWS_DOMAIN).ids, view_state.locale).map(semio_plugin::built_to_component_tree).map(Some).map_err(Into::into),
            _ => semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(format!("Unknown body: {body_key}"))).map(Some).map_err(Into::into),
        }
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_framework::InteractionTopology, semio_framework_value::ValueError> {
        Ok(domain::selection::rows_topology(doc.snapshot))
    }

    /// 📋️ The viewer copies the same `(objectId, count)` packet the editor pastes.
    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some(domain::clipboard::media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        domain::clipboard::copy_fragment(doc.snapshot, &interaction.selection(SOURCING_ROWS_DOMAIN).ids, SOURCING_VIEWER_CONTROLLER_ID)
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_sourcing_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(SOURCING_DIALECT)
        .document(["semio", "sourcing", "curation"])
        .icon_id("library")
        .mode_def(view::definition())
        .default_mode_id(view::SOURCING_VIEW_MODE_VIEW)
        .window_kind_def(pool::definition())
        .interaction(InteractionDefinition {
            id: SOURCING_ROWS_DOMAIN.into(),
            label: LocalizedLabel::native("Rows", "Zeilen"),
            granularities: vec![GranularityDefinition { id: SOURCING_OBJECT_GRANULARITY.into(), label: LocalizedLabel::native("Object", "Objekt"), icon_id: "box".into() }],
            hierarchy: HierarchyProvider::Topology,
            hover: HoverSpec::default(),
            selection: SelectionSpec { modes: vec![SelectionMode::Single, SelectionMode::Multiple], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive, MergeMode::Range], transitive: false, broadcast: true },
        })
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🧩️ArtifactItems2
pub mod artifact_items_2 {
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};

/// 🪪️ This artifact's canonical `Dialect` (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET,
/// contract §1/§7.4) — lives at the ARTIFACT level (not under `editor`/`viewer`) specifically so a
/// viewer file can read it without ever importing through the sibling `editor` module. `artifact_kind
/// = "s.sourcing.curation"` matches the id `definition()`'s own `"s.curation.schema.artifact"` capability
/// row descriptor below; `standard`/`subset` match this file's own
/// `🏅️standards/🔖️1/🪆️subsets/✳️any` location — the canonical surface id is
/// `s.sourcing.curation@1/*#editor` / `s.sourcing.curation@1/*#viewer`, exactly the contract §1 grammar.
pub const SOURCING_DIALECT: Dialect = Dialect { artifact_kind: "s.sourcing.curation", standard: StandardId("1"), subset: SubsetId::ANY };
}
//#endregion 🧩️ArtifactItems2

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::SourcingViewer>>(super::create_sourcing_viewer).await;
    }
}
