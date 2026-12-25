//! 👁️ Csv viewer — the read-only counterpart of `✏️editor` for `s.stdio.csv@rfc4180/*` (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `CsvViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<CsvViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact mutation. Must
//! not import anything from the sibling mutation-capable surface (a repo policy forbids it outright).

use crate::viewer::csv::modes::view;
use crate::viewer::csv::modes::view::windows::main;
use crate::{CsvMutation, CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};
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
/// 🪪️ Same coordinate as the sibling editor surface's own `CSV_EDITOR_DIALECT` — duplicated here
/// on purpose (never imported through the editor module) so this file has zero compile-time
/// dependency on it, verified against `CsvAnalyzerAnalysis::DIALECT` (the artifact's own real
/// analysis-capability row).
pub const CSV_VIEWER_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };
//#endregion 🔖️Dialect

//#region 🔖️Command
/// 👁️ The viewer declares no actions, so its typed command channel has exactly one inert variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum CsvViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for CsvViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(CsvViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct CsvViewer;

impl ArtifactViewer for CsvViewer {
    type Snapshot = CsvSnapshot;
    type Mutation = CsvMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = CsvViewCommand;

    const DIALECT: Dialect = CSV_VIEWER_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_CSV_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<CsvSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(CsvSnapshot::default())
    })}

    /// 👁️ Structurally read-only: the sole `Noop` variant never carries a config change.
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
pub fn create_csv_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(CSV_VIEWER_DIALECT).document(["semio", "stdio", "csv"]).icon_id("table-2").mode_def(view::definition()).default_mode_id(view::CSV_VIEW_MODE_ID).window_kind_def(main::definition()).default_layout(view::layout()).build_definition()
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
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::CsvViewer>>(super::create_csv_viewer).await;
    }
}
