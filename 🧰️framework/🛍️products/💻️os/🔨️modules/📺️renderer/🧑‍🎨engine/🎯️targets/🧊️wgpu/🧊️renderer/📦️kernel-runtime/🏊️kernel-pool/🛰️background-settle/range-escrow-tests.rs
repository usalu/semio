use super::*;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll, ValueError};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalSourceTurnIssuer, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink};
use semio_framework::kernel::{CommandIngressStatus, RequestId};

struct Work(Option<OriginalSourceTurnIdentity>);
impl OriginalWorkRecipient for Work {
    type Context<'turn, 'source> = () where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { self.0 }
    fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), quote: OriginalWorkQuote<'reply>, _: u64, _: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn { quote.complete(Ok(true)) }
    fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
    fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
}
fn turn<R>(grant: RetainedCloneGrant, source: Option<OriginalSourceTurnIdentity>, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    let mut authority = OriginalWorkAuthority::new(Work(source));
    authority.with_loan(&mut (), |loan| {
        let mut loan = loan.reborrow(); let mut work = OriginalWork::empty(); work.recipient = Some(&mut loan);
        let (mut action, mut receipt, mut proof, mut actual) = (None, None, None, None);
        assert_eq!(work.prepare_for_action(1_000_000, &mut action).unwrap(), Some(true));
        work.issue_performed_for_action(action, &mut receipt).unwrap();
        let result = { let mut effect = RetainedAllocationEffect::new(grant, 1_000_000, &mut actual, receipt.as_mut().unwrap()); f(&mut effect) };
        let observed = OriginalWorkSink::observed_work(receipt.as_ref().unwrap());
        work.claim_performed_for_action(action, &mut receipt).unwrap();
        if observed == 0 { work.cancel_for_action(&mut action).unwrap(); } else { let mut partial = None; assert!(work.settle_partial_for_action_into(action, &mut partial).unwrap()); assert_eq!(partial.take().unwrap().total(), observed); assert!(work.commit_for_action(observed, action, &mut proof).unwrap()); work.finish_for_action(&mut proof, &mut action).unwrap(); }
        result
    }).unwrap()
}
fn grant(bytes: usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 64 } }
fn outcome(offset: u64, length: u32, duplicate: bool) -> ExchangeOutcome {
    let range = || Effect::CurrentByteRange { req: RequestId(7), operation: 9, generation: 3, revision: [1; 32], url: format!("semio-blob:{}:65536b", "ab".repeat(32)), offset, length };
    let mut effects = vec![range(), Effect::BlobLoad { req: RequestId(8), hash: "kept".into() }];
    if duplicate { effects.push(range()); }
    ExchangeOutcome { frames: Vec::new(), surfaces: Default::default(), effects, command_ingress: CommandIngressStatus::Idle, typed_results: Vec::new() }
}
#[test]
fn escrow_moves_only_a_funded_valid_original_and_retires_it() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("range-escrow.json")).unwrap();
    for row in rows {
        let offset = row["offset"].as_u64().unwrap_or_else(|| row["offset"].as_str().unwrap().parse().unwrap());
        let issuer = OriginalSourceTurnIssuer::new();
        let source_turn = issuer.issue().unwrap();
        let mut source = outcome(offset, row["length"].as_u64().unwrap() as u32, row["duplicate"].as_bool().unwrap());
        let original = source.effects.clone();
        let mut output = None;
        let wrong_turn = issuer.issue().unwrap();
        let refused_source = turn(grant(4 * 1024 * 1024), Some(wrong_turn.identity()), |effect| RangeEscrow::admit_into(7, &mut source, 0, source_turn.witness(), &mut output, effect));
        assert!(refused_source.is_err());
        assert_eq!(source.effects, original);
        let refused = turn(grant(0), Some(source_turn.identity()), |effect| RangeEscrow::admit_into(7, &mut source, 0, source_turn.witness(), &mut output, effect));
        assert_eq!(refused.unwrap().progress(), Default::default());
        assert!(output.is_none());
        assert_eq!(source.effects, original);
        let accepted = turn(grant(4 * 1024 * 1024), Some(source_turn.identity()), |effect| RangeEscrow::admit_into(7, &mut source, 0, source_turn.witness(), &mut output, effect));
        if !row["expected"].as_bool().unwrap() { assert!(accepted.is_err()); assert_eq!(source.effects, original); continue; }
        assert!(accepted.is_ok());
        let mut held = output.take().unwrap();
        assert_eq!(held.instance(), 7);
        assert_eq!(held.effect(), Some(&original[0]));
        assert_eq!(source.effects, original[1..]);
        let wrong_close = turn(grant(4 * 1024 * 1024), Some(wrong_turn.identity()), |effect| held.retire_step(4096, wrong_turn.witness(), effect));
        assert!(matches!(wrong_close, RetainedWorkPoll::Complete(outcome) if outcome.result.is_err()));
        assert_eq!(held.effect(), Some(&original[0]));
        let _ = turn(grant(0), Some(source_turn.identity()), |effect| held.retire_step(4096, source_turn.witness(), effect));
        assert_eq!(held.effect(), Some(&original[0]));
        for _ in 0..1000 {
            if held.is_retired() { break; }
            let step = turn(grant(4 * 1024 * 1024), Some(source_turn.identity()), |effect| held.retire_step(4096, source_turn.witness(), effect));
            match step { RetainedWorkPoll::Complete(outcome) => { let _ = outcome.result.unwrap(); }, RetainedWorkPoll::Pending { .. } => {} }
        }
        assert!(held.is_retired());
    }
}
