//! 🧪️ The original Pack receiver reads and retires under the mounted native Source.

use super::*;
use crate::schema::snapshot::demo_brep_snapshot;
use pack::snapshot::ArtifactPack;
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::retirement::controlled::ControlledRetirement;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 128,
    }
}

static TEST_CLOCK:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
static TEST_CLOCK_LOCK:std::sync::Mutex<()>=std::sync::Mutex::new(());
fn test_clock()->Option<u64>{Some(TEST_CLOCK.load(std::sync::atomic::Ordering::SeqCst))}
fn original_brep_case(label: &str, deadline_cut: Option<bool>) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let expected = demo_brep_snapshot();
    let original = expected.encode_pack();
    let relocated = original.clone();
    let pack_limit = fixture["packLimit"].as_u64().unwrap();
    let maximum_turn_work = fixture["maximumTurnWork"].as_u64().unwrap();
    let turn_limit = fixture["turnLimit"].as_u64().unwrap();
    let offered = grant();
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..offered };

    let case = fixture["cases"].as_array().unwrap().iter()
        .find(|case| case["label"] == label).expect("declared original BRep case");
    let expire = deadline_cut.is_some();
    let _clock_guard = expire.then(|| TEST_CLOCK_LOCK.lock().unwrap());
    if expire { TEST_CLOCK.store(0,std::sync::atomic::Ordering::SeqCst); }
    let clock:fn()->Option<u64>=if expire{test_clock}else{semio_framework_job::default_now_us};
    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(921), Generation(1), offered, clock, u64::MAX, 1 << 24,
    );
    let mut decoder = OriginalJobDecodeOwner::empty();
    for _ in 0..16 {
        if caller.turn(offered, |cx| Ok(decoder.admit_step(cx)?)).unwrap() { break; }
    }
    assert!(decoder.source_loan_admitted());
    let mut admission = OriginalConstructionAdmission::default();
    let mut receiver = None;
    let mut limits = pack::PackLimits::default();
    limits.max_file_len = pack_limit;
    limits.max_segment_len = pack_limit;
    limits.max_items = 4096;
    limits.max_symbols = 4096;
    caller.turn_with_decoder(denied, &mut decoder, |cx| {
        assert!(!OriginalBrepReceiving::admit(&original, limits.clone(), &mut admission, &mut receiver, cx)?);
        Ok(())
    }).unwrap();
    assert!(receiver.is_none());

    let mut admitted = false;
    for _ in 0..32 {
        admitted = caller.turn_with_decoder(offered, &mut decoder, |cx| {
            OriginalBrepReceiving::admit(&original, limits.clone(), &mut admission, &mut receiver, cx)
        }).unwrap();
        if admitted { break; }
    }
    assert!(admitted && admission.terminal_is_empty());
    let mut receiver = receiver.unwrap();
    assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.advance(&relocated, cx)).is_err());

    let mut foreign = OriginalJobFixtureCaller::admit(
        OperationId(921), Generation(1), offered, semio_framework_job::default_now_us, u64::MAX, 1 << 24,
    );
    assert!(foreign.turn(offered, |cx| receiver.advance(&original, cx)).is_err());
    foreign.retire(offered);

    let cancel_after = case["cancelAfter"].as_u64();
    let mut expired=false;
    for step in 0..cancel_after.unwrap_or(turn_limit) {
        if receiver.is_ready() { break; }
        if expire&&!expired&&(receiver.receiver.assembling_record()==deadline_cut.unwrap()){
            let record_cut=deadline_cut.unwrap();
            let cut=&fixture[if record_cut{"recordDeadlineCut"}else{"deadlineCut"}];
            let deadline=cut["deadlineUs"].as_u64().unwrap();
            let expired_at=cut["expiredUs"].as_u64().unwrap();
            let maximum=cut["maximumPrefixItems"].as_u64().unwrap() as usize;
            let checkpoint=cut["checkpoint"].as_u64().unwrap_or(1) as usize;
            let mut observed=0usize;
            let before=caller.cumulative_receipt();
            let progress=semio_framework_job::testkit::with_native_decode_progress(Box::new(move |_|{
                observed+=1;
                if observed>=checkpoint { TEST_CLOCK.store(expired_at,std::sync::atomic::Ordering::SeqCst); }
            }),||caller.turn_with_decoder(offered,&mut decoder,|cx|{
                cx.with_original_work_loan(maximum_turn_work,deadline,|cx|receiver.advance(&original,cx))
            }).unwrap());
            let after=caller.cumulative_receipt();
            if TEST_CLOCK.load(std::sync::atomic::Ordering::SeqCst)==0 { continue; }
            assert_eq!(TEST_CLOCK.load(std::sync::atomic::Ordering::SeqCst),expired_at);
            if record_cut { assert!(receiver.receiver.record_checkpoint_refused_before_action()); }
            assert!((1..=maximum).contains(&progress.copied_items));
            assert!(after.copied_items-before.copied_items>=progress.copied_items);
            assert!(after.copied_bytes-before.copied_bytes>=progress.copied_bytes);
            assert!(after.retained_capacity_bytes-before.retained_capacity_bytes>=progress.retained_capacity_bytes);
            expired=true;
            continue;
        }
        caller.turn_with_decoder(offered, &mut decoder, |cx| {
            cx.with_original_work_loan(maximum_turn_work, cx.deadline_us(), |cx| receiver.advance(&original, cx))
        }).unwrap_or_else(|_| panic!("native Pack decode failed at turn {step}"));
    }
    assert!(!expire||expired);
    let mut output = None;
    if cancel_after.is_none() {
        assert_eq!(case["expected"], "complete");
        assert!(receiver.is_ready());
        assert!(!caller.turn_with_decoder(denied, &mut decoder, |cx| receiver.take(&mut output, cx)).unwrap());
        assert!(output.is_none());
        assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.take(&mut output, cx)).unwrap());
        assert_eq!(output.as_ref(), Some(&expected));
        let mut duplicate_output = None;
        assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.take(&mut duplicate_output, cx)).is_err());
        assert!(duplicate_output.is_none());
    } else {
        assert_eq!(case["expected"], "closed");
        assert!(!receiver.is_ready());
        caller.cancel().cancel_now();
    }
    for _ in 0..turn_limit {
        if receiver.terminal_is_empty() { break; }
        caller.retirement_turn_with_decoder(offered, &mut decoder, |cx| receiver.close_step(cx).map(|_| ())).unwrap();
    }
    assert!(receiver.terminal_is_empty());
    if let Some(snapshot) = output.take() {
        let mut retirement = ControlledRetirement::retain(snapshot);
        for _ in 0..turn_limit {
            if retirement.terminal_is_empty() { break; }
            caller.retirement_turn_with_decoder(offered, &mut decoder, |cx| {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = retirement.next_demand(body)?;
                close_original_effect_step(cx, demand, |effect| retirement.step(body, effect)).map(|_| ())
            }).unwrap();
        }
        assert!(retirement.terminal_is_empty());
    }
    for _ in 0..turn_limit {
        if decoder.terminal_is_empty() { break; }
        caller.retirement_turn(offered, |cx| decoder.close_on_source(cx).map(|_| ())).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    caller.retire(offered);
}

#[test]
fn original_brep_keeps_its_source_through_admission_decode() {
    original_brep_case("same-source",None);
}

#[test]
fn original_brep_cancellation_closes_partial_record_on_its_source() {
    original_brep_case("cancel-partial",None);
}

#[test]
fn original_brep_resumes_after_typed_deadline(){original_brep_case("same-source",Some(false));}

#[test]
fn original_brep_resumes_after_record_checkpoint_deadline(){original_brep_case("same-source",Some(true));}

#[test]
fn record_deadline_yield_preserves_other_refusals(){
    use semio_framework_job::NativeReadinessInterruption::{Cancelled,Deadline};
    use semio_framework_value::ValueRefusalKind::{Canceled,InvalidValue};
    let progress=RetainedCloneProgress{copied_items:1,copied_bytes:7,..Default::default()};
    let make=||{let mut failure=OriginalReceivingPrimary::from(ValueError::literal(Canceled,"checkpoint"));failure.progress=progress;failure};
    for (before,reason) in [(false,Some(Deadline)),(true,Some(Cancelled)),(true,None)] {
        let mut failure=make();
        assert_eq!(record_deadline_progress(&mut failure,before,reason),None);
        assert_eq!(failure.refusal_kind(),Some(Canceled));assert_eq!(failure.progress,progress);
    }
    let mut failure=make();failure.quote_refusal=Some(ValueError::literal(InvalidValue,"quote"));
    assert_eq!(record_deadline_progress(&mut failure,true,Some(Deadline)),None);
    assert!(failure.primary.is_some()&&failure.quote_refusal.is_some());assert_eq!(failure.progress,progress);
    let mut failure=OriginalReceivingPrimary::from(ValueError::literal(InvalidValue,"creation"));
    assert_eq!(record_deadline_progress(&mut failure,true,Some(Deadline)),None);assert_eq!(failure.refusal_kind(),Some(InvalidValue));
    let mut failure=make();assert_eq!(record_deadline_progress(&mut failure,true,Some(Deadline)),Some(progress));assert!(failure.is_empty());
}
