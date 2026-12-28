//! 👁️ Xlsx viewer (ecma-376/🔒️strict) — read-only counterpart of the sibling mutation-capable
//! surface for this subset (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2).
//! `XlsxStrictViewer` implements `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` —
//! `ViewerApp<XlsxStrictViewer>` (framework SDK) is the sole runtime adapter, so this file can never
//! structurally emit an artifact mutation. Must not import anything from the sibling mutation-
//! capable surface (viewer-purity policy — this file stays greppable-clean of that surface's own
//! module path).

use crate::viewer::xlsx::standards::v_ecma_376::subsets::strict::modes::view;
use crate::viewer::xlsx::standards::v_ecma_376::subsets::strict::modes::view::windows::main;
use semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::xlsx_viewer_labels;
use semio_s_artifact_stdio_xlsx_base::worksheet_pin::windows as worksheet_windows;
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
/// surface.
pub const XLSX_STRICT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId("strict") };
//#endregion 🔖️Dialect



//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct XlsxStrictViewer;

impl ArtifactViewer for XlsxStrictViewer {
    type Snapshot = XlsxSnapshot;
    type Mutation = XlsxMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::ViewerPinCommand;

    const DIALECT: Dialect = XLSX_STRICT_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_XLSX_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<XlsxSnapshot,semio_plugin::Fault>>{Some(||{
        <crate::standards::v_ecma_376::subsets::strict::io::XlsxStrictBuilderConstruction as semio_plugin::ArtifactBuilder>::build(crate::standards::v_ecma_376::subsets::strict::io::XlsxStrictBuilderConstruction::new(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook::default())).map_err(|error|semio_plugin::reference_birth_fault("valid authored strict XLSX initial owner",format_args!("{error:?}")))
    })}

    semio_s_artifact_stdio_xlsx_base::xlsx_worksheet_pin_viewer! {
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/👁️viewer/🦀️.rs",
        controller: "s.stdio.xlsx@ecma-376/strict#viewer"
    }

    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &semio_framework_2d_compute::EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Err(Fault::from("a worksheet pin requires the addressed window job"))
    }

    fn window_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &semio_plugin::ViewModel) -> std::collections::HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::viewer_measures(doc.snapshot, cfg, view, "s.stdio.xlsx@ecma-376/strict#viewer")
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<semio_s_artifact_stdio_xlsx_base::worksheet_pin::config::WorksheetPinOwner>()
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        let worksheets = semio_s_artifact_stdio_xlsx_base::worksheet_pin::viewer_worksheets(doc.snapshot).map_err(|_| semio_framework_value::ValueError::invariant("xlsx visible worksheet index failed"))?;
        Ok(worksheet_windows::sheet_topology(&worksheets))
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered = match body_key {
            worksheet_windows::NAVIGATOR_BODY_KEY => worksheet_windows::render_viewer_navigator(doc.snapshot, &semio_plugin::TreeWindows::for_body(view_state, worksheet_windows::NAVIGATOR_BODY_KEY), "s.stdio.xlsx@ecma-376/strict#viewer", xlsx_viewer_labels(view_state.locale).sheets.as_str()).map(semio_plugin::built_to_component_tree),
            main::BODY_KEY => (|| { let worksheets = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(doc.snapshot).map_err(|error| semio_plugin::PluginAssemblyError::new("xlsx.projection", error.to_string()))?; let selected = semio_s_artifact_stdio_xlsx_base::worksheet_pin::viewer_displayed_index(doc.snapshot, &worksheets, semio_s_artifact_stdio_xlsx_base::worksheet_pin::config::current(cfg), interaction); semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::modes::view::windows::main::render_indexed_with_origin(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY), &worksheets, selected, main::LinkActionOrigin::from_render("s.stdio.xlsx@ecma-376/strict#viewer", view_state.window_id.as_deref(), doc.committed_render_operation()).as_ref()).map(semio_plugin::built_to_component_tree) })(),
            _ => Self::render(body_key, doc, cfg, view_state),
        };
        rendered.map(Some).map_err(Into::into)
    }


    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            worksheet_windows::NAVIGATOR_BODY_KEY => worksheet_windows::render_viewer_navigator(doc.snapshot, &semio_plugin::TreeWindows::for_body(view_state, worksheet_windows::NAVIGATOR_BODY_KEY), "s.stdio.xlsx@ecma-376/strict#viewer", xlsx_viewer_labels(view_state.locale).sheets.as_str()).map(semio_plugin::built_to_component_tree),
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY)).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::xlsx_viewer_labels(view_state.locale).unknown_body.fill(&[("body", body_key)])),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_xlsx_strict_viewer() -> semio_plugin::AppDefinition {
    let mut definition = Viewer::builder(XLSX_STRICT_DIALECT)
        .document(["stdio", "xlsx", "strict"])
        .icon_id("table")
        .mode_def(view::definition())
        .default_mode_id(view::XLSX_STRICT_VIEW_MODE_ID)
        .window_kind_def(semio_s_artifact_stdio_xlsx_base::worksheet_pin::open_link::definition(semio_s_artifact_stdio_xlsx_base::worksheet_pin::control::definition(main::definition())))
        .window_kind_def(worksheet_windows::navigator_definition())
        .default_layout(worksheet_windows::layout(&[]))
        .build_definition();
    worksheet_windows::install_sheet_interaction(&mut definition, main::WINDOW_KIND_ID, worksheet_windows::NAVIGATOR_KIND_ID);
    definition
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
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::XlsxStrictViewer>>(super::create_xlsx_strict_viewer).await;
    }
}
