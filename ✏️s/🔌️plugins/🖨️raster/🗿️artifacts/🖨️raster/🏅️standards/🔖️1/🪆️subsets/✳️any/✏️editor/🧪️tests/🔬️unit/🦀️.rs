#[path = "🧰️context/🦀️.rs"]
pub mod context;

semio_plugin::history_edit_acceptance_law!("raster", RasterPlayApp, raster_app_manifest_for_tests, "../../../../../../../../..");

use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::EditorApp;
use semio_plugin::WindowMeasure;
use context::*;
use semio_s_artifact_raster_raster_editor::*;
use semio_s_artifact_raster_raster_editor::config::RasterConfig;
use semio_s_artifact_raster_raster_editor::modes::edit::windows::composite;
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_framework_pack_json::Value;
use semio_framework::InteractiveJobClassification;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::UtilityCategory;
use semio_s_artifact_raster_raster_editor::panels::{catalogue, document, inspection, masks};
use semio_s_artifact_raster_raster_model::{layer_name, layer_visible};
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document;
use semio_plugin::{artifact_app_laws, PluginApp, SET_ACTIVE_UTILITY_ACTION_ID};
use store::os_store::backbone::MemoryBackbone;

include!("📥️envelope-and-scene-laws/🦀️.rs");

include!("🧭️layer-and-camera-laws/🦀️.rs");

include!("🔁️wire-and-action-bridge-laws/🦀️.rs");

include!("🏔️mounted-boot-laws/🦀️.rs");

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    let mut app = semio_app().await;
    let json = render(&mut app, "raster.play.layers").await;
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}
