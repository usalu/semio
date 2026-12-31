//! 🧪️ Raster source custody and publication laws.
use super::*;
use semio_s_artifact_raster_raster_model::{retire_raster_value_cold, semio_image_from_rgba8};
use std::sync::Arc;

fn grant(bytes: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 }
}

#[test]
fn certified_result_keeps_source_and_rejects_stale_publication() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let width = law["width"].as_u64().unwrap() as u32;
    let height = law["height"].as_u64().unwrap() as u32;
    let mut pixels = vec![0; width as usize * height as usize * 4];
    let pixel = law["pixel"].as_array().unwrap();
    for i in 0..4 { pixels[i] = pixel[i].as_u64().unwrap() as u8; }
    let image = Arc::new(semio_image_from_rgba8(width, height, pixels));
    let replacement = Arc::new(semio_image_from_rgba8(1, 1, vec![0; 4]));
    let version = RasterThumbnailVersion { base_revision: 4, generation: 3, canonical_revision: [7;32], asset_digest: [9;32] };
    let alias = || RasterImagePayload::from_shared(image.clone(), grant(0)).result.ok().unwrap().0;
    let demand = RasterThumbnailWork::demands();
    let refused = RasterThumbnailWork::admit(alias(), version, grant(demand.copy_bytes - 1));
    assert_eq!(refused.work, 0);
    retire_raster_value_cold(refused.result.err().unwrap()).unwrap();
    for budget in law["budgets"].as_array().unwrap() {
        let turn = RasterThumbnailWork::admit(alias(), version, grant(demand.copy_bytes));
        assert_eq!(turn.work, 1);
        let (mut work, receipt) = turn.result.ok().unwrap();
        assert_eq!(receipt.copied_bytes, demand.copy_bytes);
        let publish_grant = grant(RasterThumbnailWork::publish_demands().copy_bytes);
        let short_publish = grant(RasterThumbnailWork::publish_demands().copy_bytes - 1);
        assert!(work.take_if(version, image.as_ref(), publish_grant).result.ok().unwrap().is_none());
        let budget = budget.as_u64().unwrap() as usize;
        assert_eq!(work.progress(), 0);
        while !work.is_complete() { let before = work.progress(); let spent = work.advance(budget); assert!((1..=budget).contains(&spent)); assert_eq!(work.progress(), before + spent as u64); }
        let stale = RasterThumbnailVersion { generation: version.generation + 1, ..version };
        assert!(work.take_if(stale, image.as_ref(), publish_grant).result.ok().unwrap().is_none());
        assert!(work.take_if(version, replacement.as_ref(), publish_grant).result.ok().unwrap().is_none());
        assert!(work.take_if(version, image.as_ref(), short_publish).result.is_err());
        let (ready, receipt) = work.take_if(version, image.as_ref(), publish_grant).result.ok().unwrap().unwrap();
        assert_eq!(receipt.copied_bytes, RasterThumbnailWork::publish_demands().copy_bytes);
        assert!(std::ptr::eq(ready.image(), image.as_ref()));
        assert_eq!(ready.version(), version);
        assert_eq!(ready.cells()[0], std::array::from_fn(|i| law["cell"][i].as_u64().unwrap() as u8));
        let mut slot = RasterThumbnailSlot::default();
        let full = grant(RasterThumbnailSlot::install_demands().copy_bytes);
        let stale_install = slot.install(ready, stale, image.as_ref(), full);
        assert_eq!(stale_install.work, 0);
        let ready = stale_install.result.err().unwrap();
        let replaced_install = slot.install(ready, version, replacement.as_ref(), full);
        assert_eq!(replaced_install.work, 0);
        let ready = replaced_install.result.err().unwrap();
        let short = grant(RasterThumbnailSlot::install_demands().copy_bytes - 1);
        let refused = slot.install(ready, version, image.as_ref(), short);
        assert_eq!(refused.work, 0);
        let ready = refused.result.err().unwrap();
        let admitted = slot.install(ready, version, image.as_ref(), grant(RasterThumbnailSlot::install_demands().copy_bytes));
        assert_eq!(admitted.work, 1);
        assert!(slot.read(stale, image.as_ref()).is_none());
        assert!(slot.read(version, replacement.as_ref()).is_none());
        assert_eq!(slot.read(version, image.as_ref()).unwrap()[0], std::array::from_fn(|i| law["cell"][i].as_u64().unwrap() as u8));
        let short_take = slot.take(short);
        assert_eq!(short_take.work, 0);
        assert!(short_take.result.is_err());
        assert!(slot.read(version, image.as_ref()).is_some());
        retire_raster_value_cold(slot).unwrap();
    }
    let (mut cancelled, _) = RasterThumbnailWork::admit(alias(), version, grant(demand.copy_bytes)).result.ok().unwrap();
    assert_eq!(cancelled.advance(1), 1);
    let cancel_grant = grant(RasterThumbnailWork::cancel_demands().copy_bytes);
    let short_cancel = grant(RasterThumbnailWork::cancel_demands().copy_bytes - 1);
    assert!(cancelled.cancel(short_cancel).result.is_err());
    let (source, receipt) = cancelled.cancel(cancel_grant).result.ok().unwrap().unwrap();
    assert_eq!(receipt.copied_bytes, RasterThumbnailWork::cancel_demands().copy_bytes);
    retire_raster_value_cold(source).unwrap();
    assert!(cancelled.cancel(cancel_grant).result.ok().unwrap().is_none());
    retire_raster_value_cold(cancelled).unwrap();
    let (active, _) = RasterThumbnailWork::admit(alias(), version, grant(demand.copy_bytes)).result.ok().unwrap();
    retire_raster_value_cold(active).unwrap();
    let (mut complete, _) = RasterThumbnailWork::admit(alias(), version, grant(demand.copy_bytes)).result.ok().unwrap();
    while !complete.is_complete() { assert!(complete.advance(4096) > 0); }
    let (ready, _) = complete.take_if(version, image.as_ref(), grant(RasterThumbnailWork::publish_demands().copy_bytes)).result.ok().unwrap().unwrap();
    retire_raster_value_cold(ready).unwrap();
    retire_raster_value_cold(complete).unwrap();
}
