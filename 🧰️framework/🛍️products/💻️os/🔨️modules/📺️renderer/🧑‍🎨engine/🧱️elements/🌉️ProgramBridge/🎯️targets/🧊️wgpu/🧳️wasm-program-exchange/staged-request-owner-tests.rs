//! 🧪️ Consecutive Source turns compose the real request cursor and paid handoff.
use super::*;
use semio_framework_value::{DslValue, FromValue, RetainedCloneGrant, ToValue};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalSourceTurnIssuer, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink};

struct Work(OriginalSourceTurnIdentity);
impl OriginalWorkRecipient for Work {
    type Context<'turn, 'source> = ();
    fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { Some(self.0) }
    fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), quote: OriginalWorkQuote<'reply>, _: u64, _: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn { quote.complete(Ok(true)) }
    fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
    fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.pending() }
}
fn turn<R>(identity: OriginalSourceTurnIdentity, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 8_388_608, maximum_capacity_bytes: 8_388_608, maximum_release_bytes: 8_388_608, maximum_depth: 64 };
    turn_with(identity, grant, f)
}
fn turn_with<R>(identity: OriginalSourceTurnIdentity, grant: RetainedCloneGrant, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    turn_with_limit(identity, grant, 1_000_000, f)
}
fn turn_with_limit<R>(identity: OriginalSourceTurnIdentity, grant: RetainedCloneGrant, work_limit: u64, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    let mut authority = OriginalWorkAuthority::new(Work(identity));
    authority.with_loan(&mut (), |loan| {
        let mut loan = loan.reborrow(); let mut work = OriginalWork::empty(); work.recipient = Some(&mut loan);
        let (mut action, mut receipt, mut proof, mut actual) = (None, None, None, None);
        assert_eq!(work.prepare_for_action(work_limit, &mut action).unwrap(), Some(true));
        work.issue_performed_for_action(action, &mut receipt).unwrap();
        let result = { let mut effect = RetainedAllocationEffect::new(grant, work_limit, &mut actual, receipt.as_mut().unwrap()); f(&mut effect) };
        let observed = OriginalWorkSink::observed_work(receipt.as_ref().unwrap());
        work.claim_performed_for_action(action, &mut receipt).unwrap();
        if observed == 0 { work.cancel_for_action(&mut action).unwrap(); } else {
            let mut partial = None; assert!(work.settle_partial_for_action_into(action, &mut partial).unwrap());
            assert_eq!(partial.take().unwrap().total(), observed);
            assert!(work.commit_for_action(observed, action, &mut proof).unwrap());
            work.finish_for_action(&mut proof, &mut action).unwrap();
        }
        result
    }).unwrap()
}
fn request() -> StagedFormRequest {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-pack.json")).unwrap();
    StagedFormRequest::from_value(DslValue::from(&fixture["cases"][0]["request"])).unwrap()
}

#[test]
fn original_source_accepts_consecutive_dispatches_and_refuses_a_foreign_source() {
    let issuer = OriginalSourceTurnIssuer::new();
    let first = issuer.issue().unwrap(); let second = issuer.issue().unwrap();
    let foreign_issuer = OriginalSourceTurnIssuer::new(); let foreign = foreign_issuer.issue().unwrap();
    assert_ne!(first.identity(), second.identity());
    let mut input = Some(request()); let mut slot = None;
    turn(first.identity(), |effect| NativeStagedRequestOwner::admit(&mut input, &mut slot, 65_536, 1_048_576, effect).unwrap());
    let mut owner = slot.take().expect("funded owner"); let mut output = None;
    assert!(turn(second.identity(), |effect| owner.advance(&mut output, effect)).is_ok());
    assert!(turn(foreign.identity(), |effect| owner.advance(&mut output, effect)).is_err());
    assert!(output.is_none());
    owner.begin_close(); let mut returned = None;
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let next = issuer.issue().unwrap();
        turn(next.identity(), |effect| owner.close_step(&mut returned, effect)).unwrap();
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn paid_cursor_and_handoff_preserve_the_exact_request_and_wire() {
    fn ordered(value: &mut DslValue) {
        match value {
            DslValue::Object(entries) => {
                for (_, item) in entries.iter_mut() { ordered(item); }
                entries.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            }
            DslValue::Array(items) => items.iter_mut().for_each(ordered),
            _ => {}
        }
    }
    let law: serde_json::Value = serde_json::from_str(include_str!("staged-request-pack.json")).unwrap();
    let row = &law["cases"][1];
    let mut expected = StagedFormRequest::from_value(DslValue::from(&row["request"])).unwrap();
    let DslValue::Object(args) = &mut expected.args else { panic!("expected request argument object") };
    args.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    let issuer = OriginalSourceTurnIssuer::new();
    let first = issuer.issue().unwrap();
    let mut input = Some(expected.clone());
    let mut slot = None;
    turn(first.identity(), |effect| NativeStagedRequestOwner::admit(&mut input, &mut slot, 65_536, 1_048_576, effect).unwrap());
    let mut owner = slot.take().expect("funded owner"); let mut output = None;
    for _ in 0..100_000 {
        if output.is_some() { break; }
        let next = issuer.issue().unwrap();
        turn(next.identity(), |effect| owner.advance(&mut output, effect)).unwrap();
    }
    let wire = output.expect("paid request did not finish");
    assert_eq!(wire.request(), &expected);
    let (actual, bytes) = wire.into_parts();
    assert_eq!(actual, expected);
    let wire = semio_os_kernel::pack_rt::decode_wire_value(&bytes).unwrap();
    let mut canonical = expected.to_value();
    ordered(&mut canonical);
    assert_eq!(wire, canonical);
    let args = wire.get("args").unwrap();
    let page = wire.get("page").unwrap();
    for (name, value) in [
        ("root", &wire), ("args", args), ("nested", args.get("nested").unwrap()),
        ("page", page), ("choice", page.get("choice").unwrap()), ("token", wire.get("token").unwrap()),
    ] {
        let DslValue::Object(entries) = value else { panic!("expected wire object") };
        let keys: Vec<&str> = entries.iter().map(|(key, _)| key.as_str()).collect();
        let wanted: Vec<&str> = row["canonicalWire"][name].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
        assert_eq!(keys, wanted, "{name}");
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn cancellation_after_pack_returns_the_original_request_and_retires_pages() {
    let issuer = OriginalSourceTurnIssuer::new(); let first = issuer.issue().unwrap();
    let expected = request(); let mut input = Some(expected.clone()); let mut slot = None;
    turn(first.identity(), |effect| NativeStagedRequestOwner::admit(&mut input, &mut slot, 65_536, 1_048_576, effect).unwrap());
    let mut owner = slot.take().expect("funded owner"); let mut output = None;
    for _ in 0..100_000 {
        if owner.phase() == "handoff" { break; }
        let next = issuer.issue().unwrap();
        turn(next.identity(), |effect| owner.advance(&mut output, effect)).unwrap();
    }
    assert_eq!(owner.phase(), "handoff");
    owner.begin_close(); let mut returned = None;
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let next = issuer.issue().unwrap();
        turn(next.identity(), |effect| owner.close_step(&mut returned, effect)).unwrap();
    }
    assert_eq!(returned, Some(expected));
    assert!(owner.terminal_is_empty());
    assert!(output.is_none());
}

#[test]
fn staged_action_seed_produces_the_exact_request_pack() {
    use semio_framework::action_staging::StagedFormToken;
    use semio_ui_declaration::layout::ActionDescriptor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-seed.json")).unwrap();
    let expected = StagedFormRequest::from_value(DslValue::from(&fixture["request"])).unwrap();
    let issuer = OriginalSourceTurnIssuer::new();
    let mut action = Some(ActionDescriptor { controller_id: "controller".into(), action: "open".into(), args: Some(DslValue::from(&fixture["args"])) });
    let args_pointer = action.as_ref().unwrap().args.as_ref().unwrap().as_object().unwrap().as_ptr();
    let mut token = Some(StagedFormToken { action: "open".into(), generation: "3".into(), revision: "revision".into(), window: "w".into() });
    let mut locale = Some("en".to_owned());
    let mut seed = None;
    let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    assert!(turn_with(issuer.issue().unwrap().identity(), denied, |effect| super::super::NativeStagedSeed::admit(&mut action, &mut token, &mut locale, &mut seed, effect).unwrap()).is_none());
    assert!(action.is_some() && token.is_some() && locale.is_some() && seed.is_none());
    turn(issuer.issue().unwrap().identity(), |effect| super::super::NativeStagedSeed::admit(&mut action, &mut token, &mut locale, &mut seed, effect).unwrap());
    assert!(action.is_none() && token.is_none() && locale.is_none());
    let mut seed = seed.unwrap();
    let mut expected_cursor = super::super::begin_staged_request_pack(expected);
    let (mut actual, mut reference) = (None, None);
    for _ in 0..100_000 {
        if actual.is_none() { actual = turn(issuer.issue().unwrap().identity(), |effect| seed.advance(effect).unwrap().ready); }
        if reference.is_none() { reference = turn(issuer.issue().unwrap().identity(), |effect| expected_cursor.advance(effect).unwrap().ready); }
        if actual.is_some() && reference.is_some() { break; }
    }
    let reference = reference.expect("request Pack completed");
    let expected_bytes = reference.wire.iter().collect::<Vec<_>>();
    assert_eq!(actual.as_ref().unwrap().wire.iter().collect::<Vec<_>>(), expected_bytes);
    let mut handoff = None;
    turn(issuer.issue().unwrap().identity(), |effect| super::super::NativeStagedSeedHandoff::admit(&mut actual, &mut handoff, 65_536, 1_048_576, effect).unwrap());
    let mut handoff = handoff.unwrap();
    for _ in 0..100_000 {
        if handoff.ready_to_take() { break; }
        turn(issuer.issue().unwrap().identity(), |effect| handoff.advance(effect).unwrap());
    }
    let wire = turn(issuer.issue().unwrap().identity(), |effect| handoff.take(effect).unwrap()).expect("contiguous seed wire").0;
    assert!(handoff.terminal_is_empty());
    let (source, bytes) = wire.into_parts();
    assert_eq!(bytes, expected_bytes);
    let (action, token, locale) = source.into_parts();
    assert_eq!(action.args.unwrap().as_object().unwrap().as_ptr(), args_pointer);
    assert_eq!((token.action.as_str(), token.generation.as_str(), token.revision.as_str(), token.window.as_str(), locale.as_str()), ("open", "3", "revision", "w", "en"));
    assert!(seed.terminal_is_empty() && expected_cursor.terminal_is_empty());
}

#[test]
fn staged_action_seed_indexes_one_entry_per_paid_turn_and_cancels() {
    use semio_framework::action_staging::StagedFormToken;
    use semio_ui_declaration::layout::ActionDescriptor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-seed.json")).unwrap();
    let count = fixture["large"]["entries"].as_u64().unwrap() as usize;
    let position = fixture["large"]["transportIndex"].as_u64().unwrap() as usize;
    let mut entries: Vec<_> = (0..count).map(|i| (format!("key{i}"), DslValue::Null)).collect();
    entries.insert(position, ("windowId".into(), DslValue::String("w".into())));
    let issuer = OriginalSourceTurnIssuer::new();
    for stop in [0, position, count + 1] {
        let mut action = Some(ActionDescriptor { controller_id: "controller".into(), action: "open".into(), args: Some(DslValue::Object(entries.clone())) });
        let mut token = Some(StagedFormToken { action: "open".into(), generation: "3".into(), revision: "revision".into(), window: "w".into() });
        let mut locale = Some("en".into()); let mut slot = None;
        turn(issuer.issue().unwrap().identity(), |effect| super::super::NativeStagedSeed::admit(&mut action, &mut token, &mut locale, &mut slot, effect).unwrap());
        let mut cursor = slot.unwrap();
        let demand = cursor.next_demand(usize::MAX).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
        let denied = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
        let step = turn_with(issuer.issue().unwrap().identity(), denied, |effect| cursor.advance(effect).unwrap());
        assert_eq!(step.progress, RetainedCloneProgress::default());
        assert_eq!(cursor.next_demand(usize::MAX).unwrap(), demand);
        for _ in 0..stop {
            let step = turn_with_limit(issuer.issue().unwrap().identity(), grant, 1, |effect| cursor.advance(effect).unwrap());
            assert_eq!(step.progress.copied_items, 1);
            assert_eq!(step.progress.copied_bytes, demand.copy_bytes);
            assert!(step.ready.is_none());
        }
        if stop == count + 1 { assert_ne!(cursor.next_demand(usize::MAX).unwrap(), demand); }
        cursor.begin_close();
        for _ in 0..100_000 {
            if cursor.terminal_is_empty() { break; }
            turn(issuer.issue().unwrap().identity(), |effect| cursor.close_step(effect)).unwrap();
        }
        assert!(cursor.terminal_is_empty());
    }
}

#[test]
fn staged_action_seed_retires_its_original_after_duplicate_transport_refusal() {
    use semio_framework::action_staging::StagedFormToken;
    use semio_ui_declaration::layout::ActionDescriptor;
    let issuer = OriginalSourceTurnIssuer::new();
    let mut action = Some(ActionDescriptor { controller_id: "controller".into(), action: "open".into(), args: Some(DslValue::Object(vec![("windowId".into(), DslValue::String("w".into())), ("windowId".into(), DslValue::String("other".into()))])) });
    let mut token = Some(StagedFormToken { action: "open".into(), generation: "3".into(), revision: "revision".into(), window: "w".into() });
    let mut locale = Some("en".into()); let mut slot = None;
    turn(issuer.issue().unwrap().identity(), |effect| super::super::NativeStagedSeed::admit(&mut action, &mut token, &mut locale, &mut slot, effect).unwrap());
    let mut cursor = slot.unwrap();
    turn(issuer.issue().unwrap().identity(), |effect| cursor.advance(effect)).unwrap();
    let failure = turn(issuer.issue().unwrap().identity(), |effect| cursor.advance(effect)).err().expect("duplicate transport must be refused");
    assert_eq!(failure.reason.kind, ValueRefusalKind::InvalidValue);
    assert_eq!(cursor.phase(), "closing");
    for _ in 0..100_000 {
        if cursor.terminal_is_empty() { break; }
        turn(issuer.issue().unwrap().identity(), |effect| cursor.close_step(effect)).unwrap();
    }
    assert!(cursor.terminal_is_empty());
}

fn composed_seed_input() -> (Option<semio_ui_declaration::layout::ActionDescriptor>, Option<semio_framework::action_staging::StagedFormToken>, Option<String>) {
    use semio_framework::action_staging::StagedFormToken;
    use semio_ui_declaration::layout::ActionDescriptor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-request-seed.json")).unwrap();
    (Some(ActionDescriptor { controller_id: "controller".into(), action: "open".into(), args: Some(DslValue::from(&fixture["args"])) }),
     Some(StagedFormToken { action: "open".into(), generation: "3".into(), revision: "revision".into(), window: "w".into() }), Some("en".into()))
}

#[test]
fn composed_seed_owner_retains_input_on_denial_and_requires_exact_dispatch() {
    use super::super::NativeStagedSeedRequestOwner;
    let issuer = OriginalSourceTurnIssuer::new(); let first = issuer.issue().unwrap(); let successor = issuer.issue().unwrap();
    let foreign_issuer = OriginalSourceTurnIssuer::new(); let foreign = foreign_issuer.issue().unwrap();
    let (mut action, mut token, mut locale) = composed_seed_input(); let mut slot = None;
    let demand = NativeStagedSeedRequestOwner::admission_demand().unwrap();
    let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    assert!(turn_with(first.identity(), denied, |effect| NativeStagedSeedRequestOwner::admit(&mut action, &mut token, &mut locale, &mut slot, 65_536, 1_048_576, effect).unwrap()).is_none());
    assert!(action.is_some() && token.is_some() && locale.is_some() && slot.is_none());
    turn(first.identity(), |effect| NativeStagedSeedRequestOwner::admit(&mut action, &mut token, &mut locale, &mut slot, 65_536, 1_048_576, effect).unwrap());
    assert!(action.is_none() && token.is_none() && locale.is_none());
    let mut owner = slot.unwrap(); let mut wire = None; let before = owner.phase();
    assert!(turn(successor.identity(), |effect| owner.advance(&mut wire, effect)).is_err());
    assert!(turn(foreign.identity(), |effect| owner.advance(&mut wire, effect)).is_err());
    assert_eq!(owner.phase(), before); assert!(wire.is_none());
    let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
    assert_eq!(turn_with(first.identity(), denied, |effect| owner.advance(&mut wire, effect).unwrap()).progress(), RetainedCloneProgress::default());
    assert_eq!(owner.phase(), before);
    let full = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 8_388_608, maximum_capacity_bytes: 8_388_608, maximum_release_bytes: 8_388_608, maximum_depth: 64 };
    assert_eq!(turn_with_limit(first.identity(), full, 1, |effect| owner.advance(&mut wire, effect).unwrap()).progress(), RetainedCloneProgress::default());
    assert_eq!(owner.phase(), before);
    owner.begin_close(); let mut returned = None;
    assert!(turn(successor.identity(), |effect| owner.close_step(&mut returned, effect)).is_err());
    assert!(!owner.terminal_is_empty() && returned.is_none());
    for _ in 0..100_000 { if owner.terminal_is_empty() { break; } turn(first.identity(), |effect| owner.close_step(&mut returned, effect)).unwrap(); }
    assert!(owner.terminal_is_empty()); assert!(returned.is_none());
}

#[test]
fn composed_seed_owner_preserves_original_seed_across_ready_and_handoff_cancel() {
    use super::super::NativeStagedSeedRequestOwner;
    for stop in ["ready", "handoff-admission", "handoff"] {
        let issuer = OriginalSourceTurnIssuer::new(); let source = issuer.issue().unwrap();
        let (mut action, mut token, mut locale) = composed_seed_input();
        let original = action.as_ref().unwrap().args.as_ref().unwrap().as_object().unwrap().as_ptr();
        let mut slot = None;
        turn(source.identity(), |effect| NativeStagedSeedRequestOwner::admit(&mut action, &mut token, &mut locale, &mut slot, 65_536, 1_048_576, effect).unwrap());
        let mut owner = slot.unwrap(); let mut wire = None;
        for _ in 0..100_000 {
            if wire.is_some() || stop != "ready" && owner.phase() == stop { break; }
            turn(source.identity(), |effect| owner.advance(&mut wire, effect)).unwrap();
        }
        let seed = if stop != "ready" {
            assert_eq!(owner.phase(), stop); owner.begin_close(); let mut returned = None;
            for _ in 0..100_000 { if owner.terminal_is_empty() { break; } turn(source.identity(), |effect| owner.close_step(&mut returned, effect)).unwrap(); }
            assert!(wire.is_none()); returned.expect("handoff retained original seed")
        } else {
            let (seed, bytes) = wire.expect("opaque wire produced").into_parts();
            let decoded = semio_os_kernel::pack_rt::decode_wire_value(&bytes).unwrap();
            let expected: serde_json::Value = serde_json::from_str(include_str!("staged-request-seed.json")).unwrap();
            assert_eq!(StagedFormRequest::from_value(decoded).unwrap(), StagedFormRequest::from_value(DslValue::from(&expected["request"])).unwrap());
            seed
        };
        let (action, token, locale) = seed.into_parts();
        assert_eq!(action.args.unwrap().as_object().unwrap().as_ptr(), original);
        assert_eq!((token.action.as_str(), token.window.as_str(), locale.as_str()), ("open", "w", "en"));
        assert!(owner.terminal_is_empty());
    }
}

#[test]
fn composed_seed_capacity_refusal_keeps_the_owner_until_explicit_cancel() {
    use super::super::NativeStagedSeedRequestOwner;
    let issuer = OriginalSourceTurnIssuer::new(); let source = issuer.issue().unwrap();
    let (mut action, mut token, mut locale) = composed_seed_input(); let mut slot = None;
    turn(source.identity(), |effect| NativeStagedSeedRequestOwner::admit(&mut action, &mut token, &mut locale, &mut slot, 1, 1_048_576, effect).unwrap());
    let mut owner = slot.unwrap(); let mut wire = None; let mut refused = false;
    for _ in 0..100_000 {
        match turn(source.identity(), |effect| owner.advance(&mut wire, effect)) {
            Ok(_) => {}, Err(error) => { assert_eq!(error.kind, ValueRefusalKind::OwnershipLimit); refused = true; break; }
        }
    }
    assert!(refused && wire.is_none()); assert_eq!(owner.phase(), "allocate");
    assert!(turn(source.identity(), |effect| owner.advance(&mut wire, effect)).is_err());
    assert_eq!(owner.phase(), "allocate");
    owner.begin_close(); let mut returned = None;
    for _ in 0..100_000 { if owner.terminal_is_empty() { break; } turn(source.identity(), |effect| owner.close_step(&mut returned, effect)).unwrap(); }
    assert!(owner.terminal_is_empty()); assert!(returned.is_none());
}

#[test]
fn composed_seed_quote_is_exact_for_indexing_and_refuses_other_dispatches() {
    use super::super::NativeStagedSeedRequestOwner;
    let issuer = OriginalSourceTurnIssuer::new(); let source = issuer.issue().unwrap(); let successor = issuer.issue().unwrap();
    let (mut action, mut token, mut locale) = composed_seed_input(); let mut slot = None;
    turn(source.identity(), |effect| NativeStagedSeedRequestOwner::admit(&mut action, &mut token, &mut locale, &mut slot, 65_536, 1_048_576, effect).unwrap());
    let mut owner = slot.unwrap(); let mut wire = None;
    assert!(owner.next_turn_demand(successor.identity(), usize::MAX).is_err());
    let full = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 8_388_608, maximum_capacity_bytes: 8_388_608, maximum_release_bytes: 8_388_608, maximum_depth: 64 };
    while owner.phase() == "indexing" {
        let (demand, work) = owner.next_turn_demand(source.identity(), full.maximum_copy_bytes).unwrap().unwrap();
        assert_eq!(work, 2);
        let denied = turn_with_limit(source.identity(), full, work - 1, |effect| owner.advance(&mut wire, effect).unwrap());
        assert_eq!(denied.progress(), RetainedCloneProgress::default());
        let admitted = turn_with_limit(source.identity(), full, work, |effect| owner.advance(&mut wire, effect).unwrap());
        assert!(admitted.progress().copied_bytes > 0 && admitted.progress().copied_bytes <= demand.copy_bytes);
    }
    assert!(owner.next_turn_demand(source.identity(), full.maximum_copy_bytes).unwrap().is_none());
    owner.begin_close(); let mut returned = None;
    for _ in 0..100_000 { if owner.terminal_is_empty() { break; } turn(source.identity(), |effect| owner.close_step(&mut returned, effect)).unwrap(); }
    assert!(owner.terminal_is_empty());
}
