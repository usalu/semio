//! 👁️ Pptx transitional viewer — the read-only counterpart of the mutation-capable surface for
//! this subset (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2).
//! `PptxTransitionalViewer` implements `ArtifactViewer`, never `ArtifactApp` — `ViewerApp<
//! PptxTransitionalViewer>` (framework SDK) is the sole runtime adapter, so this file can never
//! structurally emit an artifact mutation. Must not import anything from the sibling
//! mutation-capable surface.

use crate::viewer::pptx::standards::v_ecma_376::subsets::transitional::modes::view;
use crate::viewer::pptx::standards::v_ecma_376::subsets::transitional::modes::view::windows::main;
use semio_s_artifact_stdio_pptx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::PptxMutation;
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::PptxSnapshot;
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::STDIO_PPTX_DOCUMENT_SCHEMA;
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
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;

//#region 🔖️Dialect
/// 🪪️ Artifact coordinate — `s.stdio.pptx@ecma-376/transitional`. Duplicated (not imported) from
/// the sibling mutation-capable surface — never shared through that module.
pub const PPTX_TRANSITIONAL_VIEWER_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pptx", standard: StandardId("ecma-376"), subset: SubsetId("transitional") };
//#endregion 🔖️Dialect

//#region 🔖️Command
/// 👁️ The viewer declares no actions, so its typed command channel has exactly one inert variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum PptxTransitionalViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for PptxTransitionalViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(PptxTransitionalViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct PptxTransitionalViewer;

impl ArtifactViewer for PptxTransitionalViewer {
    type Snapshot = PptxSnapshot;
    type Mutation = PptxMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = PptxTransitionalViewCommand;

    const DIALECT: Dialect = PPTX_TRANSITIONAL_VIEWER_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_PPTX_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<PptxSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::blank_pptx_snapshot())
    })}

    /// 👁️ Structurally read-only: the sole `PptxTransitionalViewCommand::Noop` variant never
    /// carries a config change, so this always returns the empty `ViewEmit`.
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
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_pptx_transitional_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(PPTX_TRANSITIONAL_VIEWER_DIALECT)
        .document(["semio", "stdio", "pptx"])
        .icon_id("presentation")
        .mode_def(view::definition())
        .default_mode_id(view::PPTX_TRANSITIONAL_VIEW_MODE_ID)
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

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::PptxTransitionalViewer>>(super::create_pptx_transitional_viewer).await;
    }
}
