//! 📊️ Remodeling play app — the Report window: a Table surface over whichever reconstruction dataset the
//! config's `report_table` selects.

use crate::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfig;
use crate::editor::remodeling::transient::RemodelingTransient;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::is_metric;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{QcReportSnapshot, RemodelingSnapshot, TrackClass};
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::TableScene;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowEngagementSlot;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::{MeasureSelectItem, WindowMeasure};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::{kit::remodeling_window_action, terminology::RemodelingLabels};
// 🧬️ Two `SurfaceKind` enums coexist: `WindowKindDefinition` carries the retained `ui_wgpu` one
// (re-exported by the SDK root), while `scene_surface` takes the semantic contract's — same spelling,
// different types, so both are imported explicitly.
use semio_framework_pack_json::Value;
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;

//#region 🔖️Constants
pub const REMODELING_PLAY_WINDOW_REPORT: &str = "remodeling-report";
pub const REMODELING_PLAY_BODY_REPORT: &str = "remodeling.play.report";
const REMODELING_PLAY_SURFACE_REPORT: &str = "remodeling.play.report";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: REMODELING_PLAY_WINDOW_REPORT.into(),
        label: LocalizedLabel::native("Report", "Bericht"),
        body_key: REMODELING_PLAY_BODY_REPORT.into(),
        surface_kind: SurfaceKind::Table,
        icon_id: "document-report".into(),
        options: WindowOptions { measures: Vec::new(), engagement: WindowEngagementSlot::None },
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

/** 🎚️ Publishes the report dataset for the addressed window's current config. */
pub fn window_measures(config: &RemodelingReportWindowConfig, labels: &RemodelingLabels) -> Vec<WindowMeasure> {
    let items = [("frames", labels.report_frames), ("cameras", labels.report_cameras), ("tracks", labels.report_tracks), ("gcps", labels.report_gcps), ("qcStages", labels.report_quality)];
    vec![WindowMeasure::Select { id: "remodeling-measure-report-table".into(), label: Some(labels.report_table.into()), value: config.report_table.clone(), items: items.into_iter().map(|(value, label)| MeasureSelectItem { id: format!("remodeling-measure-report-table-{value}"), value: value.into(), label: label.into() }).collect(), on_change: remodeling_window_action("setReportTable", None) }]
}

//#region 🔖️Scene
/// 🏷️ One table column. `sortable` is always emitted: `TableHost` (`🧰️framework/…/📊️Table/🟦️.tsx`)
/// reads `column.sortable` off the record and leaves the header inert when it is absent, so a column
/// set without the flag has a dead sort interaction. Every remodeling column carries scalar cells, so
/// every one of them sorts.
fn column(id: &str, label: &str) -> Value {
    semio_framework_pack_json::object([("id".to_string(), Value::from(id)), ("label".to_string(), Value::from(label)), ("sortable".to_string(), Value::from(true))])
}

/// 🧱️ One table row from its `(column id, cell)` pairs.
fn row(cells: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    semio_framework_pack_json::object(cells.into_iter().map(|(id, cell)| (id.to_string(), cell)))
}

/// 🔢️ An optional float cell — `null` where the document carries no measurement.
fn optional_number(value: Option<f32>) -> Value {
    value.map_or(Value::Null, |number| Value::from(f64::from(number)))
}

/// 🧮️ `value` rounded to `digits` decimals with the language's decimal mark.
fn rounded(value: f64, digits: usize, labels: &RemodelingLabels) -> String {
    format!("{value:.digits$}").replace('.', labels.decimal_mark.as_str())
}

/// ✅️ The quality rows, each a plain name and a rounded value with its unit; without a report, what will appear and how
/// to get it.
fn quality_rows(qc: Option<&QcReportSnapshot>, labels: &RemodelingLabels) -> Vec<(String, String)> {
    let named = |name: &str, value: String| (name.to_string(), value);
    let Some(qc) = qc else { return vec![named(labels.qc_none.as_str(), labels.report_quality_empty.as_str().to_string())] };
    let mut rows = vec![
        named(labels.report_reprojection.as_str(), format!("{} px", rounded(f64::from(qc.reprojection_rms_px), 2, labels))),
        named(labels.report_placed.as_str(), format!("{} %", rounded(f64::from(qc.registered_frame_ratio) * 100.0, 0, labels))),
        named(labels.report_track_length.as_str(), rounded(f64::from(qc.mean_track_length), 1, labels)),
    ];
    rows.extend(qc.gcp_checkpoint_rmse.map(|rmse| named(labels.report_gcp_error.as_str(), format!("{} m", rounded(f64::from(rmse), 3, labels)))));
    if let Some(watertight) = &qc.watertight {
        rows.push(named(labels.qc_watertight.as_str(), labels.qc_truth(watertight.is_watertight).to_string()));
        rows.extend(watertight.filled_area_share.map(|share| named(labels.qc_filled_area.as_str(), format!("{} %", (share * 100.0).floor()))));
    }
    rows.extend(qc.warnings.iter().filter_map(|code| labels.qc_warning(code)).map(|warning| named(labels.report_warning.as_str(), warning.to_string())));
    rows
}

/// 📊️ The `(columns_json, rows_json)` pair for one dataset name; any unknown name falls back to the
/// frame list, which marks the frame the time cursor is on. Speeds are metres per second only for a metric
/// reconstruction.
fn report_table_json(scene: &RemodelingSnapshot, table: &str, cursor: &RemodelingTransient, labels: &RemodelingLabels) -> (String, String) {
    let (columns, rows): (Vec<Value>, Vec<Value>) = match table {
        "cameras" => (
            vec![column("id", "Id"), column("model", labels.model.as_str()), column("fx", "fx"), column("fy", "fy"), column("rms", "RMS (px)")],
            scene
                .calibration
                .cameras
                .iter()
                .map(|camera| {
                    row([("id", Value::from(camera.id.as_str())), ("model", Value::from(camera.model.as_str())), ("fx", Value::from(camera.fx)), ("fy", Value::from(camera.fy)), ("rms", optional_number(camera.rms_reprojection_px))])
                })
                .collect(),
        ),
        "tracks" => (
            vec![column("id", "Id"), column("length", labels.column_length.as_str()), column("class", labels.column_class.as_str()), column("speed", &format!("{} ({})", labels.mean_speed.as_str(), if is_metric(scene) { labels.speed_metres } else { labels.speed_units }.as_str()))],
            scene
                .results
                .tracks
                .iter()
                .map(|track| {
                    row([("id", Value::from(track.id.as_str())), ("length", Value::from(u64::from(track.length))), ("class", Value::from(match track.class { TrackClass::Moving => labels.track_moving.as_str(), TrackClass::Static => labels.track_static.as_str() })), ("speed", Value::from(f64::from(track.mean_speed)))])
                })
                .collect(),
        ),
        "gcps" => (
            vec![column("id", "Id"), column("name", "Name"), column("x", "X"), column("y", "Y"), column("z", "Z"), column("observations", labels.column_observations.as_str())],
            scene
                .gcps
                .iter()
                .map(|gcp| {
                    row([
                        ("id", Value::from(gcp.id.as_str())),
                        ("name", Value::from(gcp.name.as_str())),
                        ("x", Value::from(gcp.world_position[0])),
                        ("y", Value::from(gcp.world_position[1])),
                        ("z", Value::from(gcp.world_position[2])),
                        ("observations", Value::from(gcp.observations.len() as u64)),
                    ])
                })
                .collect(),
        ),
        "qcStages" => (
            vec![column("check", labels.report_check.as_str()), column("value", labels.report_value.as_str())],
            quality_rows(scene.results.qc.as_ref(), labels).into_iter().map(|(check, value)| row([("check", Value::from(check)), ("value", Value::from(value))])).collect(),
        ),
        _ => (
            vec![column("streamId", labels.frame_stream.as_str()), column("index", labels.column_index.as_str()), column("timestampMs", labels.column_timestamp.as_str()), column("assetId", labels.column_asset.as_str()), column("current", labels.current_frame.as_str())],
            scene
                .streams
                .iter()
                .flat_map(|stream| {
                    stream.frames.iter().map(move |frame| {
                        let current = cursor.stream_id.as_deref() == Some(stream.id.as_str()) && cursor.frame_index == frame.index;
                        row([("streamId", Value::from(stream.id.as_str())), ("index", Value::from(u64::from(frame.index))), ("timestampMs", Value::from(frame.timestamp_ms)), ("assetId", Value::from(frame.asset_id.as_str())), ("current", Value::from(if current { "●" } else { "" }))])
                    })
                })
                .collect(),
        ),
    };
    (semio_framework_pack_json::to_string(&semio_framework_pack_json::array(columns)), semio_framework_pack_json::to_string(&semio_framework_pack_json::array(rows)))
}

pub fn render(scene: &RemodelingSnapshot, config: &RemodelingReportWindowConfig, cursor: &RemodelingTransient, labels: &RemodelingLabels, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let (columns_json, rows_json) = report_table_json(scene, &config.report_table, cursor, labels);
    semio_plugin::scene_surface(REMODELING_PLAY_SURFACE_REPORT, ContractSurfaceKind::Table, &TableScene::base(columns_json, rows_json), semio_plugin::surface_name(locale, "Report", "Bericht"), None)
}
//#endregion 🔖️Scene

//#region 🧪️Tests
//#endregion 🧪️Tests
