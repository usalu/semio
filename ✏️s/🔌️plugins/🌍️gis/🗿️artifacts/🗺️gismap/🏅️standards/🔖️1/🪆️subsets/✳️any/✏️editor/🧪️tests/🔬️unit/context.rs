//! 🎟️ Shared GIS2D law context.

#[path = "🎟️fixture.rs"]
mod fixture;

use semio_plugin::WindowMeasure;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::Gis2dCommand;
use semio_plugin::app::TypedOperationResultLane;
use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, new_app_with_registry_and_members};
use semio_plugin::{EditorApp, Effect, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::map_composition::GisMapMembers;

pub use fixture::*;

/// 🖼️ Renders and retires one GIS Map fixture component tree.
pub async fn render(app: &mut Gis2dTestApp, body_key: &str) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &main_window_view(), app.1.cx()).await.expect("render projection")
}

/// 🗺️ Decodes the tiled-map surface payload from one rendered fixture tree.
pub async fn render_tiled_map_scene(app: &mut Gis2dTestApp, body_key: &str) -> semio_ui_scene::TiledMapScene {
    semio_plugin::artifact_app_laws::decode_fixture_scene(&render(app, body_key).await).expect("decode tiled-map scene")
}

/// 📐️ Projects the main GIS Map window measures through the registered fixture.
pub async fn main_window_measures(app: &mut Gis2dTestApp) -> Vec<WindowMeasure> {
    let view = main_window_view();
    app.window_measures(&view).await.remove(view.window_id.as_deref().unwrap_or_default()).unwrap_or_default()
}

/// 🤝️ Applies disjoint commands to two registered, bound instances and proves convergence.
pub async fn assert_two_instances_converge<P>(channel: &str, command_a: Gis2dCommand, command_b: Gis2dCommand, probe: impl Fn(&Gis2dApp) -> P)
where
    P: PartialEq + std::fmt::Debug,
{
    let mut instance_a = app().await;
    let mut instance_b = app().await;
    assert_eq!(instance_a.artifact_generation_now(), instance_b.artifact_generation_now(), "hot peers start at the same generation");
    assert_eq!(instance_a.snapshot().expect("initial a"), instance_b.snapshot().expect("initial b"), "hot peers start from the same independently materialized document");
    let document_a = instance_a.document_text().await.expect("initial document a");
    let document_b = instance_b.document_text().await.expect("initial document b");
    assert_eq!(document_a.dsl, document_b.dsl, "hot peers start from the same serialized initial snapshot");
    let history = |ops: &str| ops.split_once('\n').map(|(head, rest)| (head.split_once(" schema=").map(|(_, schema)| schema.to_string()), rest.to_string()));
    assert_eq!(history(&document_a.ops), history(&document_b.ops), "hot peers start with the same schema and history cursor; every instance mints its own document identity");
    let (backbone_a, backbone_b) = store::os_store::backbone::MemoryBackbone::pair(channel, channel).await;
    instance_a.attach_hot_backbone(store::os_store::backbone::Backbones::Memory(backbone_a)).await.expect("attach hot backbone a after equal initial state proof");
    instance_b.attach_hot_backbone(store::os_store::backbone::Backbones::Memory(backbone_b)).await.expect("attach hot backbone b after equal initial state proof");
    dispatch(&mut instance_a, command_a).await;
    dispatch(&mut instance_b, command_b).await;
    for _ in 0..8 {
        semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance_a.0, "commitCheckpoint", None, &meta("actor-a"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("pump a");
        semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance_b.0, "commitCheckpoint", None, &meta("actor-b"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("pump b");
        instance_a.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("tick backbone a");
        instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("tick backbone b");
    }
    assert_eq!(probe(&instance_a), probe(&instance_b), "both instances must converge on the same snapshot");
    instance_a.detach_backbone().await.expect("detach backbone a");
    instance_b.detach_backbone().await.expect("detach backbone b");
    close(&mut instance_a);
    close(&mut instance_b);
}
