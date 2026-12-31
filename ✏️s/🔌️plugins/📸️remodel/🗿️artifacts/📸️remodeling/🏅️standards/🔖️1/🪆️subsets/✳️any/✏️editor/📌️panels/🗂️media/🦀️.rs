//! 🗂️ Remodeling play app panel — the Media tab: an import drop zone plus one group per imported
//! stream.

use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_frames::REMODELING_MEDIA_ACCEPT;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{remodeling_action, ui_label, ui_value_map, ui_value_text, REMODELING_PLAY_APP_ID};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::guidance::facts_of;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::excluded_photos;
use semio_ui_contract::{Buildable, HasBase};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_asset_dimensions;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::tree_group;
use semio_plugin::tree_item;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_plugin::BuiltNode;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;

//#region 🔖️Constants
pub const REMODELING_PANEL_MEDIA_ID: &str = "remodeling.media";
pub const REMODELING_PLAY_BODY_MEDIA: &str = "remodeling.play.media";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(REMODELING_PANEL_MEDIA_ID.into()), label: LocalizedLabel::native("Media", "Medien"), group: PanelGroup::Workbench, body_key: Some(REMODELING_PLAY_BODY_MEDIA.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🔢️ `count` with the singular or plural label it takes.
fn counted(count: usize, one: LabelText, other: LabelText) -> String {
    (if count == 1 { one } else { other }).fill(&[("count", &count.to_string())]).into_string()
}

/// 🏷️ What one stream holds in one line: photos with their pixel size, or a video by name with its frames, pixel size and
/// duration.
pub fn stream_title(stream: &MediaStream, size: Option<(u32, u32)>, labels: &RemodelingLabels) -> String {
    let count = stream.frames.len();
    let source = stream.source.as_ref();
    let pixels = source.map(|source| (source.width, source.height)).or(size).map(|(width, height)| format!("{width} × {height}"));
    let parts = match stream.kind {
        MediaKind::ImageSequence => vec![Some(counted(count, labels.photos_one, labels.photos_other)), pixels],
        MediaKind::Video => vec![
            Some(stream.name.clone()),
            Some(counted(count, labels.frames_one, labels.frames_other)),
            pixels,
            source.map(|source| format!("{} s", format!("{:.1}", source.duration_ms / 1000.0).replace('.', labels.decimal_mark.as_str()))),
        ],
    };
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// 🧭️ What the capture states about the frames of one stream; `None` when it states nothing.
pub fn capture_line(scene: &RemodelingSnapshot, stream: &MediaStream, labels: &RemodelingLabels) -> Option<String> {
    let priors: Vec<_> = scene.frame_priors.iter().filter(|prior| stream.frames.iter().any(|frame| frame.asset_id == prior.asset_id)).collect();
    let (posed, depth, masks, geo) = priors.iter().fold((0, 0, 0, 0), |(posed, depth, masks, geo), prior| (posed + usize::from(prior.pose.is_some()), depth + usize::from(prior.depth.is_some()), masks + usize::from(prior.mask.is_some()), geo + usize::from(prior.geo.is_some())));
    (posed + depth + masks + geo > 0).then(|| labels.stream_capture.fill(&[("posed", &posed.to_string()), ("frames", &stream.frames.len().to_string()), ("depth", &depth.to_string()), ("masks", &masks.to_string()), ("geo", &geo.to_string())]).into_string())
}

/// 🖼️ One picture of one stream with what the person and the last run decided about it.
struct Photo {
    stream_id: String,
    asset_id: String,
    label: String,
    excluded: bool,
    state: String,
}

/// 🏷️ What a picture is called: the name of its file, else its number in the list.
pub fn photo_name(file_name: Option<&str>, number: usize, labels: &RemodelingLabels) -> String {
    match file_name.filter(|name| !name.trim().is_empty()) {
        Some(name) => name.to_string(),
        None => labels.photo_numbered.fill(&[("number", &number.to_string())]).into_string(),
    }
}

/// 🖼️ Every picture of the document with its state: excluded, rejected and why, used, or not reconstructed yet.
fn photos(scene: &RemodelingSnapshot, labels: &RemodelingLabels) -> Vec<Photo> {
    let excluded = excluded_photos(scene);
    let names: std::collections::BTreeMap<&str, &str> = scene.frame_priors.iter().map(|prior| (prior.asset_id.as_str(), prior.file_name.as_str())).collect();
    let facts = facts_of(scene);
    let placed: std::collections::BTreeSet<_> = scene.results.trajectory.iter().flat_map(|trajectory| &trajectory.poses).filter_map(|pose| pose.capture.as_ref())
        .map(|capture| (capture.stream_id.as_str(), capture.frame_index, capture.asset_id.as_str())).collect();
    let mut photos = Vec::new();
    for (stream, facts) in scene.streams.iter().zip(&facts.streams) {
        for frame in &stream.frames {
            let out = excluded.contains(&frame.asset_id);
            let state = if out {
                labels.photo_excluded
            } else if facts.blurred.contains(&frame.index) {
                labels.photo_blurred
            } else if facts.unreadable.contains(&frame.index) {
                labels.photo_unreadable
            } else if facts.unplaced.contains(&frame.index) {
                labels.photo_unplaced
            } else if placed.contains(&(stream.id.as_str(), frame.index, frame.asset_id.as_str())) {
                labels.photo_used
            } else {
                labels.photo_new
            };
            photos.push(Photo { stream_id: stream.id.clone(), asset_id: frame.asset_id.clone(), label: photo_name(names.get(frame.asset_id.as_str()).copied(), photos.len() + 1, labels), excluded: out, state: state.as_str().to_string() });
        }
    }
    photos
}

/// 🔘️ One picture row: its name, its state, and the actions to leave it out or take it back and to remove it.
fn photo_row(photo: &Photo, labels: &RemodelingLabels) -> UiAssemblyResult<BuiltNode> {
    let failed = || semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "the media panel exceeded a fixed UI capacity");
    let arguments = ui_value_map([("streamId", ui_value_text(&photo.stream_id)?), ("assetId", ui_value_text(&photo.asset_id)?)])?;
    let toggle = if photo.excluded { labels.photo_include } else { labels.photo_exclude };
    let toggle = semio_plugin::row_action(if photo.excluded { "eye" } else { "eye-off" }, toggle.as_str(), "togglePhoto", semio_plugin::RowActionPlacement::Row)?;
    let remove = semio_plugin::row_action("trash-2", labels.photo_remove.as_str(), "removePhoto", semio_plugin::RowActionPlacement::Row)?;
    semio_ui_contract::tree_item(semio_ui_contract::Label(semio_plugin::UiText::clipped(&photo.label)))
        .description(semio_plugin::UiText::clipped(&photo.state))
        .try_id(format!("remodeling-media.photo.{}.{}", photo.stream_id, photo.asset_id))
        .map_err(|_| failed())?
        .target(semio_plugin::row_target(REMODELING_PLAY_APP_ID, Some(arguments), None)?)
        .try_row_action(toggle)
        .map_err(|(_, _)| failed())?
        .try_row_action(remove)
        .map_err(|(_, _)| failed())?
        .try_build()
        .map_err(|_| failed())
}

/// 🪟️ A multi-camera import brings in more streams than one node admits, so the stream list is its
/// own windowed section beside the fixed drop zone.
pub fn render(scene: &RemodelingSnapshot, labels: &RemodelingLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let (status, formats) = match scene.streams.is_empty() {
        true => (labels.no_streams, Some(labels.media_formats.as_str().to_string())),
        false => (labels.media_formats, None),
    };
    let chrome = semio_plugin::ui_node_list([
        tree_item_desc("remodeling-media-drop", status.as_str(), formats),
        tree_item_with_action("remodeling-media.import-photos", labels.import_photos.as_str(), None, remodeling_action("importFrames", None)?),
        tree_item_with_action("remodeling-media.import-video", labels.import_video.as_str(), None, remodeling_action("importVideo", None)?),
        tree_item_with_action("remodeling-media.import-model", labels.import_model.as_str(), None, remodeling_action("importModel", None)?),
    ])?;
    let (drop_action, _) = remodeling_action("importFramePayload", None)?;
    PanelTreeBuilder::new("remodeling-media")?
        .section("remodeling-media.streams", None, true, chrome)?
        .window_section(windows, "remodeling-media.photos", Some(ui_label(labels.photos_section.as_str())?), true, &photos(scene, labels), |photo| photo_row(photo, labels))?
        .window_section(windows, "remodeling-media.imported", Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label(labels.panel_media.as_str())?), true, &scene.streams, |stream| {
            let camera = stream.camera_id.as_ref().and_then(|camera_id| scene.calibration.cameras.iter().find(|camera| camera.id == *camera_id));
            let (focal, camera_name) = match camera {
                Some(camera) => (labels.focal_from_camera.fill(&[("pixels", &format!("{:.0}", camera.fx))]).into_string(), Some(camera.label.clone())),
                None => (labels.focal_guessed.as_str().to_string(), None),
            };
            let detail = |part: &str| format!("remodeling-media.stream-detail.{}.{part}", stream.id);
            let name = (stream.kind == MediaKind::ImageSequence).then(|| tree_item(detail("name"), stream.name.as_str()));
            let sync = (stream.sync_offset_ms != 0.0).then(|| tree_item(detail("sync"), format!("{}: {:.1} ms", labels.sync_offset.as_str(), stream.sync_offset_ms)));
            let capture = capture_line(scene, stream, labels).map(|line| tree_item(detail("capture"), line));
            let rows = semio_plugin::ui_node_list(name.into_iter().chain([tree_item_desc(detail("focal"), focal, camera_name)]).chain(capture).chain(sync))?;
            let size = stream.frames.first().and_then(|frame| remodeling_asset_dimensions(scene, &frame.asset_id));
            tree_group(format!("remodeling-media.stream.{}", stream.id), stream_title(stream, size, labels), true, rows)
        })?
        .drop_action(drop_action)
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
