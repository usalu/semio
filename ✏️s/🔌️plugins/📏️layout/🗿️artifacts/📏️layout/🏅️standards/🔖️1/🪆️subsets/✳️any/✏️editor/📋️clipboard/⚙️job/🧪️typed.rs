//! 🧪️ Shared-fixture native Clipboard receive and original ownership handoff.
use super::*;
use semio_framework_job::{default_now_us, close_original_effect_step, receive_original_receiving_work, Generation, OperationId, OriginalJobFixtureCaller, StepContext};
use semio_framework_pack_json::{ArtifactCanonicalJsonTree, JsonInputPolicy, OriginalJsonReceiving};
use semio_framework_value::{DslValue, RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, OriginalRetirementFailure, ValueError, native_decoding::{NativeReceivingEffect, NativeReceivingEffectPoll}};
use semio_s_artifact_layout_layout_clipboard_core::packet::LayoutClipboard;

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 64 * 1024, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

fn arguments(text: String) -> DslValue {
    DslValue::object([("fragment".into(), DslValue::object([
        ("schema".into(), DslValue::String("layout.clipboard.v1".into())),
        ("mediaType".into(), DslValue::object([("class".into(), DslValue::String("twoD".into())), ("form".into(), DslValue::String("design".into()))])),
        ("dslText".into(), DslValue::String(text)),
        ("sourceApp".into(), DslValue::String("layout".into())),
        ("label".into(), DslValue::String("one frame".into())),
    ]))])
}

#[test]
fn shared_packet_receives_owned_value_and_retires_originals() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let wire = format!(" \n {} \n", serde_json::to_string(&fixture["typedPacket"]).unwrap());
    let mut args = arguments(wire);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(750), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    let mut pipeline = pipeline::PastePipeline::default();
    let mut projection = None;
    for _ in 0..10000 { if caller.turn(GRANT, |cx| pipeline.step::<{ semio_framework::kernel::CLIPBOARD_TEXT_MAX_BYTES }>(&mut args, &mut projection, cx)).unwrap().unwrap() { break; } }
    let mut decoder = caller.receipted_decoder(GRANT);
    let mut receiver = None;
    for _ in 0..10000 {
        if receiver.is_some() { break; }
        caller.turn_with_decoder(GRANT, &mut decoder, |cx| {
            let demand = OriginalJsonReceiving::<LayoutClipboard>::constructor_demand();
            let mut scope = None; let mut receipt = None;
            let ran = cx.with_native_receiving_work(&mut scope, demand, |native, offered, _| {
                let input = projection.take().expect("original Paste projection");
                match OriginalJsonReceiving::admit(input, pipeline.factory().get().unwrap(), b"", |packet: &LayoutClipboard| packet as &dyn ArtifactCanonicalJsonTree, JsonInputPolicy::WellFormed, native, offered) {
                    Ok((owner, progress)) => { receiver = Some(owner); receipt = Some(progress); Ok(()) },
                    Err((error, input)) => { projection = Some(input); Err(error) },
                }
            })?;
            if ran {
                scope.expect("native source outcome").into_result()?;
                cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(), receipt.unwrap())?;
                cx.consume_fuel(1);
            }
            Ok(())
        }).unwrap();
    }
    let mut receiver = receiver.expect("typed JSON receiver admission");
    for _ in 0..100000 {
        if receiver.ready() { break; }
        caller.turn_with_decoder(GRANT, &mut decoder, |cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = receiver.demands(body)?;
            let mut scope = None; let mut turn = None;
            let ran = cx.with_native_receiving_work(&mut scope, demand, |native, offered, work| {
                let witness = native.source_witness()?;
                turn = Some(receiver.advance(native, witness, body, work, offered));
                Ok(())
            })?;
            if ran {
                scope.expect("native source outcome").into_result()?;
                match turn.expect("native receiver turn") {
                    RetainedWorkPoll::Pending { work } => cx.consume_work(work),
                    RetainedWorkPoll::Complete(turn) => {
                        let step = turn.result.map_err(|_| ValueError::invariant("Clipboard test receiving refused"))?;
                        receive_original_receiving_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(step), work: turn.work })?;
                    }
                }
            }
            Ok(())
        }).unwrap();
    }
    assert!(receiver.ready());
    let mut owned = None;
    for _ in 0..100000 {
        if owned.is_some() { break; }
        caller.turn_with_decoder(GRANT, &mut decoder, |cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = receiver.take_original_demand(body)?;
            let mut scope = None; let mut turn = None;
            let grant = cx.retained_grant();
            let Some((result, work)) = cx.with_original_effect(grant, |cx, effect| {
                cx.with_native_receiving_work(&mut scope, demand, |native, offered, _| {
                    let result = receiver.take_original(native, body, &mut effect.nested(offered));
                    turn = Some(result); Ok(())
                })
            })? else { return Ok(()) };
            if result? {
                scope.expect("native Source outcome").into_result()?;
                let result = turn.expect("native handoff");
                let (step, output) = result.result?;
                if let Some(output) = output { owned = Some(output); }
                cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(), step.progress())?;
            }
            cx.consume_fuel(u64::try_from(work).unwrap());
            Ok(())
        }).unwrap();
    }
    let (packet, factory) = owned.expect("owned typed Clipboard packet");
    assert_eq!(packet.schema, fixture["schema"].as_str().unwrap());
    assert_eq!(packet.frames.len(), 1);
    assert_eq!(packet.frames[0].id(), fixture["typedPacket"]["frames"][0]["id"].as_str().unwrap());
    receiver.begin_close();
    let mut close_frame = NativeReceivingEffect::<OriginalRetirementFailure>::default();
    let mut selected_close = None;
    for _ in 0..100000 {
        if receiver.terminal_is_empty() && !close_frame.has_pending_recovery() { break; }
        caller.turn_with_decoder(GRANT, &mut decoder, |cx| cx.with_original_retirement(|cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = match selected_close { Some(demand) => demand, None => { let demand = receiver.close_demands(body)?; selected_close = Some(demand); demand } };
            let mut scope = None; let mut child = None;
            let quote = StepContext::native_retirement_quote(demand, 4096);
            let ran = cx.with_native_retirement_receiving(&mut scope, quote, |native, _, _| {
                let result = if close_frame.has_pending_recovery() {
                    let turn = native.finish_retirement_receiving(&mut close_frame);
                    RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work }
                } else {
                    match native.receive_effect(demand, 4096, &mut close_frame, |native, effect| {
                        match native.with_original_close(|loan| Ok::<_, ValueError>(receiver.close_step(loan, effect))) {
                            Ok(RetainedWorkPoll::Complete(turn)) => turn,
                            Ok(RetainedWorkPoll::Pending { work }) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
                            Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                        }
                    }) {
                        Ok(NativeReceivingEffectPoll::Pending { work }) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
                        Ok(NativeReceivingEffectPoll::Complete(turn)) => RetainedWorkOutcome { result: turn.result.map_err(|failure| failure.receiving), work: turn.work },
                        Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                    }
                };
                child = Some(result); Ok(())
            })?;
            if ran {
                scope.expect("native retirement source").into_result()?;
                child.expect("native retirement result").result.map_err(|_| ValueError::invariant("Clipboard test close refused"))?;
                if !close_frame.has_pending_recovery() { selected_close = None; }
            }
            Ok(())
        })).unwrap();
    }
    assert!(receiver.terminal_is_empty());
    assert!(!close_frame.has_pending_recovery());
    let mut packet = Some(packet);
    let mut factory = Some(factory);
    let mut retired: Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>> = None;
    for _ in 0..10000 {
        if retired.is_some() { break; }
        caller.retirement_turn(GRANT, |cx| {
            let demand = semio_framework_value::FactoryOwnedRetirement::<LayoutClipboard>::original_admission_demands(&packet);
            close_original_effect_step(cx, demand, |effect| semio_framework_value::FactoryOwnedRetirement::<LayoutClipboard>::admit_original(&mut packet, &mut factory, &mut retired, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(packet.is_none() && factory.is_none() && retired.is_some());
    for _ in 0..100000 {
        if retired.as_ref().is_some_and(|owner| owner.terminal_is_empty()) { break; }
        caller.retirement_turn(GRANT, |cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let owner = retired.as_mut().expect("original packet owner");
            close_original_effect_step(cx, owner.next_demand(body)?, |effect| semio_framework_value::close_owner(owner.as_mut(), body, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(retired.as_ref().is_some_and(|owner| owner.terminal_is_empty()));
    for _ in 0..100000 {
        if retired.is_none() { break; }
        caller.retirement_turn(GRANT, |cx| {
            let demand = semio_framework_value::factory_ticket_demands(retired.as_ref().expect("packet retirement ticket"), 0)?;
            close_original_effect_step(cx, demand, |effect| semio_framework_value::close_factory_ticket(&mut retired, 0, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(retired.is_none());
    pipeline.begin_close();
    for _ in 0..100000 { if pipeline.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| pipeline.close_step(cx)).unwrap(); }
    assert!(pipeline.terminal_is_empty());
    caller.close_decoder(&mut decoder, GRANT);
    caller.retire(STOCK);
}
