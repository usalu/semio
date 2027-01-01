//! 🧪️ Genuine captured reads and independent neutral candidate cases.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_plugin::plugin_app_close_prelude::store::os_store::snapshot_read::SnapshotReadRegistryHandle;
use semio_s_artifact_raster_raster_model::{RasterImageAsset, RasterTransform, retire_raster_value_cold, semio_image_from_rgba8};
use std::sync::Arc;
use semio_framework_value::{retirement::{RetireOwned, controlled::ControlledRetirement}, RetainedCloneGrant};

fn retire<T: RetireOwned>(value: T, caller: &mut OriginalWorkFixture, grant: RetainedCloneGrant) {
    let mut owner = ControlledRetirement::retain(value);
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        caller.turn(grant, |cx| {
            let demand = owner.selected_demand(1024)?;
            semio_plugin::__job::close_original_effect_step(cx, demand, |effect| owner.step(1024, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn exact_candidate_obeys_paid_grants_and_captured_authority() {
    for row in include_str!("cases.tsv").lines() {
        let columns: Vec<_> = row.split('|').collect();
        let case = columns[0]; let expected = columns[8];
        let mut snapshot = RasterSnapshot::default();
        let image = Arc::new(semio_image_from_rgba8(1, 1, vec![7, 9, 11, 255]));
        let key = if case == "missing-asset" { "absent" } else { "image-key" };
        let mut asset = semio_s_artifact_raster_raster_io::mint_raster_asset_child("image-key", &RasterImageAsset { mime: "image/png".into(), data: Vec::new() });
        if case != "missing-local-image" { asset.set_local_owner(image.clone()); }
        snapshot.assets.insert("image-key".into(), asset).unwrap();
        let pixel = RasterLayerNode::Pixel { id: "row".into(), name: "row".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(1), height: Some(1), image_key: Some(key.into()), content: None, style: None };
        if case == "valid-nested" {
            snapshot.layers.push(RasterLayerNode::Group { id: "group".into(), name: "group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: vec![pixel], style: None });
        } else { snapshot.layers.push(pixel); }
        let root = Arc::new(snapshot);
        let registry = SnapshotReadRegistryHandle::new();
        assert!(registry.publish_authority(4, [5; 32]));
        let lease = registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_| panic!("issue captured read"));
        let read = SnapshotRead::new_captured(Arc::clone(&root), lease, 4, [5; 32]);
        let row_node = match &root.layers[0] { RasterLayerNode::Group { children, .. } => &children[0], row => row };
        let candidate = VisibleCandidate {
            snapshot: Arc::as_ptr(&root) as usize + usize::from(case == "foreign-snapshot"),
            row: row_node as *const RasterLayerNode as usize + usize::from(case == "foreign-row"),
            generation: if case == "stale-generation" { 3 } else { 4 },
            revision: if case == "stale-revision" { [6; 32] } else { [5; 32] },
            incarnation: 7,
        };
        let incarnation = if case == "stale-incarnation" { 8 } else { 7 };
        let mut caller = OriginalWorkFixture::new();
        let grant = OriginalWorkFixture::stock();
        let mut short = grant; short.maximum_copy_bytes = 0;
        assert!(caller.work_turn(short, 128, |cx| VisibleCandidateValidation::admit(candidate, cx)).unwrap().is_none());
        let mut work = caller.work_turn(grant, 128, |cx| VisibleCandidateValidation::admit(candidate, cx)).unwrap().unwrap();
        for axis in 0..4 {
            let mut denied = grant; let mut fuel = 128;
            match axis { 0 => denied.maximum_items = 0, 1 => denied.maximum_copy_bytes = 0, 2 => denied.maximum_depth = 0, _ => fuel = 40 }
            assert_eq!(caller.work_turn(denied, fuel, |cx| work.step(&read, incarnation, cx)).unwrap(), ValidationStep::Pending);
        }
        let mut status = ValidationStep::Pending;
        for _ in 0..10000 {
            status = caller.work_turn(grant, 128, |cx| work.step(&read, incarnation, cx)).unwrap();
            if status != ValidationStep::Pending { break }
        }
        if expected == "ready" {
            assert_eq!(status, ValidationStep::Ready);
            let mut output = None;
            assert!(work.is_ready());
            assert!(!caller.work_turn(short, 128, |cx| work.take_result_into(&read, incarnation, &mut output, cx)).unwrap());
            assert!(output.is_none() && work.is_ready());
            if case == "cancel-after-ready" { work.cancel(); assert!(work.terminal_is_empty()); }
            else if case == "superseded-after-ready" {
                assert!(registry.publish_authority(5, [6; 32]));
                assert!(caller.work_turn(grant, 128, |cx| work.take_result(&read, incarnation, cx)).unwrap().is_none());
                assert!(work.terminal_is_empty());
            } else {
                assert!(caller.work_turn(grant, 128, |cx| work.take_result_into(&read, incarnation, &mut output, cx)).unwrap());
                assert!(!caller.work_turn(grant, 128, |cx| work.take_result_into(&read, incarnation, &mut output, cx)).unwrap());
                let result = output.take().unwrap();
                assert_eq!(result.frontier, candidate); assert_eq!(&result.key[..result.key_len], b"image-key");
                assert!(std::ptr::eq(result.image.image(), image.as_ref()));
                retire(result, &mut caller, grant); assert!(work.terminal_is_empty());
            }
        } else if case == "missing-local-image" {
            assert_eq!(status, ValidationStep::Ready);
            assert!(caller.work_turn(grant, 128, |cx| work.take_result(&read, incarnation, cx)).unwrap().is_none());
            assert!(work.terminal_is_empty());
        } else { assert_eq!(status, ValidationStep::Refused, "{case}"); assert!(work.terminal_is_empty()); }
        retire(work, &mut caller, grant);
        assert!(read.return_to_registry()); assert!(!registry.has_returned());
        drop(registry);
        retire_raster_value_cold(Arc::try_unwrap(root).unwrap_or_else(|_| panic!("read alias retained"))).unwrap();
        drop(image); caller.finish();
    }
}

#[test]
fn cancel_keeps_unacquired_alias_empty() {
    let candidate = VisibleCandidate { snapshot: 1, row: 2, generation: 3, revision: [4; 32], incarnation: 5 };
    let mut caller = OriginalWorkFixture::new(); let grant = OriginalWorkFixture::stock();
    let mut work = caller.work_turn(grant, 128, |cx| VisibleCandidateValidation::admit(candidate, cx)).unwrap().unwrap();
    work.cancel(); assert!(work.terminal_is_empty());
    retire(work, &mut caller, grant); caller.finish();
}
