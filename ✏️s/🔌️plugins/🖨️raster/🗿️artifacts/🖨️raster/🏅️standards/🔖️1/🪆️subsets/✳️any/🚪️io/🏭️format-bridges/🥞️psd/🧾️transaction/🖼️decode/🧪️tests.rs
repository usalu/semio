//! 🧪️ Language-neutral page identity examples.
use super::*;
use semio_s_artifact_stdio_psd::PsdRect;

#[test]
fn page_identity_preserves_record_kind_bounds_and_offset() {
    let rect = PsdRect { top: 1, left: 2, bottom: 4, right: 6 };
    for line in include_str!("🔣️pages.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let kind = if fields[0] == "rgba" { RasterPsdPlaneKind::Rgba } else { RasterPsdPlaneKind::Mask };
        let coords: Vec<i32> = fields[2].split(',').map(|s| s.parse().unwrap()).collect();
        let page = PsdLayerPage { layer: fields[1].parse().unwrap(), kind: if kind == RasterPsdPlaneKind::Rgba { PsdLayerPageKind::Pixels } else { PsdLayerPageKind::Mask }, rect: PsdRect { top: coords[0], left: coords[1], bottom: coords[2], right: coords[3] }, offset: fields[3].parse().unwrap(), pixels: vec![0; fields[4].parse().unwrap()] };
        let key = RasterPsdPlaneKey { layer: 7, kind, rect };
        assert_eq!(page_matches(&page, key, 0), fields[5] == "valid");
    }
}

use super::super::super::{RasterPsdEditableAdmission, RasterPsdEditableLimits, RasterPsdSource, RasterPsdSourceWork};
use semio_framework_value::{retained_clone::{RetainedCloneClose, RetainedCloneGrant}, RetainedWorkPoll};
#[path = "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 16 } }
fn retire<T: semio_framework_value::RetireOwned>(value: T) {
    let mut value = Some(value); let mut close = RetainedCloneClose::default();
    for _ in 0..10000 {
        if value.is_none() && close.is_empty() { break }
        original_effect::with_effect(grant(), 1 << 30, &mut None, |effect| {
            if close.is_empty() { close.begin_granted(&mut value, effect).result.unwrap(); }
            else if let RetainedWorkPoll::Complete(turn) = close.step_granted(256, effect) { turn.result.unwrap(); }
        });
    }
    assert!(value.is_none() && close.is_empty());
}
fn document() -> (RasterPsdEditableDocument, *const u8) {
    let bytes = include_bytes!("../../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec();
    let pointer = bytes.as_ptr();
    let mut source = RasterPsdSourceWork::new(bytes, 4096);
    for _ in 0..128 { if source.layer_count().is_some() { break } original_effect::with_effect(grant(), 4096, &mut None, |e| source.advance(e)).unwrap(); }
    let (result, _) = original_effect::with_effect(grant(), 1, &mut None, |e| source.take(e)).unwrap().unwrap();
    retire(source);
    let RasterPsdSource::Editable { source, records } = result else { panic!("layered fixture") };
    let limits = RasterPsdEditableLimits { metadata_bytes: 1 << 20, decoded_bytes: 1 << 20, depth: 32, name_units: 256 };
    let mut admission = RasterPsdEditableAdmission::new(source, records, limits).unwrap_or_else(|_| panic!("source"));
    for _ in 0..3000 { if admission.progress().done { break } original_effect::with_effect(grant(), 4096, &mut None, |e| admission.advance(e)).unwrap(); }
    let (document, _) = original_effect::with_effect(grant(), 4096, &mut None, |e| admission.take_result(e)).unwrap().unwrap();
    retire(admission);
    (document, pointer)
}
fn decode(document: RasterPsdEditableDocument, ordinal: usize, masked: bool) -> RasterPsdRecordAssetsResult {
    let pointer = document.source_bytes().as_ptr();
    let mut work = RasterPsdRecordAssets::new(document, ordinal, format!("pixel-{ordinal}"), masked.then(|| format!("mask-{ordinal}")), 1 << 20).unwrap_or_else(|_| panic!("record"));
    assert!(matches!(original_effect::with_effect(grant(), 1, &mut None, |e| work.take_result(e)), Err(RasterPsdRecordAssetError::Incomplete)));
    for _ in 0..10000 {
        if work.is_ready() { break }
        assert_eq!(work.source_bytes().as_ptr(), pointer);
        let before = work.progress();
        let short = RetainedCloneGrant { maximum_items: 0, ..grant() };
        assert_eq!(original_effect::with_effect(short, 4096, &mut None, |e| work.advance(e)).unwrap(), RetainedCloneProgress::default());
        assert_eq!(work.progress(), before);
        original_effect::with_effect(grant(), 4096, &mut None, |e| work.advance(e)).unwrap();
    }
    assert!(work.is_ready());
    original_effect::with_effect(grant(), 4096, &mut None, |e| work.take_result(e)).unwrap().unwrap().0
}
#[test]
fn validated_records_make_native_assets_and_preserve_the_original_source() {
    let (document, pointer) = document();
    let first = decode(document, 0, false);
    assert_eq!(first.document.source_bytes().as_ptr(), pointer);
    let RasterMutation::AddLayerAsset(pixel) = first.pixel else { panic!("pixel mutation") };
    assert_eq!(pixel.asset_id, "pixel-0");
    assert_eq!(pixel.asset.frames[0].rgba8, [240,20,20,255,240,20,20,255]);
    retire(pixel.asset);
    let mut document = first.document;
    let (event, cursor) = document.event_and_cursor(1).unwrap();
    original_effect::with_effect(grant(), 4096, &mut None, |e| cursor.skip_group(event, e)).unwrap().unwrap();
    let second = decode(document, 2, true);
    assert_eq!(second.document.source_bytes().as_ptr(), pointer);
    let RasterMutation::AddLayerAsset(pixel) = second.pixel else { panic!("pixel mutation") };
    assert_eq!(pixel.asset.frames[0].rgba8, [20,220,40,255,20,220,40,255]);
    let RasterMutation::AddLayerAsset(mask) = second.mask.unwrap() else { panic!("mask mutation") };
    assert_eq!(mask.asset_id, "mask-2");
    assert_eq!(mask.asset.frames[0].rgba8, [255,255,255,255,0,0,0,255]);
    retire(pixel.asset); retire(mask.asset); retire(second.document);
}
#[test]
fn cancellation_retires_partial_record_and_source_under_grants() {
    let (document, _) = document();
    let mut work = RasterPsdRecordAssets::new(document, 0, "pixel".into(), None, 1 << 20).unwrap_or_else(|_| panic!("record"));
    for _ in 0..20 { original_effect::with_effect(grant(), 4096, &mut None, |e| work.advance(e)).unwrap(); }
    work.cancel();
    for _ in 0..10000 { if work.is_empty() { break } original_effect::with_effect(grant(), 1 << 30, &mut None, |e| work.advance(e)).unwrap(); }
    assert!(work.is_empty());
}
