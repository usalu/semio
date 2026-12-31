//! ✅️ Remodeling play app panel — the Quality tab: the whole-run QC report, including the watertight
//! sub-report.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::guidance::{advise, facts_of};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::REMODELING_PLAY_APP_ID;
use semio_ui_locale::{Locale, Terminology};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::tree_item;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;

//#region 🔖️Constants
pub const REMODELING_PANEL_QC_ID: &str = "remodeling.qc";
pub const REMODELING_PLAY_BODY_QC: &str = "remodeling.play.qc";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(REMODELING_PANEL_QC_ID.into()), label: LocalizedLabel::native("Quality", "Qualität"), group: PanelGroup::Settings, body_key: Some(REMODELING_PLAY_BODY_QC.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 📤️ The row that exports the report; without a report it is disabled and says why.
fn export_row(has_report: bool, labels: &RemodelingLabels) -> UiAssemblyResult<BuiltNode> {
    let admission = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "quality export row admission failed");
    let mut export = semio_plugin::row_action("download", labels.qc_export.as_str(), "exportQcReport", semio_plugin::RowActionPlacement::Row)?;
    if !has_report {
        export = export.disabled_because(labels.qc_report_missing.as_str().try_into().map_err(|_| admission())?);
    }
    let row = semio_ui_contract::tree_item(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.qc_export.as_str())?)
        .try_id("remodeling-qc.export")
        .map_err(|_| admission())?
        .target(semio_plugin::row_target(REMODELING_PLAY_APP_ID, None, has_report.then_some("exportQcReport"))?)
        .try_row_action(export)
        .map_err(|(_, _)| admission())?;
    row.try_build().map_err(|_| admission())
}

/// ⚠️ Filled share of the surface from which the report warns.
const FILLED_AREA_WARNING: f32 = 0.1;

/// 🩹️ The report row for the filled share of a surface, and its warning once the share is large.
pub fn filled_area(share: f32, labels: &RemodelingLabels) -> (String, Option<&str>) {
    (format!("{}: {} %", labels.qc_filled_area.as_str(), (share * 100.0).floor()), (share >= FILLED_AREA_WARNING).then(|| labels.qc_filled_area_warning.as_str()))
}

/// 🪟️ The metric rows are a closed set and the warning list is not, so they live in two windowed
/// sections: a long warning list can never squeeze the metrics out of the report.
pub fn render(scene: &RemodelingSnapshot, labels: &RemodelingLabels, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let localized = |en: &str, de: &str| LocalizedLabel::native(en, de).resolve(Terminology::Native, locale).to_string();
    let advice: Vec<(&str, String)> = advise(&facts_of(scene)).into_iter().map(|advice| (advice.code, localized(&advice.en, &advice.de))).collect();
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut warnings: Vec<&str> = Vec::new();
    match &scene.results.qc {
        None => rows.push(("remodeling-qc.none".to_string(), labels.qc_none.as_str().to_string())),
        Some(qc) => {
            rows.push(("remodeling-qc.reprojection".to_string(), format!("{}: {:.2}px", labels.qc_reprojection.as_str(), qc.reprojection_rms_px)));
            rows.push(("remodeling-qc.track-length".to_string(), format!("{}: {:.1}", labels.qc_track_length.as_str(), qc.mean_track_length)));
            rows.push(("remodeling-qc.registered".to_string(), format!("{}: {:.0}%", labels.qc_registered_ratio.as_str(), qc.registered_frame_ratio * 100.0)));
            rows.push(("remodeling-qc.dense-coverage".to_string(), format!("{}: {:.0}%", labels.qc_dense_coverage.as_str(), qc.dense_coverage_ratio * 100.0)));
            if let Some(rmse) = qc.gcp_checkpoint_rmse {
                rows.push(("remodeling-qc.gcp-rmse".to_string(), format!("{}: {:.3}m", labels.qc_gcp_rmse.as_str(), rmse)));
            }
            if let Some(watertight) = &qc.watertight {
                rows.push(("remodeling-qc.watertight".to_string(), format!("{}: {}", labels.qc_watertight.as_str(), labels.qc_truth(watertight.is_watertight))));
                rows.push(("remodeling-qc.boundary-edges".to_string(), format!("{}: {}", labels.qc_boundary_edges.as_str(), watertight.boundary_edge_count)));
                rows.push(("remodeling-qc.components".to_string(), format!("{}: {}", labels.qc_components.as_str(), watertight.connected_components)));
                rows.push(("remodeling-qc.euler".to_string(), format!("{}: {}", labels.qc_euler.as_str(), watertight.euler_characteristic)));
                if let Some(genus) = watertight.genus {
                    rows.push(("remodeling-qc.genus".to_string(), format!("{}: {}", labels.qc_genus.as_str(), genus)));
                }
                rows.push(("remodeling-qc.closed-fallback".to_string(), format!("{}: {}", labels.qc_closed_fallback.as_str(), labels.qc_truth(watertight.closed_fallback_used))));
                if let Some(share) = watertight.filled_area_share {
                    let (row, warning) = filled_area(share, labels);
                    rows.push(("remodeling-qc.filled-area".to_string(), row));
                    warnings.extend(warning);
                }
            }
            warnings.extend(qc.warnings.iter().filter_map(|code| labels.qc_warning(code)));
        }
    }
    let indexed: Vec<_> = warnings.iter().enumerate().collect();
    PanelTreeBuilder::new("remodeling-qc")?
        .section("remodeling-qc.actions", None, true, semio_plugin::ui_node_list([export_row(scene.results.qc.is_some(), labels)])?)?
        .window_section(windows, "remodeling-qc.next", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(&localized("What to do next", "Nächste Schritte"))?), true, &advice, |(code, text)| tree_item(format!("remodeling-qc.next.{code}"), semio_plugin::UiText::clipped(text).as_str()))?
        .window_section(windows, "remodeling-qc.report", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.panel_qc.as_str())?), true, &rows, |(id, text)| tree_item(id.as_str(), text.as_str()))?
        .window_section(windows, "remodeling-qc.warnings", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.panel_qc.as_str())?), true, &indexed, |(index, warning)| {
            tree_item(format!("remodeling-qc.warning.{index}"), format!("⚠️ {warning}"))
        })?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
