use semio_framework_job::{close_original_effect_step, receive_original_retained_work, Generation, InteractiveStage, Operation, OperationId, OriginalTurnFailure, RevisionId, StepContext};
use semio_framework_job_headless::{HeadlessSite, ResidentNativeCaller};
use semio_framework_job_native_decode::OriginalNativeDecodePolicy;
use semio_framework_pack_json::JsonReadLimits;
use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose, OriginalJsonOutputOutcome, OriginalJsonOutputSource};
use semio_framework_value::{retirement::controlled::ControlledRetirement, retained_clone::{RetainedCloneSource, RetainedCloneSourceAdmission}, DslValue, FromValue, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, ValueError};
use semio_framework_value_dictionary::QuestionDictionary;
use semio_tendering::Tender;

fn clock() -> Option<u64> { Some(1) }
fn turn<T>(caller: &mut ResidentNativeCaller, retiring: bool, f: impl FnOnce(&mut StepContext<'_>) -> Result<T, OriginalTurnFailure>) -> T {
    let mut result = None;
    let run = |cx: &mut StepContext<'_>| { result = Some(f(cx)?); Ok(()) };
    if retiring { caller.native_retirement_turn(run).unwrap() } else { caller.turn(run).unwrap() }
    result.unwrap()
}
fn drain(caller: &mut ResidentNativeCaller, retiring: bool, source: &mut OriginalJsonOutputSource<Tender>, pending: &mut Vec<ControlledRetirement<OriginalJsonOutputOutcome>>) {
    for _ in 0..200_000 {
        let Some(close) = pending.last_mut() else { return };
        if close.terminal_is_empty() { pending.pop(); continue }
        if let Some(reply) = turn(caller, retiring, |cx| source.close_owned_step(close, cx)) {
            assert!(reply.receiving_refusal.is_none());
            reply.value.unwrap();
        }
    }
    panic!("receipt retirement did not finish");
}

#[test]
fn actual_layout_embedded_tender_borrow_receive_and_cancel() {
    let layout: serde_json::Value = serde_json::from_str(include_str!("🗑️generated/layout-en.json")).unwrap();
    let entry = layout["dataFields"]["entries"].as_array().unwrap().iter()
        .find(|e| e["questionId"] == "s.tender.tendering").unwrap();
    assert_eq!(entry["value"]["kind"], "text");
    let wire = entry["value"]["value"].as_str().unwrap();
    let expected: Tender = serde_json::from_str(wire).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 8 * 1024 * 1024, maximum_release_bytes: 8 * 1024 * 1024, maximum_depth: 128 };
    let limits = JsonReadLimits { maximum_bytes: 2 * 1024 * 1024, maximum_allocation_bytes: grant.maximum_capacity_bytes, maximum_depth: 128, maximum_items: 1_000_000 };
    for cut in [Some(0), Some(1), Some(16), Some(128), None] {
        let stock = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 128 };
        let site = HeadlessSite { site: "borrowed-tender", label: "borrowed-tender", stage: InteractiveStage::InteractiveStep, fuel_per_step: 65536, step_budget_us: 1_000_000, retained_stock: stock, lifetime_fuel: 100_000_000, lifetime_budget_us: 100_000_000 };
        let mut caller = ResidentNativeCaller::new(Operation::new(OperationId(941), RevisionId(0), Generation(1), 17), clock, site).unwrap();
        for at in 0..100 { if caller.admit_step().unwrap() { break } assert!(at < 99) }
        assert!(caller.is_ready());
        let mut source = OriginalJsonOutputSource::<Tender>::new(OriginalNativeDecodePolicy { maximum_owned_bytes: grant.maximum_capacity_bytes }, limits);
        let mut output = None;
        let mut receipts = Vec::new();
        let mut foreign_checked = false;
        let mut steps = 0;
        for at in 0..200_000 {
            if cut == Some(at) { break }
            let reply = turn(&mut caller, false, |cx| if source.ready() { source.take_step(&mut output, cx) } else { source.receive_step(wire.as_bytes(), cx) });
            steps += 1;
            if let Some(reply) = reply {
                assert!(reply.receiving_refusal.is_none());
                assert!(reply.value.is_ok());
                receipts.push(ControlledRetirement::retain(reply));
                drain(&mut caller, false, &mut source, &mut receipts);
            }
            if !foreign_checked && source.receiver().is_some() {
                let foreign = wire.as_bytes().to_vec();
                let reply = turn(&mut caller, false, |cx| source.receive_step(&foreign, cx)).unwrap();
                assert!(reply.receiving_refusal.is_none());
                assert!(reply.value.is_err());
                assert_eq!(reply.work, 0);
                assert_eq!(reply.progress, Default::default());
                receipts.push(ControlledRetirement::retain(reply));
                drain(&mut caller, false, &mut source, &mut receipts);
                foreign_checked = true;
            }
            if output.is_some() { break }
            assert!(at < 199_999, "receive did not finish");
        }
        if cut.is_none() {
            assert!(foreign_checked);
            assert_eq!(output.as_ref(), Some(&expected));
        } else {
            assert_eq!(Some(steps), cut, "cancellation must occur at the requested turn");
            assert!(output.is_none(), "cancellation must precede output transfer");
        }
        caller.cancel().unwrap();
        drain(&mut caller, true, &mut source, &mut receipts);
        if let Some(value) = output {
            let mut close = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("output retirement admission"));
            for at in 0..200_000 {
                if close.terminal_is_empty() { break }
                if let Some(reply) = turn(&mut caller, true, |cx| source.close_owned_step(&mut close, cx)) {
                    assert!(reply.receiving_refusal.is_none());
                    reply.value.unwrap();
                }
                assert!(at < 199_999, "output retirement did not finish");
            }
            assert!(close.terminal_is_empty());
        }
        for at in 0..200_000 {
            drain(&mut caller, true, &mut source, &mut receipts);
            if source.terminal_is_empty() { break }
            if let OriginalJsonOutputClose::Producer(Some(reply)) = turn(&mut caller, true, |cx| source.close_step(cx)) {
                assert!(reply.receiving_refusal.is_none());
                reply.value.unwrap();
            }
            assert!(at < 199_999, "source retirement did not finish");
        }
        assert!(receipts.is_empty());
        assert!(source.terminal_is_empty());
        for at in 0..200_000 { if caller.close_step().unwrap() { break } assert!(at < 199_999) }
        assert!(caller.terminal_is_empty());
    }
}

#[test]
fn retained_dictionary_projects_nested_tender_before_parent_release() {
    let layout: serde_json::Value = serde_json::from_str(include_str!("🗑️generated/layout-en.json")).unwrap();
    let mut dictionary: Option<QuestionDictionary> = Some(QuestionDictionary::from_value(DslValue::from(&layout["dataFields"])).unwrap());
    let index = dictionary.as_ref().unwrap().entries.iter().position(|e| e.question_id == "s.tender.tendering").unwrap();
    let original = dictionary.as_ref().unwrap().text_value(index).unwrap();
    let pointer = original.as_ptr();
    let expected: Tender = serde_json::from_str(original).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 8 << 20, maximum_release_bytes: 8 << 20, maximum_depth: 128 };
    let stock = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 128 };
    let site = HeadlessSite { site: "dictionary-tender", label: "dictionary-tender", stage: InteractiveStage::InteractiveStep, fuel_per_step: 65536, step_budget_us: 1_000_000, retained_stock: stock, lifetime_fuel: 100_000_000, lifetime_budget_us: 100_000_000 };
    let mut caller = ResidentNativeCaller::new(Operation::new(OperationId(942), RevisionId(0), Generation(1), 17), clock, site).unwrap();
    for at in 0..100 { if caller.admit_step().unwrap() { break } assert!(at < 99) }
    type Admission = RetainedCloneSourceAdmission<QuestionDictionary, QuestionDictionary>;
    let mut admission: Option<Admission> = None;
    let mut parent: Option<RetainedCloneSource<QuestionDictionary>> = None;
    for at in 0..10000 {
        if parent.is_some() && admission.is_none() { break }
        turn(&mut caller, false, |cx| {
            if admission.is_none() && parent.is_none() {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<Admission>>() + std::mem::size_of::<QuestionDictionary>(), ..Default::default() })?;
                cx.consume_fuel(1);
                admission = Some(RetainedCloneSource::admission_owned(dictionary.take().unwrap(), ()));
                return Ok(());
            }
            let owner = admission.as_mut().unwrap();
            if owner.terminal_is_empty() {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<Admission>>(), ..Default::default() })?;
                cx.consume_fuel(1);
                admission = None;
                return Ok(());
            }
            let Some((reply, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| match owner.phase() {
                "projectionStart" => owner.project_owned(effect),
                "ready" => owner.take_output(&mut parent, effect),
                _ => owner.advance(effect),
            })? else { return Ok(()) };
            receive_original_retained_work(cx, RetainedWorkOutcome { result: reply.result, work })?;
            Ok(())
        });
        assert!(at < 9999, "dictionary Source admission did not finish");
    }
    assert!(dictionary.is_none() && admission.is_none() && parent.is_some());
    let limits = JsonReadLimits { maximum_bytes: 2 << 20, maximum_allocation_bytes: grant.maximum_capacity_bytes, maximum_depth: 128, maximum_items: 1_000_000 };
    let mut child = OriginalJsonOutputSource::<Tender>::new(OriginalNativeDecodePolicy { maximum_owned_bytes: grant.maximum_capacity_bytes }, limits);
    let mut output = None;
    let mut receipts = Vec::new();
    for at in 0..200_000 {
        let reply = turn(&mut caller, false, |cx| {
            if cx.fuel_remaining() < 3 { return Ok(None) }
            cx.consume_fuel(3);
            let root = parent.as_ref().unwrap().try_borrow()?;
            let text = root.try_project(index, |d| d.text_value(index).ok_or_else(|| ValueError::invariant("dictionary text absent")))?;
            assert_eq!(text.get().as_ptr(), pointer);
            if child.ready() { child.take_step(&mut output, cx) } else { child.receive_step(text.get().as_bytes(), cx) }
        });
        if let Some(reply) = reply {
            assert!(reply.receiving_refusal.is_none());
            reply.value.as_ref().unwrap();
            receipts.push(ControlledRetirement::retain(reply));
            drain(&mut caller, false, &mut child, &mut receipts);
        }
        if output.is_some() { break }
        assert!(at < 199_999, "nested Tender did not finish");
    }
    assert_eq!(output.as_ref(), Some(&expected));
    assert_eq!(parent.as_ref().unwrap().try_borrow().unwrap().get().text_value(index).unwrap().as_ptr(), pointer);
    caller.cancel().unwrap();
    let mut close = ControlledRetirement::new(output.take().unwrap()).unwrap_or_else(|_| panic!("output retirement admission"));
    for at in 0..200_000 {
        if close.terminal_is_empty() { break }
        if let Some(reply) = turn(&mut caller, true, |cx| child.close_owned_step(&mut close, cx)) {
            assert!(reply.receiving_refusal.is_none());
            reply.value.unwrap();
        }
        assert!(at < 199_999);
    }
    for at in 0..200_000 {
        drain(&mut caller, true, &mut child, &mut receipts);
        if child.terminal_is_empty() { break }
        if let OriginalJsonOutputClose::Producer(Some(reply)) = turn(&mut caller, true, |cx| child.close_step(cx)) {
            assert!(reply.receiving_refusal.is_none()); reply.value.unwrap();
        }
        assert!(at < 199_999);
    }
    assert!(child.terminal_is_empty() && receipts.is_empty());
    assert_eq!(parent.as_ref().unwrap().try_borrow().unwrap().get().text_value(index).unwrap().as_ptr(), pointer);
    let mut root = parent.take().unwrap();
    for at in 0..200_000 {
        if root.terminal_is_empty() { break }
        turn(&mut caller, true, |cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            close_original_effect_step(cx, root.next_close_demand(body)?, |effect| root.close_step(body, effect))?;
            Ok(())
        });
        assert!(at < 199_999, "parent Source close did not finish");
    }
    assert!(root.terminal_is_empty());
    for at in 0..200_000 { if caller.close_step().unwrap() { break } assert!(at < 199_999) }
    assert!(caller.terminal_is_empty());
}
