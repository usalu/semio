//! 🧪️ Native original Post custody for a private numeric exchange.

#[path = "🦀️.rs"]
mod journal;

use journal::{Sheet, element, leaf, turn, source_bank::Bank};
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, native_decoding::{NativeDecodeControl, NativeDecodeRetirementRecipient, NativeReceivingEffect, NativeReceivingEffectPoll, NativeReceivingEffectState, OriginalConstructionPostProof}, retained_clone::{OriginalEffectAuthority, OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceTurnIdentity}};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_stdio_xml_snapshot_document::snapshot::XmlNode;
use semio_s_artifact_stdio_xlsx_base_numeric_batch::{NumericTextLocation, NumericTextSwap, receipt::NumericTextActionReceipt};

enum Action<'a> { Apply, Settle(&'a OriginalConstructionPostProof<'a>) }
struct Call<'a> {
    source_turn: Option<OriginalSourceTurnIdentity>,
    receipt: &'a mut NumericTextActionReceipt,
    swap: &'a mut NumericTextSwap,
    original: RetainedCloneRef<'a, Sheet>,
    source: RetainedCloneRef<'a, XmlNode>,
    post: &'a mut Sheet,
    recorded: &'a mut Option<RetainedCloneProgress>,
    action: Action<'a>,
}
struct Producer;
impl Producer {
    fn forward<'reply>(call: &mut Call<'_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if let Some(progress) = *call.recorded {
            if !recover { return Err(ValueError::invariant("numeric receipt reply already recorded")); }
            return Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress))));
        }
        let result = match &call.action {
            Action::Apply => call.receipt.apply(call.swap, true, call.original, call.source, call.post, effect).result,
            Action::Settle(proof) => call.receipt.settle(call.swap, call.original, call.source, call.post, proof, effect).result,
        };
        match result {
            Ok(None) => Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),
            Ok(Some(progress)) => { *call.recorded = Some(progress); Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress)))) },
            Err(error) => Ok(reply.complete(Err(error.into()))),
        }
    }
}
impl OriginalEffectProducer for Producer {
    type Output = RetainedCloneStep;
    type Failure = OriginalRetirementFailure;
    type Context<'turn, 'source> = Call<'turn> where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &Self::Context<'turn, 'source>) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, call: &Self::Context<'turn, 'source>) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { call.source_turn }
    fn receive<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, false) }
    fn recover<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, true) }
}

#[test]
fn action_receipt_requires_the_matching_original_post_before_rollback() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("receipts.json")).unwrap();
    assert_eq!(fixture["cases"].as_array().unwrap().len(), 6);
    let root = element("worksheet", vec![element("sheetData", vec![element("row", vec![element("c", vec![element("v", vec![XmlNode::Text { text: "1.00".into() }])])])])]);
    let original = FixtureSource::from_owner(Sheet { root: root.clone() });
    let mut post = Sheet { root };
    let source = original.borrow().project(0, |sheet| leaf(&sheet.root, [0; 5]));
    let location = NumericTextLocation { part: 0, path: [0; 5] };
    let stock = serde_json::json!({"items": 1000000, "copyBytes": 1 << 26, "capacityBytes": 1 << 26, "releaseBytes": 1 << 26, "depth": 128, "fuel": 1 << 24});
    let mut bank = Bank::from_stock(&stock, false);
    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let mut staged = Some("2.00".to_string());
    let mut swap = None;
    turn(&mut bank, &mut native, NumericTextSwap::receive_demand(), NumericTextSwap::receive_work_demand(source).unwrap(), |effect| NumericTextSwap::receive(original.borrow(), source, &mut post, location, &mut staged, &mut swap, effect).result.map(Option::unwrap_or_default));
    let mut receipt = NumericTextActionReceipt::default();
    let mut producer = OriginalEffectAuthority::new(Producer);
    let mut frame = NativeReceivingEffect::<OriginalRetirementFailure>::default();
    let mut recorded = None;
    for _ in 0..10_000 {
        let state = bank.run(&mut native, |control| control.receive_original_effect_preserving_receipt_with(NumericTextActionReceipt::application_demand(), 16, &mut frame, &mut producer, |_, effect, producer, action, _| {
            producer.drive(&mut Call { source_turn: effect.work_source_turn(), receipt: &mut receipt, swap: swap.as_mut().unwrap(), original: original.borrow(), source, post: &mut post, recorded: &mut recorded, action: Action::Apply }, effect, action)
        })).unwrap();
        if matches!(state, NativeReceivingEffectState::Ready { .. }) { break; }
    }
    assert!(receipt.pending());
    let binding = frame.settled_receipt_binding().expect("original Post must remain resident");
    let mut ack = NativeReceivingEffect::<OriginalRetirementFailure>::default();
    let mut acknowledgement = None;
    for _ in 0..10_000 {
        let poll = bank.run(&mut native, |control| control.receive_settled_receipt_effect(&frame, binding, NumericTextActionReceipt::settle_demand(), 16, &mut ack, &mut producer, |_, effect, producer, action, proof| {
            producer.drive(&mut Call { source_turn: effect.work_source_turn(), receipt: &mut receipt, swap: swap.as_mut().unwrap(), original: original.borrow(), source, post: &mut post, recorded: &mut acknowledgement, action: Action::Settle(proof) }, effect, action)
        })).unwrap();
        if let NativeReceivingEffectPoll::Complete(done) = poll { done.result.unwrap(); break; }
    }
    assert!(!receipt.pending() && acknowledgement.is_some());
    let mut witness = None;
    let demand = NumericTextActionReceipt::accepted_action_demand();
    let short = turn(&mut bank, &mut native, demand, 14, |effect| receipt.accepted_action_into(swap.as_ref().unwrap(), original.borrow(), source, &mut post, &mut witness, effect).result.map(Option::unwrap_or_default));
    assert_eq!(short, RetainedCloneProgress::default());
    assert!(witness.is_none());
    turn(&mut bank, &mut native, demand, 15, |effect| receipt.accepted_action_into(swap.as_ref().unwrap(), original.borrow(), source, &mut post, &mut witness, effect).result.map(Option::unwrap_or_default));
    assert!(witness.is_some());
    bank.run(&mut native, |control| frame.prepare_settled_receipt_transfer(control, binding)).unwrap();
    let mut transferred = None;
    let mut transfer = NativeReceivingEffect::<ValueError>::default();
    for _ in 0..10_000 {
        let demand = transfer.pending_demand().unwrap_or_else(|| frame.transfer_demand().unwrap());
        let poll = bank.run(&mut native, |control| control.receive_effect(demand, 1, &mut transfer, |_, effect| {
            let before = effect.performed_work();
            let mut answer = None;
            let result = (|| { drop(frame.transfer_into(&mut transferred, effect, OriginalEffectReply::borrow(&mut answer)?)?); answer.ok_or_else(|| ValueError::invariant("numeric receipt transfer pending"))? })();
            RetainedWorkOutcome { result, work: effect.performed_work() - before }
        })).unwrap();
        if let NativeReceivingEffectPoll::Complete(done) = poll { done.result.unwrap(); break; }
    }
    assert!(transferred.is_some());
    turn(&mut bank, &mut native, NumericTextSwap::swap_demand(), 15, |effect| swap.as_mut().unwrap().set_applied(false, original.borrow(), source, &mut post, effect).result.map(Option::unwrap_or_default));
    turn(&mut bank, &mut native, NumericTextSwap::receive_demand(), 15, |effect| NumericTextSwap::handback(&mut swap, original.borrow(), source, &mut post, &mut staged, effect).result.map(Option::unwrap_or_default));
    assert_eq!(leaf(&post.root, [0; 5]), source.get());
    assert!(producer.into_producer().is_ok());
}
