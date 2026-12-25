//! 🎯️ Remodeling play app panel — the Calibration tab: per-camera intrinsics, the lenses the reconstruction measured
//! with their uncertainty, rig extrinsics and ground control points.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::lens_estimates::{lens_estimates, StreamLensEstimate};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::tree_item;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;

//#region 🔖️Constants
pub const REMODELING_PANEL_CALIBRATION_ID: &str = "remodeling.calibration";
pub const REMODELING_PLAY_BODY_CALIBRATION: &str = "remodeling.play.calibration";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(REMODELING_PANEL_CALIBRATION_ID.into()),
        label: LocalizedLabel::native("Calibration", "Kalibrierung"),
        group: PanelGroup::Details,
        body_key: Some(REMODELING_PLAY_BODY_CALIBRATION.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 📏️ One measured lens with the one-sigma uncertainty of each value, on the raster of its stream's frames.
fn lens_line(scene: &RemodelingSnapshot, lens: &StreamLensEstimate) -> String {
    let name = scene.streams.iter().find(|stream| stream.id == lens.stream_id).map_or(lens.stream_id.as_str(), |stream| stream.name.as_str());
    let radial = lens.radial.map(|radial| format!(" · k1 {:.3} ± {:.3} · k2 {:.3} ± {:.3}", radial.coefficients[0], radial.sigma[0], radial.coefficients[1], radial.sigma[1])).unwrap_or_default();
    format!("{name}: fx {:.1} ± {:.1} px{radial} · RMS {:.2} px", lens.focal[0], lens.focal_sigma, lens.rms_px)
}

/// 🪟️ A real photogrammetry rig carries dozens of cameras and ground control points, so both lists
/// are windowed sections; the two count lines stay in their own small fixed summary section so panel
/// chrome never competes with content for one node's slots.
pub fn render(scene: &RemodelingSnapshot, labels: &RemodelingLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let summary = semio_plugin::ui_node_list([
        tree_item("remodeling-calibration.summary", format!("{}: {} - {}: {}", labels.cameras_calibrated.as_str(), scene.calibration.cameras.len(), labels.rig_extrinsics.as_str(), scene.calibration.rig.len())),
        tree_item("remodeling-calibration.gcp-count", format!("{}: {}", labels.gcps.as_str(), scene.gcps.len())),
    ])?;
    PanelTreeBuilder::new("remodeling-calibration")?
        .section("remodeling-calibration.summary", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.panel_calibration.as_str())?), true, summary)?
        .window_section(windows, "remodeling-calibration.cameras", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.cameras_calibrated.as_str())?), true, &scene.calibration.cameras, |camera| {
            tree_item(format!("remodeling-calibration.camera.{}", camera.id), format!("{} ({}): fx {:.1} fy {:.1}", camera.label, camera.model, camera.fx, camera.fy))
        })?
        .window_section(windows, "remodeling-calibration.captures", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.capture_data.as_str())?), true, &scene.streams, |stream| {
            tree_item(format!("remodeling-calibration.capture.{}", stream.id), format!("{}: {}", stream.name, super::media::capture_line(scene, stream, labels).unwrap_or_else(|| "–".to_string())))
        })?
        .window_section(windows, "remodeling-calibration.lenses", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.measured_lenses.as_str())?), true, &lens_estimates(scene), |lens| {
            tree_item(format!("remodeling-calibration.lens.{}", lens.stream_id), lens_line(scene, lens))
        })?
        .window_section(windows, "remodeling-calibration.gcps", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.gcps.as_str())?), true, &scene.gcps, |gcp| {
            tree_item(format!("remodeling-calibration.gcp.{}", gcp.id), format!("{} [{:.2}, {:.2}, {:.2}] ({} obs)", gcp.name, gcp.world_position[0], gcp.world_position[1], gcp.world_position[2], gcp.observations.len()))
        })?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
