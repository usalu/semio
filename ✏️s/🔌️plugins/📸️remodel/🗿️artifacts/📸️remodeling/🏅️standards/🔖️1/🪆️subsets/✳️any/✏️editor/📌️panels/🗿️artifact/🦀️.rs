//! 📄️ Remodeling play app panel — the artifact tree: the document's own entities (media streams, reconstructed
//! cameras, ground control points, motion tracks and result products). Commands, run state and key hints live on the
//! framework Run tab (`panels::run`), never here.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::ui_label;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MediaKind, MeshSource, RemodelingSnapshot};
use crate::editor::remodeling::panels::media::stream_title;
use semio_plugin::tree_item;
use semio_plugin::tree_item_desc;
use semio_plugin::ui_node_list;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;

//#region 🔖️Constants
pub const REMODELING_PLAY_BODY_ARTIFACT: &str = "remodeling.play.artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🗂️ The artifact tab: one tree body, no nested tabs.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"), group: PanelGroup::Workbench, body_key: Some(REMODELING_PLAY_BODY_ARTIFACT.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🌳️ One section per entity kind that the snapshot holds; a document with none shows the one empty hint.
pub fn render(scene: &RemodelingSnapshot, labels: &RemodelingLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let cameras = scene.results.trajectory.as_ref().map_or(&[][..], |trajectory| trajectory.poses.as_slice());
    let products: Vec<(&str, &str)> = [
        ("mesh", labels.mesh.as_str(), scene.results.mesh.source != MeshSource::Placeholder),
        ("sparse", labels.sparse_cloud.as_str(), scene.results.sparse.is_some()),
        ("dense", labels.dense_cloud.as_str(), scene.results.dense.is_some()),
        ("geo", labels.geo_products.as_str(), scene.results.geo.is_some()),
    ]
    .into_iter()
    .filter_map(|(id, label, present)| present.then_some((id, label)))
    .collect();
    let builder = PanelTreeBuilder::new("remodeling-document")?;
    if scene.streams.is_empty() && cameras.is_empty() && scene.gcps.is_empty() && scene.results.tracks.is_empty() && products.is_empty() {
        return builder.section("remodeling-document.empty", None, true, ui_node_list([tree_item("remodeling-document.empty.hint", ui_label(labels.no_streams.as_str())?)])?)?.build();
    }
    let mut builder = builder;
    if !scene.streams.is_empty() {
        builder = builder.window_section(windows, "remodeling-document.streams", Some(ui_label(labels.panel_media.as_str())?), true, &scene.streams, |stream| {
            let (title, detail) = match stream.kind {
                MediaKind::ImageSequence => (stream_title(stream, None, labels), Some(stream.name.clone())),
                MediaKind::Video => (stream.name.clone(), None),
            };
            tree_item_desc(format!("remodeling-document.stream.{}", stream.id), title, detail)
        })?;
    }
    if !cameras.is_empty() {
        builder = builder.window_section(windows, "remodeling-document.cameras", Some(ui_label(labels.cameras.as_str())?), true, cameras, |pose| tree_item(format!("remodeling-document.camera.{}", pose.camera_id), pose.camera_id.as_str()))?;
    }
    if !scene.gcps.is_empty() {
        builder = builder.window_section(windows, "remodeling-document.gcps", Some(ui_label(labels.gcps.as_str())?), true, &scene.gcps, |gcp| tree_item(format!("remodeling-document.gcp.{}", gcp.id), gcp.name.as_str()))?;
    }
    if !scene.results.tracks.is_empty() {
        builder = builder.window_section(windows, "remodeling-document.tracks", Some(ui_label(labels.tracks.as_str())?), true, &scene.results.tracks, |track| tree_item(format!("remodeling-document.track.{}", track.id), track.id.as_str()))?;
    }
    if !products.is_empty() {
        builder = builder.window_section(windows, "remodeling-document.products", Some(ui_label(labels.panel_results.as_str())?), true, &products, |(id, label)| tree_item(format!("remodeling-document.product.{id}"), *label))?;
    }
    builder.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
