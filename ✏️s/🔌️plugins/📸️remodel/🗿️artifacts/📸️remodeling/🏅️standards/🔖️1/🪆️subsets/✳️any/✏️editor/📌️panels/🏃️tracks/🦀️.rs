//! 🏃️ Remodeling play app panel — the Tracks tab: the motion tracks a reconstruction run with motion tracking
//! enabled committed, each static or moving.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::{motion_paths::is_metric, terminology::RemodelingLabels};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingSnapshot, TrackClass};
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
pub const REMODELING_PANEL_TRACKS_ID: &str = "remodeling.tracks";
pub const REMODELING_PLAY_BODY_TRACKS: &str = "remodeling.play.tracks";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(REMODELING_PANEL_TRACKS_ID.into()), label: LocalizedLabel::native("Tracks", "Spuren"), group: PanelGroup::Details, body_key: Some(REMODELING_PLAY_BODY_TRACKS.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🪟️ The status lines are a closed set, the track list is not — two sections, the second windowed.
pub fn render(scene: &RemodelingSnapshot, labels: &RemodelingLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let status = if scene.results.tracks.is_empty() {
        semio_plugin::ui_node_list([tree_item("remodeling-tracks.none", labels.tracks_none.as_str())])?
    } else {
        semio_plugin::ui_node_list([tree_item("remodeling-tracks.count", format!("{}: {}", labels.tracks.as_str(), scene.results.tracks.len()))])?
    };
    let unit = if is_metric(scene) { labels.speed_metres } else { labels.speed_units };
    PanelTreeBuilder::new("remodeling-tracks")?
        .section("remodeling-tracks.motion", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.panel_tracks.as_str())?), true, status)?
        .window_section(windows, "remodeling-tracks.tracks", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.tracks.as_str())?), true, &scene.results.tracks, |track| {
            let class = match track.class {
                TrackClass::Static => labels.track_static,
                TrackClass::Moving => labels.track_moving,
            };
            tree_item(format!("remodeling-tracks.track.{}", track.id), format!("{} ({}): {} {}, {:.2} {}", track.id, class.as_str(), track.length, labels.frames.as_str(), track.mean_speed, unit.as_str()))
        })?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
