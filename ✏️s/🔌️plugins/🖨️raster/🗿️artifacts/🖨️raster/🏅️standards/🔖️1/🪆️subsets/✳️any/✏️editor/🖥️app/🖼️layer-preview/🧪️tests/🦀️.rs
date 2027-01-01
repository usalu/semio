//! 🧪️ The original PNG session reaches the exact retained Layers reader.
use super::*;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_raster_raster_editor_thumbnail_work::{producer::{PngPreview, settle}, RasterThumbnailVersion};
use semio_s_artifact_raster_raster_model::{RasterImageAsset, RasterImagePayload, RasterLayerNode, RasterTransform, retire_raster_value_cold, semio_image_from_rgba8};
use std::sync::Arc;
const ASSET: &str = "image-in-asset-000000000000000000000000000000000000000000000000";

#[semio_framework_async_macros::async_test]
async fn png_session_reaches_exact_layer_with_narrow_work_turns_and_retires() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(Box::new(semio_plugin::app::EmptyArtifactInstanceOperationOwner));
    let image = Arc::new(semio_image_from_rgba8(1, 1, vec![235, 45, 19, 64]));
    let payload = RasterImagePayload::from_shared(image.clone(), grant).result.ok().unwrap().0;
    let version = RasterThumbnailVersion { generation: 17, canonical_revision: [3; 32] };
    let mut producer = PngPreview::default();
    let mut completed = false;
    for _ in 0..100_000 {
        if caller.turn(grant, |cx| producer.step(&owner, 991, ASSET, &payload, version, cx)).unwrap() { completed = true; break; }
    }
    assert!(completed);
    for _ in 0..10_000 {
        if caller.turn(grant, |cx| settle(&owner, 991, 4, &[5; 32], Some(7), false, cx)).unwrap() { break; }
    }
    let mut snapshot = RasterSnapshot::default();
    let mut child = semio_s_artifact_raster_raster_io::mint_raster_asset_child(ASSET, &RasterImageAsset { mime: "image/png".into(), data: Vec::new() });
    child.set_local_owner(image.clone());
    snapshot.assets.insert(ASSET.into(), child).unwrap();
    snapshot.layers.push(RasterLayerNode::Pixel { id: "row".into(), name: "row".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(1), height: Some(1), image_key: Some(ASSET.into()), content: None, style: None });
    let history = semio_plugin::HistoryView::empty();
    let policy = semio_plugin::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant };
    let operation = semio_plugin::AppRenderOperationContext { app_instance_id: 1, base_revision: semio_framework_job::RevisionId(4), generation: semio_framework_job::Generation(4), canonical_base_revision: [5; 32], mounted_policy: policy };
    let view = ArtifactView::with_render_context(&snapshot, &history, semio_plugin::ChildContentView::EMPTY, operation, "doc", None).await.with_committed_render_snapshot(Some(7));
    let mut reader = LayersPreviewWork::default();
    let mut delivered = false;
    for _ in 0..100_000 {
        if caller.work_turn(grant, 128, |cx| reader.step(&owner, &view, cx)).unwrap() { delivered = true; break; }
    }
    assert!(delivered);
    assert_eq!(reader.row_pointer(), Some(&snapshot.layers[0] as *const RasterLayerNode as usize));
    assert!(reader.text.as_ref().is_some_and(|text| text.as_str().starts_with("data:image/png;base64,")));
    let mut local = LayersPreviewWork::default();
    assert!(!caller.turn(grant, |cx| local.start_local(&view, cx)).unwrap());
    let mut local_done = false;
    for _ in 0..100_000 {
        if caller.work_turn(grant, 128, |cx| local.step(&owner, &view, cx)).unwrap() { local_done = true; break; }
    }
    assert!(local_done);
    assert_eq!(local.row_pointer(), Some(&snapshot.layers[0] as *const RasterLayerNode as usize));
    assert!(local.text.as_ref().is_some_and(|text| text.as_str().starts_with("data:image/png;base64,")));
    let mut local_retiring = ControlledRetirement::retain(local);
    for _ in 0..100_000 {
        if local_retiring.terminal_is_empty() { break; }
        caller.turn(grant, |cx| {
            let demand = local_retiring.selected_demand(1024)?;
            semio_plugin::__job::close_original_effect_step(cx, demand, |effect| local_retiring.step(1024, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(local_retiring.terminal_is_empty());
    let mut nested = RasterSnapshot::default();
    let mut nested_child = semio_s_artifact_raster_raster_io::mint_raster_asset_child(ASSET, &RasterImageAsset { mime: "image/png".into(), data: Vec::new() });
    nested_child.set_local_owner(image.clone());
    nested.assets.insert(ASSET.into(), nested_child).unwrap();
    let pixel = RasterLayerNode::Pixel { id: "nested-row".into(), name: "nested-row".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(1), height: Some(1), image_key: Some(ASSET.into()), content: None, style: None };
    nested.layers.push(RasterLayerNode::Group { id: "group".into(), name: "group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: vec![pixel], style: None });
    let nested_owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(Box::new(semio_plugin::app::EmptyArtifactInstanceOperationOwner));
    let mut nested_producer = PngPreview::default();
    let mut nested_ready = false;
    for _ in 0..100_000 {
        if caller.turn(grant, |cx| nested_producer.step(&nested_owner, 991, ASSET, &payload, version, cx)).unwrap() { nested_ready = true; break; }
    }
    assert!(nested_ready);
    let mut nested_settled = false;
    for _ in 0..10_000 {
        if caller.turn(grant, |cx| settle(&nested_owner, 991, 5, &[6; 32], Some(8), false, cx)).unwrap() { nested_settled = true; break; }
    }
    assert!(nested_settled);
    let nested_operation = semio_plugin::AppRenderOperationContext { app_instance_id: 2, base_revision: semio_framework_job::RevisionId(5), generation: semio_framework_job::Generation(5), canonical_base_revision: [6; 32], mounted_policy: policy };
    let nested_view = ArtifactView::with_render_context(&nested, &history, semio_plugin::ChildContentView::EMPTY, nested_operation, "nested-doc", None).await.with_committed_render_snapshot(Some(8));
    let mut nested_reader = LayersPreviewWork::default();
    let mut nested_delivered = false;
    for _ in 0..100_000 {
        if caller.work_turn(grant, 128, |cx| nested_reader.step(&nested_owner, &nested_view, cx)).unwrap() { nested_delivered = true; break; }
    }
    assert!(nested_delivered);
    let RasterLayerNode::Group { children, .. } = &nested.layers[0] else { unreachable!() };
    assert_eq!(nested_reader.row_pointer(), Some(&children[0] as *const RasterLayerNode as usize));
    let mut nested_retiring = ControlledRetirement::retain(nested_reader);
    for _ in 0..100_000 {
        if nested_retiring.terminal_is_empty() { break; }
        caller.turn(grant, |cx| {
            let demand = nested_retiring.selected_demand(1024)?;
            semio_plugin::__job::close_original_effect_step(cx, demand, |effect| nested_retiring.step(1024, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(nested_retiring.terminal_is_empty());
    for _ in 0..100_000 {
        if nested_producer.terminal_is_empty() { break; }
        caller.turn(grant, |cx| nested_producer.close_step(cx).map(|_| ())).unwrap();
    }
    assert!(nested_producer.terminal_is_empty());
    let mut nested_aliases = semio_plugin::ArtifactInstanceOperationOwnerAliasRetirement::new(nested_owner);
    for _ in 0..100_000 {
        if nested_aliases.terminal_is_empty() { break; }
        caller.turn(grant, |cx| nested_aliases.step(cx, grant).map(|_| ()).map_err(Into::into)).unwrap();
    }
    assert!(nested_aliases.terminal_is_empty());
    drop(nested_view);
    retire_raster_value_cold(nested).unwrap();
    let replaced = ArtifactView::with_render_context(&snapshot, &history, semio_plugin::ChildContentView::EMPTY, operation, "doc", None).await.with_committed_render_snapshot(Some(8));
    let mut checked = false;
    for _ in 0..10_000 {
        if caller.work_turn(grant, 128, |cx| reader.step(&owner, &replaced, cx)).unwrap() { checked = true; break; }
    }
    assert!(checked);
    assert!(reader.row_pointer().is_none());
    let mut retiring = ControlledRetirement::retain(reader);
    for _ in 0..100_000 {
        if retiring.terminal_is_empty() { break; }
        caller.turn(grant, |cx| {
            let demand = retiring.selected_demand(1024)?;
            semio_plugin::__job::close_original_effect_step(cx, demand, |effect| retiring.step(1024, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(retiring.terminal_is_empty());
    for _ in 0..100_000 {
        if producer.terminal_is_empty() { break; }
        caller.turn(grant, |cx| producer.close_step(cx).map(|_| ())).unwrap();
    }
    assert!(producer.terminal_is_empty());
    retire_raster_value_cold(payload).unwrap();
    let mut aliases = semio_plugin::ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
    for _ in 0..100_000 {
        if aliases.terminal_is_empty() { break; }
        caller.turn(grant, |cx| aliases.step(cx, grant).map(|_| ()).map_err(Into::into)).unwrap();
    }
    assert!(aliases.terminal_is_empty());
    drop(view);
    drop(replaced);
    retire_raster_value_cold(snapshot).unwrap();
    caller.finish();
}
