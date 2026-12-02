//! 🧪️ Bounded opt-in original Model Pack receiving measurement.
use super::schema::snapshot::SemioModelSnapshot;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand};
use store::{os_store::OriginalSnapshotRecordReceiving, PackLimits};
use pack::snapshot::ArtifactPack;

#[test]
fn original_model_owned_receiver_admits_and_pays_a_bounded_prefix_step() {
    type Receiver = OriginalSnapshotRecordReceiving<SemioModelSnapshot>;
    let source = SemioModelSnapshot::default().encode_pack();
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let stock = RetainedCloneGrant { maximum_items: 1 << 32, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(7), stock, || Some(1), u64::MAX, 1_000_000);
    caller.retain_dispatch().unwrap();
    let mut decoder = caller.admitted_decoder();
    let mut owner = None;
    caller.turn_with_decoder(grant, &mut decoder, |cx| {
        let floor = RetirementDemand { copy_bytes: std::mem::size_of::<Receiver>(), depth: 1, ..Default::default() };
        let mut scope = None;
        let mut progress = RetainedCloneProgress::default();
        assert!(cx.with_native_receiving_work(&mut scope, floor, |native, offered, _| {
            let (receiver, receipt) = Receiver::admit(&source, "stdio.semio.model", PackLimits::default(), native, offered)?.expect("funded Model receiver");
            owner = Some(receiver); progress = receipt; Ok(())
        })?);
        let scope = scope.expect("original receiving scope");
        assert!(scope.source_refusal.is_none() && scope.call.is_ok());
        let issued = cx.receiving_issued_grant().expect("original receiving grant");
        cx.consume_receiving_retained(issued, progress)?;
        assert!(progress.fits(grant));
        Ok(())
    }).unwrap();
    let mut owner = owner.expect("Model receiver admitted");
    let demand = owner.demands(&source, grant.maximum_copy_bytes).unwrap();
    let progress = caller.turn_with_decoder(grant, &mut decoder, |cx| {
        let mut scope = None;
        let mut progress = RetainedCloneProgress::default();
        let Some((result, _)) = cx.with_original_effect(grant, |cx, effect| {
            cx.with_native_receiving_work(&mut scope, demand, |native, offered, _| {
                let turn = owner.step(&source, native, grant.maximum_copy_bytes, &mut effect.nested(offered));
                progress = turn.result.map_err(|_| semio_framework_value::ValueError::invariant("Model receiving prefix refused"))?;
                Ok(())
            })
        })? else { panic!("original effect withheld") };
        assert!(result?);
        let scope = scope.expect("original receiving scope");
        assert!(scope.source_refusal.is_none() && scope.call.is_ok());
        let issued = cx.receiving_issued_grant().expect("original receiving grant");
        cx.consume_receiving_retained(issued, progress)?;
        Ok(progress)
    }).unwrap();
    assert!(progress.fits(grant));
    assert!(progress.copied_items > 0);
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.close_demands(grant.maximum_copy_bytes).unwrap();
        caller.turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.close_poll(grant.maximum_copy_bytes, effect)))).unwrap();
    }
    assert!(owner.terminal_is_empty());
    for _ in 0..100_000 {
        if decoder.terminal_is_empty() { break; }
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| { decoder.close_on_source(cx)?; Ok(()) })).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    caller.retire(grant);
}
