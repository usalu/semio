//! 👁️ Xlsx viewer (ecma-376/🧱️base) — read-only counterpart of the sibling mutation-capable surface
//! for this subset (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2).
//! `XlsxViewer` implements `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp
//! <XlsxViewer>` (framework SDK) is the sole runtime adapter, so this file can never structurally
//! emit an artifact mutation. Must not import anything from the sibling mutation-capable surface
//! (viewer-purity policy — this file stays greppable-clean of that surface's own module path).

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use crate::viewer::xlsx::standards::v_ecma_376::subsets::base::modes::view;
use crate::viewer::xlsx::standards::v_ecma_376::subsets::base::modes::view::windows::main;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::STDIO_XLSX_DOCUMENT_SCHEMA;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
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
/// 🪪️ Duplicated from the sibling mutation-capable surface's own coordinate — see that file's doc
/// comment for why this is restated rather than shared: viewer purity forbids importing from that
/// surface, and `🧱️base`'s own schema module (a different, live peer ticket) exposes no standalone
/// `pub const DIALECT` to reach for instead.
pub const XLSX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId("*") };
//#endregion 🔖️Dialect

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete multilingual label set of the XLSX viewer surface; the grid axis names and the unknown-body fallback resolve here instead of being picked by locale match.
    pub struct XlsxViewerLabels {
        row: native_en "Row", native_de "Zeile", reuse_en "Row", reuse_de "Zeile";
        column: native_en "Column", native_de "Spalte", reuse_en "Column", reuse_de "Spalte";
        sheets: native_en "Sheets", native_de "Tabellenblätter", reuse_en "Sheets", reuse_de "Tabellenblätter";
        unknown_body: native_en "Unknown body: {body}", native_de "Unbekannter Bereich: {body}", reuse_en "Unknown body: {body}", reuse_de "Unbekannter Bereich: {body}";
    }
}

/// 🗣️ Resolves the viewer label set for the session locale in the native terminology.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xlsx_viewer_labels(locale: semio_ui_locale::Locale) -> &'static XlsxViewerLabels {
    <XlsxViewerLabels as semio_ui_locale::AppLabels>::labels(locale, semio_ui_locale::Terminology::Native)
}
//#endregion 🔖️Labels

//#region 🔖️TableProjection
/// 🔢️ Read-only twin of the editor's number display: the locale's decimal separator, canonical value untouched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn format_xlsx_number(number: f64, locale: semio_ui_locale::Locale) -> String {
    let text = format!("{number}");
    match locale {
        semio_ui_locale::Locale::De => text.replace('.', ","),
        semio_ui_locale::Locale::En => text,
    }
}

/// 🔎 Read-only twin of the sibling mutation-capable surface's own cell-value renderer.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn render_xlsx_cell_value(value: &XlsxCellValue, shared_strings: &[String], locale: semio_ui_locale::Locale) -> String {
    match value {
        XlsxCellValue::Number(n) => format_xlsx_number(*n, locale),
        XlsxCellValue::SharedString(index) => shared_strings.get(*index).cloned().unwrap_or_else(|| format!("#{index}")),
        XlsxCellValue::InlineString(text) => text.clone(),
        XlsxCellValue::Boolean(flag) => flag.to_string(),
        XlsxCellValue::Error(error) => error.clone(),
        XlsxCellValue::Formula { expr, cached } => match cached {
            Some(cached) => format!("={expr} ({})", render_xlsx_cell_value(cached, shared_strings, locale)),
            None => format!("={expr}"),
        },
        XlsxCellValue::Empty => String::new(),
    }
}
//#endregion 🔖️TableProjection

//#region 🔖️Command
/// 👁️ The viewer declares no actions, so its typed command channel has exactly one inert variant —
/// mirrors `🔋️energy`'s own `EnergyModelViewCommand::Noop`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum XlsxViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for XlsxViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(XlsxViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct XlsxViewer;

impl ArtifactViewer for XlsxViewer {
    type Snapshot = XlsxSnapshot;
    type Mutation = XlsxMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = XlsxViewCommand;

    const DIALECT: Dialect = XLSX_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_XLSX_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<XlsxSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(XlsxSnapshot::default())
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
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY)).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(xlsx_viewer_labels(view_state.locale).unknown_body.fill(&[("body", body_key)])),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_xlsx_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(XLSX_DIALECT).document(["stdio", "xlsx"]).icon_id("table").mode_def(view::definition()).default_mode_id(view::XLSX_VIEW_MODE_ID).window_kind_def(main::definition()).default_layout(view::layout()).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
