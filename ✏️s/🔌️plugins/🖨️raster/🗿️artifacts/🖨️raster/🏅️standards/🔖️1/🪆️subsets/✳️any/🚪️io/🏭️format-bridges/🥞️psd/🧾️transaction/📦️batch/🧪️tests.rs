//! 🧪️ Fixture ordering, private handoff and bounded cancellation.
use super::*;
use super::super::super::{RasterPsdEditableAdmission, RasterPsdEditableLimits, RasterPsdSource, RasterPsdSourceWork};
use semio_framework_value::{retained_clone::{RetainedCloneClose, RetainedCloneGrant}, RetainedWorkPoll};
#[path = "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 16 } }
fn retire<T: RetireOwned>(value: T) {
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
    let pointer = bytes.as_ptr(); let mut source = RasterPsdSourceWork::new(bytes, 4096);
    for _ in 0..128 { if source.layer_count().is_some() { break } original_effect::with_effect(grant(), 4096, &mut None, |e| source.advance(e)).unwrap(); }
    let (result, _) = original_effect::with_effect(grant(), 1, &mut None, |e| source.take(e)).unwrap().unwrap(); retire(source);
    let RasterPsdSource::Editable { source, records } = result else { panic!("layered fixture") };
    let limits = RasterPsdEditableLimits { metadata_bytes: 1 << 20, decoded_bytes: 1 << 20, depth: 32, name_units: 256 };
    let mut admission = RasterPsdEditableAdmission::new(source, records, limits).unwrap_or_else(|_| panic!("source"));
    for _ in 0..3000 { if admission.progress().done { break } original_effect::with_effect(grant(), 4096, &mut None, |e| admission.advance(e)).unwrap(); }
    let (document, _) = original_effect::with_effect(grant(), 4096, &mut None, |e| admission.take_result(e)).unwrap().unwrap(); retire(admission);
    (document, pointer)
}
fn turn(batch: &mut RasterPsdMutationBatch) {
    match batch.identity_request() {
        Some(RasterPsdIdentityRequest::Assets { ordinal, mask }) => {
            let image = format!("asset-{ordinal}"); let mask_id = mask.then(|| format!("mask-{ordinal}"));
            let mut identity = Some(RasterPsdAssetIdentity { asset: image.clone(), image, mask_asset: mask_id.clone(), mask_image: mask_id });
            original_effect::with_effect(grant(), 4096, &mut None, |e| batch.supply_assets(&mut identity, e)).unwrap(); assert!(identity.is_none());
        }
        Some(RasterPsdIdentityRequest::Layer { ordinal, parent, .. }) => {
            let parent = parent.map(|ordinal| (ordinal, batch.requested_parent_id().expect("parent").to_owned()));
            let mut identity = Some(RasterPsdLayerIdentity { id: format!("layer-{ordinal}"), parent });
            original_effect::with_effect(grant(), 4096, &mut None, |e| batch.supply_layer(&mut identity, e)).unwrap(); assert!(identity.is_none());
        }
        None => { original_effect::with_effect(grant(), 4096, &mut None, |e| batch.advance(e)).unwrap(); }
    }
}
#[test]
fn private_batch_orders_native_assets_and_layers() {
    for with_canvas in [false, true] {
    let (document, pointer) = document();
    let base_visible = document.event(0).unwrap().visible();
    let masked_visible = document.event(2).unwrap().visible();
    let mask_enabled = !document.event(2).unwrap().mask().unwrap().disabled;
    let canvas = RasterCanvas::centered(2, 1);
    let intent = with_canvas.then(|| RasterMutation::ChangeCanvas(semio_s_artifact_raster_raster_mutations::ChangeCanvas { expected: RasterCanvas::centered(1, 1), canvas }));
    let mut batch = RasterPsdMutationBatch::new(document, canvas, 0, 1 << 20, intent).unwrap_or_else(|_| panic!("batch"));
    for _ in 0..30000 {
        if batch.is_ready() { break }
        assert!(matches!(original_effect::with_effect(grant(), 1, &mut None, |e| batch.take_result(e)), Err(RasterPsdMutationBatchError::Incomplete)));
        if !batch.source_bytes().is_empty() { assert_eq!(batch.source_bytes().as_ptr(), pointer) }
        turn(&mut batch);
    }
    assert!(batch.is_ready());
    let (mutations, _) = original_effect::with_effect(grant(), 1, &mut None, |e| batch.take_result(e)).unwrap().unwrap();
    let order: Vec<String> = mutations.iter().map(|mutation| match mutation {
        RasterMutation::ChangeCanvas(_) => "canvas".to_owned(),
        RasterMutation::AddLayerAsset(row) => if row.asset_id.starts_with("mask-") { format!("mask:{}", &row.asset_id[5..]) } else { format!("asset:{}", &row.asset_id[6..]) },
        RasterMutation::CreateLayer(row) => match row.layer.as_ref() {
            RasterLayerNode::Group { id, name, .. } => { assert_eq!(name, "Acceptance group"); format!("group:{}", &id[6..]) },
            RasterLayerNode::Pixel { id, name, visible, mask, .. } => { if id == "layer-2" { assert_eq!(name, "Acceptance masked"); assert_eq!(mask.as_ref().unwrap().enabled, mask_enabled); assert_eq!(*visible, masked_visible); assert_eq!(row.parent_id.as_deref(), Some("layer-3")); } else { assert_eq!(name, "Acceptance base"); assert_eq!(*visible, base_visible); } format!("pixel:{}", &id[6..]) },
            _ => panic!("unexpected layer"),
        },
        _ => panic!("unexpected mutation"),
    }).collect();
    assert_eq!(order.join("|"), include_str!("🔣️order.txt").lines().nth(if with_canvas { 0 } else { 1 }).unwrap());
    retire(mutations);
    }
}
#[test]
fn cancellation_retires_partial_batch_without_handoff() {
    let (document, _) = document();
    let mut batch = RasterPsdMutationBatch::new(document, RasterCanvas::centered(2, 1), 0, 1 << 20, None).unwrap_or_else(|_| panic!("batch"));
    for _ in 0..40 { turn(&mut batch) }
    batch.cancel();
    for _ in 0..30000 { if batch.is_empty() { break } original_effect::with_effect(grant(), 1 << 30, &mut None, |e| batch.advance(e)).unwrap(); }
    assert!(batch.is_empty());
}

#[test]
fn short_identity_grant_keeps_input_and_batch_private() {
    let (document, _) = document();
    let mut batch = RasterPsdMutationBatch::new(document, RasterCanvas::centered(2, 1), 0, 1 << 20, None).unwrap_or_else(|_| panic!("batch"));
    for _ in 0..100 { if batch.identity_request().is_some() { break } original_effect::with_effect(grant(), 4096, &mut None, |e| batch.advance(e)).unwrap(); }
    assert!(matches!(batch.identity_request(), Some(RasterPsdIdentityRequest::Assets { ordinal: 0, mask: false })));
    let mut identity = Some(RasterPsdAssetIdentity { asset: "asset".into(), image: "asset".into(), mask_asset: None, mask_image: None });
    let zero = RetainedCloneGrant { maximum_items: 0, ..grant() };
    let before = batch.progress();
    assert_eq!(original_effect::with_effect(zero, 4096, &mut None, |e| batch.supply_assets(&mut identity, e)).unwrap(), RetainedCloneProgress::default());
    assert!(identity.is_some()); assert_eq!(batch.progress(), before); retire(identity.take().unwrap());
    batch.cancel();
    for _ in 0..30000 { if batch.is_empty() { break } original_effect::with_effect(grant(), 1 << 30, &mut None, |e| batch.advance(e)).unwrap(); }
    assert!(batch.is_empty());
}

#[test]
fn cancellation_retires_drafts_at_each_assembly_boundary() {
    for target in [Phase::PushPixel, Phase::Build, Phase::Clean] {
        let (document, _) = document();
        let mut batch = RasterPsdMutationBatch::new(document, RasterCanvas::centered(2, 1), 0, 1 << 20, None).unwrap_or_else(|_| panic!("batch"));
        for _ in 0..30000 { if batch.phase == target { break } turn(&mut batch) }
        assert!(batch.phase == target);
        batch.cancel();
        for _ in 0..30000 { if batch.is_empty() { break } original_effect::with_effect(grant(), 1 << 30, &mut None, |e| batch.advance(e)).unwrap(); }
        assert!(batch.is_empty());
    }
}
