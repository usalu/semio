//! 🧪️ A leased row reaches a private PNG before actor publication.
use super::*;
use crate::candidate::VisibleCandidate;
use semio_framework_value::{retirement::{RetireOwned, controlled::ControlledRetirement}, RetainedCloneGrant};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_plugin::plugin_app_close_prelude::store::os_store::snapshot_read::SnapshotReadRegistryHandle;
use semio_s_artifact_raster_raster_model::{RasterImageAsset, RasterLayerNode, RasterTransform, retire_raster_value_cold, semio_image_from_rgba8};
use std::sync::Arc;

fn retire<T: RetireOwned>(value: T, caller: &mut OriginalWorkFixture, grant: RetainedCloneGrant) {
    let mut owner = ControlledRetirement::retain(value);
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        caller.turn(grant, |cx| { let demand = owner.selected_demand(1024)?; semio_plugin::__job::close_original_effect_step(cx, demand, |effect| owner.step(1024, effect))?; Ok(()) }).unwrap();
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn exact_leased_row_produces_a_private_indexed_uri() {
    let image = Arc::new(semio_image_from_rgba8(1, 1, vec![235, 45, 19, 64]));
    let mut asset = semio_s_artifact_raster_raster_io::mint_raster_asset_child("asset", &RasterImageAsset { mime: "image/png".into(), data: Vec::new() });
    asset.set_local_owner(image.clone());
    let mut snapshot = RasterSnapshot::default();
    snapshot.assets.insert("asset".into(), asset).unwrap();
    snapshot.layers.push(RasterLayerNode::Pixel { id: "row".into(), name: "row".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(1), height: Some(1), image_key: Some("asset".into()), content: None, style: None });
    let root = Arc::new(snapshot);
    let registry = SnapshotReadRegistryHandle::new();
    assert!(registry.publish_authority(4, [5; 32]));
    let lease = registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_| panic!("issue captured read"));
    let read = SnapshotRead::new_captured(Arc::clone(&root), lease, 4, [5; 32]);
    let candidate = VisibleCandidate { snapshot: Arc::as_ptr(&root) as usize, row: &root.layers[0] as *const RasterLayerNode as usize, generation: 4, revision: [5; 32], incarnation: 7 };
    let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock();
    let mut validator = Some(caller.work_turn(grant, 128, |cx| VisibleCandidateValidation::admit(candidate, cx)).unwrap().unwrap());
    let mut work = caller.work_turn(grant, 128, |cx| PrivateThumbnailWork::admit(&mut validator, cx)).unwrap().unwrap();
    let mut done = false;
    for _ in 0..1_000_000 {
        match caller.work_turn(grant, 128, |cx| work.step(&read, 7, cx)).unwrap() { PrivateStep::Ready => { done = true; break; }, PrivateStep::Refused => panic!("current source refused"), PrivateStep::Pending => {} }
    }
    assert!(done);
    let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let mut result = None; let mut text = None;
    assert!(!caller.work_turn(short, 128, |cx| work.take_output_into(&read, 7, &mut result, &mut text, cx)).unwrap());
    assert!(!caller.work_turn(grant, 128, |cx| work.take_output_into(&read, 8, &mut result, &mut text, cx)).unwrap());
    assert!(!caller.work_turn(grant, 128, |cx| work.take_output_into(&read, 7, &mut result, &mut text, cx)).unwrap());
    assert!(caller.work_turn(grant, 128, |cx| work.take_output_into(&read, 7, &mut result, &mut text, cx)).unwrap());
    let result = result.unwrap(); let text = text.unwrap();
    assert_eq!(result.frontier, candidate);
    assert!(text.len() <= 512);
    assert_eq!(semio_framework_ui_row_thumbnail::decode(text.as_str()).unwrap()[0], [235, 45, 19, 64]);
    retire((result, text), &mut caller, grant);
    retire(work, &mut caller, grant);
    assert!(read.return_to_registry()); assert!(!registry.has_returned()); drop(registry);
    retire_raster_value_cold(Arc::try_unwrap(root).unwrap_or_else(|_| panic!("read alias retained"))).unwrap();
    drop(image); caller.finish();
}
