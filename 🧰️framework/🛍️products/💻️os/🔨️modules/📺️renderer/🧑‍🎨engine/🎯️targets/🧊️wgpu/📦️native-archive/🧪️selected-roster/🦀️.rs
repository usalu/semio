use super::*;
use semio_framework_value::{RetainedCloneGrant, ValueError};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

struct Work;
impl OriginalWorkRecipient for Work {
    type Context<'turn, 'source> = () where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { None }
    fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), quote: OriginalWorkQuote<'reply>, _: u64, _: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn { quote.complete(Ok(true)) }
    fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
    fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
}
fn turn<R>(grant: RetainedCloneGrant, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> (R, u128) {
    let mut authority = OriginalWorkAuthority::new(Work);
    authority.with_loan(&mut (), |loan| {
        let mut loan = loan.reborrow(); let mut work = OriginalWork::empty(); work.recipient = Some(&mut loan);
        let (mut action, mut receipt, mut proof, mut actual) = (None, None, None, None);
        assert_eq!(work.prepare_for_action(1_000_000, &mut action).unwrap(), Some(true));
        work.issue_performed_for_action(action, &mut receipt).unwrap();
        let result = { let mut effect = RetainedAllocationEffect::new(grant, 1_000_000, &mut actual, receipt.as_mut().unwrap()); operation(&mut effect) };
        let actual = OriginalWorkSink::observed_work(receipt.as_ref().unwrap());
        work.claim_performed_for_action(action, &mut receipt).unwrap();
        if actual == 0 { work.cancel_for_action(&mut action).unwrap(); }
        else { let mut partial = None; assert!(work.settle_partial_for_action_into(action, &mut partial).unwrap()); assert_eq!(partial.take().unwrap().total(), actual); assert!(work.commit_for_action(actual, action, &mut proof).unwrap()); work.finish_for_action(&mut proof, &mut action).unwrap(); }
        (result, actual)
    }).unwrap()
}
fn grant(bytes: usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 8 } }
#[derive(Clone)]
struct Witness { expected: NativeSelectionOwner, live: Arc<AtomicBool> }
impl NativeSelectionWitness for Witness { fn is_current(&self, owner: &NativeSelectionOwner) -> bool { self.live.load(Ordering::SeqCst) && owner == &self.expected } }
fn owner() -> NativeSelectionOwner { NativeSelectionOwner { plugin:"p".into(), app:"a".into(), instance:7, window:"window".into(), window_generation:5, controller:"controller".into(), action:"import".into(), actor_uri:"actor://doc".into(), document_key:"key".into(), binding_generation:9, actor_generation:11, document:"doc".into(), operation:13, operation_generation:17, pick_sequence:"19".into() } }
fn donor(root: &Path, names: &[&str], witness: Witness, limit: u64) -> Option<NativeSelectionInput<Witness>> { Some(NativeSelectionInput { owner: owner(), witness, root: root.into(), members: names.iter().map(|name| NativeSelectedMember { path: root.join(name), name: (*name).into() }).collect(), maximum_bytes: limit }) }

#[test]
fn roster_retains_exact_owner_and_spends_only_funded_bounded_turns() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️selected-roster.json")).unwrap();
    let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join(format!("semio-roster-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root); std::fs::create_dir_all(root.join("model")).unwrap();
    let bytes = vec![42; 140_000]; std::fs::write(root.join("model/scene.obj"), &bytes).unwrap(); std::fs::write(root.join("model/surface.mtl"), b"mtl").unwrap();
    let witness = Witness { expected: owner(), live: Arc::new(AtomicBool::new(true)) };
    let mut input = donor(&root, &["model/scene.obj", "model/surface.mtl"], witness.clone(), 200_000);
    let (denied, work) = turn(grant(0), |effect| NativeSelectedRoster::admit(&mut input, effect)); assert!(denied.unwrap().is_none()); assert_eq!(work, 0); assert!(input.is_some());
    let (result, work) = turn(grant(1_000_000), |effect| NativeSelectedRoster::admit(&mut input, effect));
    let (mut roster, receipt) = result.unwrap().unwrap(); assert!(work > 0 && receipt.copied_items == 1); assert!(input.is_none()); assert_eq!(roster.owner(), &owner());
    let mut output = vec![0; 128 * 1024];
    let (blocked, work) = turn(grant(0), |effect| roster.advance(&mut output, effect)); assert!(blocked.unwrap().is_none()); assert_eq!(work, 0);
    for member in 0..2 { let (result, work) = turn(grant(1_000_000), |effect| roster.advance(&mut output, effect)); assert!(work > 0); assert_eq!(result.unwrap().unwrap().step, NativeSelectionStep::Opened { member }); }
    let (blocked, work) = turn(grant(0), |effect| roster.advance(&mut output, effect)); assert!(blocked.unwrap().is_none()); assert_eq!(work, 0);
    let mut collected = vec![Vec::new(), Vec::new()];
    while !roster.is_complete() { let (result, work) = turn(grant(1_000_000), |effect| roster.advance(&mut output, effect)); let turn = result.unwrap().unwrap(); if let NativeSelectionStep::Read { member, offset, length, .. } = turn.step { assert!(length <= fixture["maximumTurnBytes"].as_u64().unwrap() as usize); assert_eq!(offset as usize, collected[member].len()); assert_eq!(turn.progress.copied_bytes, length); assert_eq!(work, length as u128 + 1); collected[member].extend_from_slice(&output[..length]); } else { panic!("unexpected open"); } }
    assert_eq!(collected[0], bytes); assert_eq!(collected[1], b"mtl");
    let mut duplicate = donor(&root, &["model/scene.obj", "model/scene.obj"], witness.clone(), 200_000); assert!(turn(grant(1_000_000), |effect| NativeSelectedRoster::admit(&mut duplicate, effect)).0.is_err());
    for invalid in fixture["invalid"].as_array().unwrap() { let mut bad = donor(&root, &[invalid.as_str().unwrap()], witness.clone(), 200_000); assert!(turn(grant(1_000_000), |effect| NativeSelectedRoster::admit(&mut bad, effect)).0.is_err()); }
    let mut small = donor(&root, &["model/scene.obj"], witness.clone(), 100); let mut small = turn(grant(1_000_000), |effect| NativeSelectedRoster::admit(&mut small, effect)).0.unwrap().unwrap().0; assert!(matches!(turn(grant(1_000_000), |effect| small.advance(&mut output, effect)).0, Err(NativeSelectionError::TooLarge)));
    let mut wrong = donor(&root, &["model/scene.obj"], witness.clone(), 200_000); wrong.as_mut().unwrap().owner.operation_generation += 1; assert!(turn(grant(1_000_000), |effect| NativeSelectedRoster::admit(&mut wrong, effect)).0.is_err());
    let mut cancelled = donor(&root, &["model/scene.obj"], witness.clone(), 200_000); let mut cancelled = turn(grant(1_000_000), |effect| NativeSelectedRoster::admit(&mut cancelled, effect)).0.unwrap().unwrap().0;
    witness.live.store(false, Ordering::SeqCst); assert!(matches!(turn(grant(1_000_000), |effect| cancelled.advance(&mut output, effect)).0, Err(NativeSelectionError::Cancelled)));
    let _ = std::fs::remove_dir_all(root);
}
