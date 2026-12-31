use super::*;
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::ordered_map::{BoundedOrdGrant, RetainedOrderedMap, RetainedOrderedMapLookupCursor};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_framework_value_control_contract::{OriginalEffectAction, OriginalEffectAuthority, OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceTurnIdentity};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};
use semio_framework_value::retained_clone::{OriginalProjectionFrame, RetainedCloneSource};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, thumbnail_binding_key, RemodelingAssetStore, RemodelingSnapshot, ThumbnailBindingStore};
use std::marker::PhantomData;

#[derive(Clone, Copy)]
enum Op { Advance(BoundedOrdGrant, usize), Begin, Close(usize) }
struct Driver<V>(OriginalSourceTurnIdentity, PhantomData<fn() -> V>);
struct Context<'a, 'b, V> { cursor: &'a mut RetainedOrderedMapLookupCursor<String>, map: RetainedCloneRef<'b, RetainedOrderedMap<String, V>>, key: RetainedCloneRef<'b, String>, source: OriginalSourceTurnIdentity, op: Op }
impl<V: 'static> OriginalEffectProducer for Driver<V> {
    type Output = RetainedCloneStep;
    type Failure = OriginalRetirementFailure;
    type Context<'a, 'b> = Context<'a, 'b, V> where 'b: 'a;
    fn validate_context<'a, 'b>(&self, c: &Self::Context<'a, 'b>) -> Result<(), ValueError> where 'b: 'a { if self.0 != c.source { return Err(ValueError::invariant("lookup witness changed original source")); } Ok(()) }
    fn source_turn<'a, 'b>(&self, c: &Self::Context<'a, 'b>) -> Option<OriginalSourceTurnIdentity> where 'b: 'a { Some(c.source) }
    fn receive<'r, 'a, 'b>(&mut self, c: &mut Self::Context<'a, 'b>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> where 'b: 'a {
        match c.op { Op::Advance(g, b) => c.cursor.advance_into(c.map, c.key, g, b, effect, reply), Op::Begin => c.cursor.begin_close_into(effect, reply), Op::Close(b) => c.cursor.close_into(b, effect, reply) }
    }
    fn recover<'r, 'a, 'b>(&mut self, c: &mut Self::Context<'a, 'b>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> where 'b: 'a {
        match c.op { Op::Advance(g, b) => c.cursor.recover_advance_into(c.map, c.key, g, b, effect, reply), Op::Begin => c.cursor.recover_begin_close_into(effect, reply), Op::Close(b) => c.cursor.recover_close_into(b, effect, reply) }
    }
}
fn grant(d: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth } }
fn paid<'a, 'b, V: 'static>(bank: &mut EffectBank, authority: &mut OriginalEffectAuthority<Driver<V>>, context: &mut Context<'a, 'b, V>, g: RetainedCloneGrant, units: u64) where 'b: 'a {
    let mut action: Option<OriginalEffectAction<RetainedCloneStep, OriginalRetirementFailure>> = None;
    let mut heap = (0usize, 0usize);
    let mut ready = false;
    for _ in 0..128 {
        let ((poll, marker), actual) = observe(|| bank.run(g, units, |effect| {
            let before = effect.performed_boundary();
            let complete = authority.drive(context, effect, &mut action).unwrap();
            let work = effect.performed_since(before).unwrap();
            if complete { RetainedWorkPoll::Complete(RetainedWorkOutcome::<(), ValueError> { result: Ok(()), work }) } else { RetainedWorkPoll::Pending { work } }
        }));
        heap.0 += actual.0; heap.1 += actual.1;
        if let Some(marker) = marker { assert_eq!(marker, heap.0); }
        if let RetainedWorkPoll::Complete(turn) = poll { turn.result.unwrap(); ready = true; break; }
    }
    assert!(ready);
    let step = *action.as_ref().unwrap().recorded_reply().unwrap().as_ref().unwrap();
    assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
    assert_ne!(bank.take_admitted(), Some(false));
    bank.post(step.progress(), g, heap);
    let mut output = None;
    let d = OriginalEffectAuthority::<Driver<V>>::copy_success_demand().unwrap();
    let g = grant(d);
    let ((poll, marker), heap) = observe(|| bank.run(g, 1, |effect| RetainedWorkPoll::Complete(authority.copy_success_into(context, action.as_mut().unwrap(), &mut output, effect))));
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("lookup success transfer pending") };
    assert_eq!(marker, None); assert_eq!(bank.take_admitted(), Some(true)); bank.post(turn.result.unwrap().unwrap(), g, heap);
    authority.finish(&mut action).unwrap(); assert_eq!(output, Some(step));
    let bytes = std::mem::size_of::<Option<RetainedCloneStep>>();
    let g = grant(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() });
    let ((poll, marker), heap) = observe(|| bank.run(g, 1, |effect| {
        assert!(effect.performed(1).unwrap()); drop(output.take());
        RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result: Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }), work: 1 })
    }));
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("lookup success retirement pending") };
    assert_eq!(marker, None); assert_eq!(bank.take_admitted(), Some(true)); bank.post(turn.result.unwrap(), g, heap);
}
fn advance<'a, V: 'static>(cursor: &mut RetainedOrderedMapLookupCursor<String>, map: RetainedCloneRef<'a, RetainedOrderedMap<String, V>>, key: RetainedCloneRef<'a, String>, bank: &mut EffectBank, authority: &mut OriginalEffectAuthority<Driver<V>>) {
    let comparison = BoundedOrdGrant { maximum_items: 1, maximum_bytes: 3 };
    for _ in 0..10000 {
        if cursor.outcome().is_some() { return; }
        let d = cursor.next_demand(map, key, comparison, 7).unwrap();
        let work = cursor.next_work_demand(map, key, comparison, 7).unwrap();
        let source = bank.source_witness().identity();
        paid(bank, authority, &mut Context { cursor, map, key, source, op: Op::Advance(comparison, 7) }, grant(d), work);
    }
    panic!("lookup did not complete");
}
fn close<'a, V: 'static>(cursor: &mut RetainedOrderedMapLookupCursor<String>, map: RetainedCloneRef<'a, RetainedOrderedMap<String, V>>, key: RetainedCloneRef<'a, String>, bank: &mut EffectBank, authority: &mut OriginalEffectAuthority<Driver<V>>) {
    let source = bank.source_witness().identity();
    let d = cursor.begin_close_demand(); let work = cursor.begin_close_work_demand();
    paid(bank, authority, &mut Context { cursor, map, key, source, op: Op::Begin }, grant(d), work);
    for _ in 0..10000 {
        if cursor.terminal_is_empty() { return; }
        let d = cursor.close_demands(7).unwrap(); let work = cursor.close_work_demand(7).unwrap();
        paid(bank, authority, &mut Context { cursor, map, key, source, op: Op::Close(7) }, grant(d), work);
    }
    panic!("lookup did not retire");
}

fn paid_projection<'a, U: 'a>(snapshot: RetainedCloneRef<'a, RemodelingSnapshot>, discriminator: usize, bank: &mut EffectBank, project: impl FnOnce(&'a RemodelingSnapshot) -> &'a U) -> RetainedCloneRef<'a, U> {
    let demand = RetainedCloneRef::<RemodelingSnapshot>::projection_demand::<U>();
    let work = RetainedCloneRef::<RemodelingSnapshot>::projection_work_demand(1).unwrap();
    let g = grant(demand);
    let ((poll, marker), heap) = observe(|| bank.run(g, work, |effect| {
        assert!(effect.performed(work).unwrap());
        let turn = snapshot.project_paid(discriminator, 1, work, g, |source| RetainedWorkOutcome::<_, ValueError> { result: Ok(project(source)), work: 1 });
        assert_eq!(turn.work, u128::from(work));
        RetainedWorkPoll::Complete(turn)
    }));
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("snapshot projection pending") };
    let (projected, progress) = turn.result.unwrap().expect("funded snapshot projection");
    assert_eq!(marker, None); assert_eq!(heap, (0, 0)); assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, g, heap);
    projected
}

fn admission_turn(bank: &mut EffectBank, demand: RetirementDemand, work: u64, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError>) -> RetainedCloneStep {
    let g = bank.loan(1, demand.copy_bytes);
    let ((poll, marker), heap) = observe(|| bank.run(g, work, |effect| RetainedWorkPoll::Complete(operation(effect))));
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("key source admission turn pending") };
    let step = turn.result.unwrap();
    if let Some(marker) = marker { assert_eq!(marker, heap.0); }
    assert_ne!(bank.take_admitted(), Some(false)); bank.post(step.progress(), g, heap);
    step
}

fn funded_key_source(source: &str) -> FixtureSource<String> {
    let stock = RetainedCloneGrant { maximum_items: 4_194_304, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 33_554_432, maximum_depth: 256 };
    let mut bank = EffectBank::new(Wallet::new(stock, 1_048_576));
    let mut admission = None;
    let (demand, work) = thumbnail_key_birth_demand(source).unwrap();
    let g = grant(demand);
    let ((poll, marker), heap) = observe(|| bank.run(g, work, |effect| {
        let before = effect.performed_boundary();
        let result = birth_thumbnail_key_into(source, &mut admission, effect);
        let work = effect.performed_since(before).unwrap();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work })
    }));
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("funded key birth pending") };
    let progress = turn.result.unwrap().expect("funded key birth");
    assert_eq!(turn.work, u128::from(work)); assert_eq!(marker, Some(heap.0)); assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, g, heap);
    let mut admission = admission.expect("key admission retained");
    let mut output: Option<RetainedCloneSource<String>> = None;
    let mut frame: Option<OriginalProjectionFrame<String, String>> = None;
    for _ in 0..10_000 {
        if admission.phase() == "projectionStart" { break; }
        let demand = admission.next_demand().unwrap(); let work = admission.advance_work_demand().unwrap();
        admission_turn(&mut bank, demand, work, |effect| admission.advance(effect));
    }
    assert_eq!(admission.phase(), "projectionStart");
    let demand = admission.begin_projection_demand();
    admission_turn(&mut bank, demand, 1, |effect| admission.begin_projection(&mut frame, effect));
    let selected = frame.as_mut().expect("key projection frame");
    let demand = selected.projection_demand(); let work = selected.projection_work_demand().unwrap();
    let g = bank.loan(1, demand.copy_bytes);
    let mut action: Option<OriginalEffectAction<RetainedCloneStep, ValueError>> = None;
    let mut reply = None; let mut heap = (0usize, 0usize); let mut finished = false;
    for _ in 0..10_000 {
        let ((poll, marker), actual) = observe(|| bank.run(g, work, |effect| {
            let before = effect.performed_work(); let mut context = selected.context().unwrap();
            let ready = selected.authority().unwrap().drive(&mut context, effect, &mut action).unwrap();
            let work = effect.performed_work() - before;
            if ready { RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok::<_, ValueError>(()), work }) } else { RetainedWorkPoll::Pending { work } }
        }));
        heap.0 += actual.0; heap.1 += actual.1; if let Some(marker) = marker { assert_eq!(marker, heap.0); }
        if let RetainedWorkPoll::Complete(turn) = poll {
            turn.result.unwrap(); assert!(action.as_mut().unwrap().transfer_reply(&mut reply).unwrap());
            let step = reply.take().expect("key projection reply").unwrap(); selected.authority().unwrap().finish(&mut action).unwrap();
            assert_ne!(bank.take_admitted(), Some(false)); bank.post(step.progress(), g, heap); finished = true; break;
        }
    }
    assert!(finished && action.is_none());
    let demand = selected.producer_transfer_demand().unwrap();
    admission_turn(&mut bank, demand, 1, |effect| {
        let turn = selected.transfer_producer(effect);
        RetainedWorkOutcome { result: turn.result.map(|p| match p { Some(p) => RetainedCloneStep::Complete(p), None => RetainedCloneStep::Progress(Default::default()) }), work: turn.work }
    });
    let demand = admission.projection_answer_demand(selected).unwrap();
    admission_turn(&mut bank, demand, 2, |effect| admission.accept_projection(selected, effect));
    let demand = admission.finish_projection_demand();
    admission_turn(&mut bank, demand, 1, |effect| admission.finish_projection(&mut frame, effect));
    for _ in 0..10_000 {
        if admission.phase() == "ready" { break; }
        let demand = admission.next_demand().unwrap(); let work = admission.advance_work_demand().unwrap();
        admission_turn(&mut bank, demand, work, |effect| admission.advance(effect));
    }
    assert_eq!(admission.phase(), "ready");
    for _ in 0..10_000 {
        if admission.terminal_is_empty() { break; }
        let demand = admission.take_output_demand(); let work = admission.take_output_work_demand();
        admission_turn(&mut bank, demand, work, |effect| admission.take_output(&mut output, effect));
    }
    assert!(admission.terminal_is_empty());
    match FixtureSource::from_admitted(output.expect("key source output"), bank) { Ok(source) => source, Err(_) => panic!("key source bank is not idle") }
}

fn paid_source<'a>(cursor: &RetainedOrderedMapLookupCursor<String>, assets: RetainedCloneRef<'a, RemodelingAssetStore>, key: RetainedCloneRef<'_, String>, bank: &mut EffectBank) -> Option<&'a str> {
    let (demand, work) = thumbnail_asset_source_demand(); let g = grant(demand);
    let ((poll, marker), heap) = observe(|| bank.run(g, work, |effect| {
        let before = effect.performed_boundary(); let result = thumbnail_asset_source_with_effect(cursor, assets, key, effect);
        let work = effect.performed_since(before).unwrap(); RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work })
    }));
    let RetainedWorkPoll::Complete(turn) = poll else { panic!("asset source selection pending") };
    let (source, progress) = turn.result.unwrap().expect("funded source selection");
    assert_eq!(turn.work, u128::from(work)); assert_eq!(marker, None); assert_eq!(heap, (0, 0));
    assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, g, heap); source
}

#[test]
fn actual_original_loans_drive_both_lookups_and_paid_identity() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️identity.json")).unwrap();
    let proposed: ThumbnailBinding = serde_json::from_value(fixture["cases"][0]["proposed"].clone()).unwrap();
    let asset_id = "photo-a".to_owned();
    let assets = RemodelingAssetStore::from_sorted_entries(vec![(asset_id.clone(), committed_remodeling_asset_handle(&asset_id, &proposed.source_content_id))]).unwrap();
    let mut snapshot = RemodelingSnapshot::default();
    snapshot.assets = assets;
    let mut existing = proposed.clone();
    existing.source_content_id = "source-z".to_owned();
    let existing_key = thumbnail_binding_key(&existing.source_content_id, &existing.recipe).unwrap();
    snapshot.thumbnail_bindings = ThumbnailBindingStore::from_sorted_entries(vec![(existing_key, existing)]).unwrap();
    let mut snapshot = FixtureSource::from_owner(snapshot);
    let asset_id = FixtureSource::from_owner(asset_id);
    snapshot.with_bank(|snapshot, bank| {
        let assets = paid_projection(snapshot, 3, bank, |snapshot| &snapshot.assets);
        let bindings = paid_projection(snapshot, 12, bank, |snapshot| &snapshot.thumbnail_bindings);
        let mut asset_cursor = RetainedOrderedMapLookupCursor::default();
        let mut binding_cursor = RetainedOrderedMapLookupCursor::default();
        let mut asset_authority = OriginalEffectAuthority::new(Driver(bank.source_witness().identity(), PhantomData));
        let mut binding_authority = OriginalEffectAuthority::new(Driver(bank.source_witness().identity(), PhantomData));
        advance(&mut asset_cursor, assets, asset_id.borrow(), bank, &mut asset_authority);
        let source = paid_source(&asset_cursor, assets, asset_id.borrow(), bank).expect("asset source");
        assert_eq!(source, proposed.source_content_id);
        let key = funded_key_source(source);
        advance(&mut binding_cursor, bindings, key.borrow(), bank, &mut binding_authority);
        let (d, units) = thumbnail_retained_identity_demand();
        let denied_grant = grant(d);
        let ((denied, marker), heap) = observe(|| bank.run(denied_grant, units, |effect| {
            let before = effect.performed_boundary();
            let result = classify_thumbnail_retained_identity(snapshot, &asset_cursor, assets, asset_id.borrow(), &binding_cursor, bindings, key.borrow(), &proposed, effect);
            let work = effect.performed_since(before).unwrap();
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work })
        }));
        let RetainedWorkPoll::Complete(denied) = denied else { panic!("identity denial pending") };
        assert!(denied.result.unwrap().is_none()); assert_eq!(denied.work, 0); assert_eq!(marker, None); assert_eq!(heap, (0, 0));
        assert_ne!(bank.take_admitted(), Some(false)); bank.post(Default::default(), denied_grant, heap);
        let mut g = grant(d); g.maximum_items = 2;
        let ((poll, marker), heap) = observe(|| bank.run(g, units, |effect| {
            let before = effect.performed_boundary();
            let result = classify_thumbnail_retained_identity(snapshot, &asset_cursor, assets, asset_id.borrow(), &binding_cursor, bindings, key.borrow(), &proposed, effect);
            let work = effect.performed_since(before).unwrap();
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work })
        }));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("identity decision pending") };
        let (plan, progress) = turn.result.unwrap().unwrap();
        assert_eq!(plan, ThumbnailIdentityPlan::Insert); assert_eq!(turn.work, u128::from(units));
        assert_eq!(marker, None); assert_eq!(heap, (0, 0)); assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, g, heap);
        let mut cancelled = RetainedOrderedMapLookupCursor::default();
        let mut cancel_authority = OriginalEffectAuthority::new(Driver(bank.source_witness().identity(), PhantomData));
        let comparison = BoundedOrdGrant { maximum_items: 1, maximum_bytes: 3 };
        let d = cancelled.next_demand(assets, asset_id.borrow(), comparison, 7).unwrap();
        let work = cancelled.next_work_demand(assets, asset_id.borrow(), comparison, 7).unwrap();
        let source = bank.source_witness().identity();
        paid(bank, &mut cancel_authority, &mut Context { cursor: &mut cancelled, map: assets, key: asset_id.borrow(), source, op: Op::Advance(comparison, 7) }, grant(d), work);
        assert!(cancelled.outcome().is_none());
        close(&mut cancelled, assets, asset_id.borrow(), bank, &mut cancel_authority);
        assert!(cancel_authority.into_producer().is_ok());
        close(&mut binding_cursor, bindings, key.borrow(), bank, &mut binding_authority);
        close(&mut asset_cursor, assets, asset_id.borrow(), bank, &mut asset_authority);
        assert!(binding_authority.into_producer().is_ok()); assert!(asset_authority.into_producer().is_ok());
    }).unwrap();
}
