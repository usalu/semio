//! 🧪️ Neutral Photoshop plane-to-image cases exercise the original asset payload.
use super::*;
use semio_framework_value::{retained_clone::{RetainedCloneClose,RetainedCloneGrant},RetainedWorkPoll};

#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 256,
        maximum_copy_bytes: 4096,
        maximum_capacity_bytes: 4096,
        maximum_release_bytes: 4096,
        maximum_depth: 4,
    }
}

fn hex(source: &str) -> Vec<u8> {
    source.as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect()
}

fn rect(source: &str) -> PsdRect {
    let v: Vec<i32> = source.split(',').map(|value|value.parse().unwrap()).collect();
    PsdRect { top:v[0], left:v[1], bottom:v[2], right:v[3] }
}

fn retire<T:semio_framework_value::RetireOwned>(value:T) {
    let mut source=Some(value);
    let mut slot=RetainedCloneClose::default();
    original_effect::with_effect(grant(),4096,&mut None,|effect|slot.begin_granted(&mut source,effect)).result.unwrap();
    for _ in 0..64 {
        if slot.is_empty() { break; }
        if let RetainedWorkPoll::Complete(turn)=original_effect::with_effect(grant(),4096,&mut None,|effect|slot.step_granted(256,effect)) {
            turn.result.unwrap();
        }
    }
    assert!(source.is_none() && slot.is_empty());
}

#[test]
fn psd_plane_asset_vectors_preserve_colour_and_expand_mask_coverage() {
    for line in include_str!("🔣️.txt").lines() {
        let case:Vec<_> = line.split('|').collect();
        let kind=if case[0]=="rgba" {RasterPsdPlaneKind::Rgba} else {RasterPsdPlaneKind::Mask};
        let key=RasterPsdPlaneKey { layer:9, kind, rect:rect(case[1]) };
        let target=rect(case[2]);
        let bytes=hex(case[4]);
        let pointer=bytes.as_ptr();
        let source=RasterPsdCollectedPlane { key, bytes };
        let mut job=RasterPsdAssetWork::new(source,target,case[3].parse().unwrap(),4096).unwrap_or_else(|_|panic!("valid source"));
        assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|effect|job.take(effect)),Err(RasterPsdPlaneError::Incomplete)));
        let zero=RetainedCloneGrant { maximum_items:0,..grant() };
        assert_eq!(original_effect::with_effect(zero,4096,&mut None,|effect|job.advance(effect)).unwrap().copied_items,0);
        for _ in 0..64 {
            if job.is_ready() { break; }
            if job.phase == Phase::MaskSamples {
                assert!(job.next_work_units() > 0);
                assert_eq!(job.next_demand().copy_bytes, job.next_work_units() as usize * 5);
            }
            let turn=original_effect::with_effect(grant(),1,&mut None,|effect|job.advance(effect)).unwrap();
            assert!(turn.copied_items<=1);
        }
        let short=RetainedCloneGrant { maximum_capacity_bytes:0,..grant() };
        assert!(original_effect::with_effect(short,4096,&mut None,|effect|job.take(effect)).unwrap().is_none());
        let (asset,_)=original_effect::with_effect(grant(),4096,&mut None,|effect|job.take(effect)).unwrap().unwrap();
        assert_eq!(asset.key,key);
        assert_eq!(asset.rect,target);
        assert_eq!(asset.image.frames[0].rgba8,hex(case[5]));
        if kind==RasterPsdPlaneKind::Rgba { assert_eq!(asset.image.frames[0].rgba8.as_ptr(),pointer); }
        let mutation = asset.into_add_layer_asset("psd-owned-asset".into());
        let RasterMutation::AddLayerAsset(asset) = mutation else { panic!("native image mutation required") };
        assert_eq!(asset.asset_id, "psd-owned-asset");
        assert_eq!(asset.asset.frames[0].rgba8,hex(case[5]));
        let mut handle = None;
        let mut materialize = RasterPsdAssetChildWork::default();
        for _ in 0..4096 {
            if materialize.next_demand(&asset.asset_id).unwrap().capacity_bytes != 0 { break; }
            let progress = original_effect::with_effect(grant(), 1, &mut None, |effect| materialize.advance(&asset.asset_id, &asset.asset, &mut handle, effect)).unwrap();
            assert_eq!(progress.retained_capacity_bytes, 0);
            assert!(handle.is_none());
        }
        let refused = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant() };
        original_effect::with_effect(refused, 2, &mut None, |effect| materialize.advance(&asset.asset_id, &asset.asset, &mut handle, effect)).unwrap();
        assert!(handle.is_none());
        original_effect::with_effect(grant(), 2, &mut None, |effect| materialize.advance(&asset.asset_id, &asset.asset, &mut handle, effect)).unwrap();
        let handle = handle.unwrap();
        let expected = semio_s_artifact_raster_raster_model::image_content_child_handle(&asset.asset_id, asset.asset.image());
        assert_eq!(handle.child_id, expected.child_id);
        assert_eq!(handle.target, expected.target);
        assert!(std::ptr::eq(handle.local_owner_ref().unwrap(), asset.asset.image()));
        retire(expected);
        retire(handle);
        retire(asset.asset);
        retire(job);
    }
}
