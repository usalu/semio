use semio_s_plugin_norm_compliance::CheckStatus;
use crate::evaluate;
use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use semio_framework_value::ToValue;
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;

struct JsonArmProducer{interrupt:bool}
struct JsonArmContext<'turn,'source>{cursor:&'turn mut semio_framework_pack_json_native_input::JsonNativeInputCursor<'static,semio_framework_value::DslValue>,control:&'turn mut semio_framework_value_native_owned::NativeDecodeControl<'source>,witness:semio_framework_value_native_owned::OriginalSourceTurnWitness<'turn>,grant:semio_framework_value::RetainedCloneGrant}
impl semio_framework_value_native_owned::OriginalEffectProducer for JsonArmProducer{
 type Output=semio_framework_value::RetainedCloneStep;type Failure=semio_framework_value::OriginalRetirementFailure;type Context<'turn,'source>=JsonArmContext<'turn,'source> where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Result<(),semio_framework_value::ValueError>where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,c:&Self::Context<'turn,'source>)->Option<semio_framework_value_native_owned::OriginalSourceTurnIdentity>where 'source:'turn{Some(c.witness.identity())}
 fn receive<'reply,'turn,'source>(&mut self,c:&mut Self::Context<'turn,'source>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::native_decoding::OriginalEffectReply<'reply,Self::Output,Self::Failure>)->Result<semio_framework_value::native_decoding::OriginalEffectReplyComplete<'reply,Self::Output,Self::Failure>,semio_framework_value::ValueError>where 'source:'turn{let completed=c.cursor.arm_local_request(c.control,c.witness,4096,1024,c.grant,effect,reply)?;if completed.is_recorded()&&self.interrupt{self.interrupt=false;panic!("fixture interrupts after original arm reply")}Ok(completed)}
 fn recover<'reply,'turn,'source>(&mut self,c:&mut Self::Context<'turn,'source>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::native_decoding::OriginalEffectReply<'reply,Self::Output,Self::Failure>)->Result<semio_framework_value::native_decoding::OriginalEffectReplyComplete<'reply,Self::Output,Self::Failure>,semio_framework_value::ValueError>where 'source:'turn{c.cursor.arm_local_request(c.control,c.witness,4096,1024,c.grant,effect,reply)}
}

#[test]
fn native_json_arm_post_survives_interrupted_reply_and_denied_first_advance() {
    use semio_framework_pack_json::JsonReadLimits;
    use semio_framework_pack_json_native_input::JsonNativeInputCursor;
    use semio_framework_value::{DslValue,OriginalRetirementFailure,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll,ValueError};
    use semio_framework_value::native_decoding::{NativeReceivingConstructionBinding,NativeReceivingEffect,NativeReceivingEffectPoll,NativeReceivingEffectState,OriginalEffectAuthority,OriginalEffectReply};
    use semio_framework_value_testing_admission::{session_nested,session_open,session_step,EffectBank,Wallet};
    use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("json-arm-issuer.json")).unwrap();
    let grant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
    let mut bank=EffectBank::new(Wallet::new(grant,1<<30));session_open(&bank);
    let limits=JsonReadLimits{maximum_bytes:2,maximum_allocation_bytes:1<<20,maximum_depth:64,maximum_items:4096};
    let ((mut cursor,progress),heap)=observe(||session_step(&bank,grant,1,|control,effect|{assert!(effect.performed(1).unwrap());JsonNativeInputCursor::<DslValue>::admit("{}",limits,control,grant).unwrap().unwrap()}).expect("cursor admission"));bank.post(progress,grant,heap);
    let mut frame=NativeReceivingEffect::<OriginalRetirementFailure>::default();let mut authority=OriginalEffectAuthority::new(JsonArmProducer{interrupt:true});let mut binding:Option<NativeReceivingConstructionBinding>=None;let quote=JsonNativeInputCursor::<DslValue>::local_request_demand();
    let mut arm=||session_nested(&bank,grant,|control,witness|{let result=control.receive_original_effect_preserving_receipt_with(quote,1,&mut frame,&mut authority,|control,effect,owner,action,actual|{binding=Some(*actual);owner.drive(&mut JsonArmContext{cursor:&mut cursor,control,witness,grant},effect,action)});RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:0})});
    assert_eq!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(&mut arm)).is_err(),fixture["interrupted"].as_bool().unwrap());
    let RetainedWorkPoll::Complete(armed)=arm() else{panic!("arm recovery pending")};assert!(matches!(armed.result.unwrap(),NativeReceivingEffectState::Ready{..}));drop(arm);let binding=binding.unwrap();assert!(cursor.pending_local_action());
    let denied=session_nested(&bank,grant,|control,witness|{let proof=control.with_original_work_and_construction(|work,physical|frame.settled_receipt_proof(physical,work,binding)).unwrap().unwrap();let short=RetainedCloneGrant{maximum_copy_bytes:0,..grant};cursor.advance_armed(&proof,control,witness,4096,1024,short)});assert!(matches!(denied,RetainedWorkPoll::Pending{work:0}));assert_eq!(cursor.pending_local_request().is_some(),fixture["requestRetained"].as_bool().unwrap());
    cursor.begin_close();assert_eq!(cursor.needs_cancel_fresh_request(),fixture["freshBeforeCancellation"].as_bool().unwrap());let cancelled=session_nested(&bank,grant,|control,_|{let mut result=None;let action=control.with_allocated_effect(quote,1,|control,effect|control.with_retirement::<_,ValueError>(grant,|retirement|{let mut reply=None;drop(cursor.cancel_local_request(retirement,effect,OriginalEffectReply::borrow(&mut reply)?)?);result=reply;Ok(())}));assert!(action.unwrap().unwrap().is_ok());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.expect("cancel reply"),work:0})});let RetainedWorkPoll::Complete(cancelled)=cancelled else{panic!("cancel pending")};assert!(cancelled.result.is_ok());assert!(!cursor.pending_local_action());assert_eq!(cursor.needs_cancel_fresh_request(),fixture["freshAfterCancellation"].as_bool().unwrap());
    let prepared=session_nested(&bank,grant,|control,_|RetainedWorkPoll::Complete(RetainedWorkOutcome{result:frame.prepare_settled_receipt_transfer(control,binding),work:0}));let RetainedWorkPoll::Complete(prepared)=prepared else{panic!("arm Post settlement pending")};prepared.result.unwrap();
    let demand=frame.transfer_demand().unwrap();let work=frame.transfer_work_demand();let(mut settled,mut transfer)=(None,NativeReceivingEffect::<ValueError>::default());
    let paid=session_nested(&bank,grant,|control,_|{let result=control.receive_effect(demand,work,&mut transfer,|_,effect|{let before=effect.performed_work();let mut reply=None;let result=(||{drop(frame.transfer_into(&mut settled,effect,OriginalEffectReply::borrow(&mut reply)?)?);reply.take().ok_or_else(||ValueError::invariant("arm Post transfer pending"))?})();RetainedWorkOutcome{result,work:effect.performed_work()-before}});RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:0})});
    let RetainedWorkPoll::Complete(paid)=paid else{panic!("arm Post transfer turn pending")};assert!(matches!(paid.result.unwrap(),NativeReceivingEffectPoll::Complete(turn) if turn.work==u128::from(work)&&turn.result.is_ok()));
    assert!(settled.take().expect("transferred arm Post").result.is_ok());assert!(frame.has_no_retained_custody()&&authority.into_producer().is_ok());
    for _ in 0..100_000{if cursor.terminal_is_empty(){break}let demand=cursor.close_demands(4096).unwrap();let work=cursor.close_work_demand(4096).unwrap().max(1);let mut closed=None;let _=session_nested(&bank,grant,|control,_|{closed=Some(control.with_allocated_effect(demand,work,|control,effect|control.with_retirement::<_,ValueError>(grant,|retirement|Ok(cursor.close_step(retirement,effect)))));RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<(),ValueError>(()),work:0})});let RetainedWorkPoll::Complete(turn)=closed.unwrap().unwrap().expect("close admitted").unwrap() else{panic!("close pending")};turn.result.unwrap();}
    assert_eq!(cursor.terminal_is_empty(),fixture["terminalAfterClose"].as_bool().unwrap());
}


#[test]
fn native_json_receiver_ready_transition_requires_funded_action() {
    use semio_framework_pack_json::JsonReadLimits;
    use semio_framework_pack_json_native_input::JsonNativeInputCursor;
    use semio_framework_value::{RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll,ValueError};
    use semio_s_plugin_norm_compliance::CheckResult;
    use semio_framework_value_testing_admission::{session_nested,session_open,session_step,EffectBank,Wallet};
    use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("json-ready-transition.json")).unwrap();
    let source=include_str!("../../🧮️units/zones-none.json");
    let decoded:serde_json::Value=serde_json::from_str(source).unwrap();
    assert_eq!(decoded[0]["id"],fixture["resultId"]);assert_eq!(decoded[0]["status"],fixture["status"]);
    let grant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
    let turns=source.len();let stock=RetainedCloneGrant{maximum_items:grant.maximum_items*turns,maximum_copy_bytes:grant.maximum_copy_bytes*turns,maximum_capacity_bytes:grant.maximum_capacity_bytes*turns,maximum_release_bytes:grant.maximum_release_bytes*turns,..grant};
    let mut bank=EffectBank::new(Wallet::new(stock,1<<30));session_open(&bank);
    let limits=JsonReadLimits{maximum_bytes:source.len() as u64,maximum_allocation_bytes:1<<20,maximum_depth:64,maximum_items:4096};
    let ((mut cursor,receipt),heap)=observe(||session_step(&bank,grant,1,|control,effect|{assert!(effect.performed(1).unwrap());JsonNativeInputCursor::<Vec<CheckResult>>::admit(source,limits,control,grant).unwrap().unwrap()}).expect("cursor admission"));
    bank.post(receipt,grant,heap);
    let mut pending_heap=(0,0);
    for _ in 0..1_000_000 {
        if cursor.needs_receiver_ready_request(){break}
        let (poll,heap)=observe(||session_nested(&bank,grant,|control,witness|cursor.advance(control,witness,4096,1024,grant)));
        pending_heap.0+=heap.0;pending_heap.1+=heap.1;
        if let RetainedWorkPoll::Complete(turn)=poll{bank.post(turn.result.unwrap().progress(),grant,pending_heap);pending_heap=(0,0)}
    }
    assert!(cursor.needs_receiver_ready_request());
    assert_eq!(cursor.ready(),fixture["before"].as_bool().unwrap());
    let short=RetainedCloneGrant{maximum_copy_bytes:fixture["deniedCopyBytes"].as_u64().unwrap() as usize,..grant};
    let (denied,heap)=observe(||session_nested(&bank,grant,|control,witness|cursor.advance(control,witness,4096,1024,short)));
    let RetainedWorkPoll::Complete(denied)=denied else{panic!("denied ready transition retained a fresh action")};
    assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());assert_eq!(heap,(0,0));
    assert!(cursor.needs_receiver_ready_request());assert!(!cursor.ready());
    for _ in 0..1_000_000 {
        if cursor.ready(){break}
        let (poll,heap)=observe(||session_nested(&bank,grant,|control,witness|cursor.advance(control,witness,4096,1024,grant)));
        pending_heap.0+=heap.0;pending_heap.1+=heap.1;
        if let RetainedWorkPoll::Complete(turn)=poll{bank.post(turn.result.unwrap().progress(),grant,pending_heap);pending_heap=(0,0)}
    }
    assert_eq!(cursor.ready(),fixture["after"].as_bool().unwrap());
    cursor.begin_close();
    for _ in 0..1_000_000 {
        if cursor.terminal_is_empty(){break}
        let demand=cursor.close_demands(4096).unwrap();let work=cursor.close_work_demand(4096).unwrap().max(1);let mut closed=None;
        let (_,heap)=observe(||session_nested(&bank,grant,|control,_|{closed=Some(control.with_allocated_effect(demand,work,|control,effect|control.with_retirement::<_,ValueError>(grant,|retirement|Ok(cursor.close_step(retirement,effect)))));RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<(),ValueError>(()),work:0})}));
        let RetainedWorkPoll::Complete(turn)=closed.unwrap().unwrap().expect("close admitted").unwrap() else{panic!("close pending")};bank.post(turn.result.unwrap().progress(),grant,heap);
    }
    assert!(cursor.terminal_is_empty());
}

fn apply_numeric(snap: &mut Din4108Snapshot, path: &str, value: f64) {
    let mut root = semio_framework_value::ToValue::to_value(&*snap);
    semio_s_plugin_norm_app_surface::set_value_at_path(&mut root, path, semio_framework_value::DslValue::float(value)).expect("set");
    *snap = semio_framework_value::FromValue::from_value(root).expect("decode");
}

#[semio_framework_async_macros::async_test]
async fn compliant_example_has_no_failure_and_waits_for_confirmed_norm_values() {
    let report = evaluate(&Din4108Snapshot::compliant_etics_dwelling());
    assert_eq!(report.failing().map(|check| check.id.clone()).collect::<Vec<_>>(), Vec::<String>::new());
    assert!(report.checks.iter().any(|check| check.status == CheckStatus::UnverifiedBasis));
    assert!(!report.complies());
    assert!(report.checks.len() >= 10);
}

#[semio_framework_async_macros::async_test]
async fn failing_example_has_failures_and_remedies() {
    let report = evaluate(&Din4108Snapshot::failing_thin_insulation());
    assert!(!report.complies());
    let fails: Vec<_> = report.failing().collect();
    assert!(fails.len() >= 2);
    for f in fails {
        assert!(!f.remedies.is_empty(), "no remedy on {}", f.id);
        let measured = ["din4108-7.n50", "gmodg.26."].iter().any(|family| f.id.starts_with(family));
        assert_eq!(f.remedies.iter().any(|r| r.applicable), !measured, "a measured value asks for a new measurement, every other failure on {} offers an edit", f.id);
        if measured {
            assert!(f.remedies.iter().any(|r| r.action.en.contains("repeat the pressure test") && r.action.de.contains("wiederholen")), "{} does not say what to do", f.id);
        }
    }
    let frsi = report.checks.iter().find(|c| c.id == "din4108-2.frsi.wall-north").unwrap();
    assert_eq!(frsi.status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_insulation_thickness_fixes_min_r() {
    let mut snap = Din4108Snapshot::failing_thin_insulation();
    let report = evaluate(&snap);
    let fail = report.failing().find(|c| c.id.contains("table3") && c.id.contains("wall-north")).expect("wall table3 fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("thicknessM")).expect("thickness remedy");
    assert!(remedy.target.path.contains("elements[id=wall-north]"), "{}", remedy.target.path);
    apply_numeric(&mut snap, &remedy.target.path, remedy.required.value.max(remedy.current.value));
    let after = evaluate(&snap);
    let again = after.checks.iter().find(|c| c.id == fail.id).unwrap();
    assert_ne!(again.status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn an_entered_n50_fails_above_its_limit_and_never_passes_without_its_test() {
    for (snap, limit, expected) in [(Din4108Snapshot::compliant_etics_dwelling(), 1.5, CheckStatus::UnverifiedBasis), (Din4108Snapshot::failing_thin_insulation(), 3.0, CheckStatus::Fail)] {
        let report = evaluate(&snap);
        let check = report.checks.iter().find(|c| c.id == "din4108-7.n50").expect("n50");
        assert_eq!(check.status, expected);
        assert_eq!((check.computed.value, check.limit.value), (snap.airtightness_n50, limit));
        assert!(check.remedies.iter().all(|remedy| !remedy.applicable), "no remedy may invent a measurement");
    }
}

#[test]
fn empty_zones_unit_matches_scoped_evaluation_and_preserves_ndp_gaps() {
    use semio_s_plugin_norm_compliance::{AnnexChoice, drain_ndp_gaps, ndp_number_or_gap};
    use semio_s_plugin_norm_compliance::incremental_evaluation::{Scope, UnitSource};
    let mut empty = Din4108Snapshot::default();
    empty.zones.clear();
    let populated = Din4108Snapshot::compliant_etics_dwelling();
    assert!(!populated.zones.is_empty());
    let fixture: serde_json::Value = serde_json::from_str(include_str!("zones-none.json")).unwrap();
    for document in [&empty, &populated] {
        let unit = crate::Din4108Units::units(document).into_iter().find(|unit| unit.id.0 == "part:zones-none").unwrap();
        for with_gap in [false, true] {
            drain_ndp_gaps();
            if with_gap { ndp_number_or_gap("test.unregistered", AnnexChoice::De); }
            let expected = crate::evaluate_scoped(document, Scope::Part("zones-none")).checks;
            let expected_remaining = drain_ndp_gaps();
            if with_gap { ndp_number_or_gap("test.unregistered", AnnexChoice::De); }
            let actual = unit.execute(document);
            let actual_remaining = drain_ndp_gaps();
            assert_eq!(actual, expected);
            if !with_gap {
                let case = if document.zones.is_empty() { "empty" } else { "populated" };
                assert_eq!(serde_json::to_value(&actual).unwrap(), fixture[case]);
            }
            assert_eq!(actual_remaining, expected_remaining);
            assert_eq!(actual.len(), usize::from(document.zones.is_empty()));
            if with_gap && document.zones.is_empty() {
                assert_eq!(actual[0].status, CheckStatus::UnverifiedBasis);
                assert_eq!(*actual[0].ndps(), ["test.unregistered"]);
            }
        }
    }
}

#[test]
fn registered_empty_zone_result_retires_nested_owners_under_effects() {
    use semio_framework_value::{OriginalRetirementFailure, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value_testing_admission::{driven, EffectBank, Wallet};
    use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    const BODY: usize = 4096;
    let mut document = Din4108Snapshot::default();
    document.zones.clear();
    semio_s_plugin_norm_compliance::drain_ndp_gaps();
    let unit = crate::Din4108Units::units(&document).into_iter().find(|unit| unit.id.0 == "part:zones-none").unwrap();
    let checks = unit.execute(&document);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("zones-none.json")).unwrap();
    assert_eq!(serde_json::to_value(&checks).unwrap(), fixture["empty"]);
    let row = &checks[0];
    let text = |value: &semio_s_plugin_norm_compliance::LocalizedCopy| value.en.capacity() + value.de.capacity();
    let subject = |value: &semio_s_plugin_norm_compliance::SubjectRef| value.entity_id.capacity() + value.path.capacity() + text(&value.label);
    let initial = checks.capacity() * std::mem::size_of::<semio_s_plugin_norm_compliance::CheckResult>()
        + row.id.capacity() + row.part.capacity() + row.clause.family.capacity() + row.clause.part.capacity() + row.clause.section.capacity()
        + subject(&row.subject) + text(&row.title) + text(&row.explanation) + row.station_field.capacity()
        + row.remedies.capacity() * std::mem::size_of::<semio_s_plugin_norm_compliance::Remedy>()
        + row.ndps().capacity() * std::mem::size_of::<String>() + row.ndps().iter().map(String::capacity).sum::<usize>()
        + row.stations.capacity() * std::mem::size_of::<semio_s_plugin_norm_compliance::Station>()
        + row.stations.iter().map(|station| station.at.capacity() * std::mem::size_of::<f64>() + station.values.capacity() * std::mem::size_of::<semio_s_plugin_norm_compliance::Quantity>()).sum::<usize>()
        + row.remedies.iter().map(|remedy| subject(&remedy.target) + text(&remedy.action) + remedy.options.capacity() * std::mem::size_of::<String>() + remedy.options.iter().map(String::capacity).sum::<usize>()).sum::<usize>();
    let (owner, heap) = observe(|| ControlledRetirement::new(checks).unwrap_or_else(|_| panic!("result supports controlled retirement")));
    assert_eq!(heap, (0, 0));
    let mut owner = owner;
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 1 << 10 };
    let mut bank = EffectBank::new(Wallet::new(stock, 1 << 30));
    let (mut allocated, mut released) = (0usize, 0usize);
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.next_demand(BODY).unwrap();
        let work = owner.next_computational_work(BODY).unwrap().max(1);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: BODY.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let denied = [
            Some(RetainedCloneGrant { maximum_items: 0, ..grant }),
            (demand.copy_bytes > 0).then_some(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes.saturating_sub(1), ..grant }),
            (demand.capacity_bytes > 0).then_some(RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes.saturating_sub(1), ..grant }),
            (demand.release_bytes > 0).then_some(RetainedCloneGrant { maximum_release_bytes: demand.release_bytes.saturating_sub(1), ..grant }),
            (demand.depth > 0).then_some(RetainedCloneGrant { maximum_depth: demand.depth.saturating_sub(1), ..grant }),
        ];
        for denied in denied.into_iter().flatten() {
            let ((poll, _), heap) = observe(|| driven::<OriginalRetirementFailure>(&mut bank, denied, work, |effect, reply, recover| if recover { owner.recover_step_into(BODY, effect, reply) } else { owner.step_into(BODY, effect, reply) }));
            assert_eq!(heap, (0, 0));
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("denied retirement stayed pending") };
            assert_eq!(turn.work, 0);
            assert_eq!(turn.result.unwrap().progress(), RetainedCloneProgress::default());
        }
        let ((poll, _), heap) = observe(|| driven::<OriginalRetirementFailure>(&mut bank, grant, work, |effect, reply, recover| if recover { owner.recover_step_into(BODY, effect, reply) } else { owner.step_into(BODY, effect, reply) }));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("retirement stayed pending") };
        let progress = turn.result.unwrap().progress();
        bank.post(progress, grant, heap);
        allocated += heap.0;
        released += heap.1;
    }
    assert!(owner.terminal_is_empty());
    assert_eq!(released, initial + allocated);
    assert_eq!(observe(|| drop(owner)).1, (0, 0));
}

#[test]
fn static_empty_zone_result_decodes_under_original_effects() {
    use crate::units::zones_none::{self, Admission};
    use semio_framework_value::{OriginalRetirementFailure, RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll, ValueError};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value_testing_admission::{admit_owned, driven, session_nested, session_open, session_step, EffectBank, Wallet};
    use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
    use semio_s_plugin_norm_compliance::{AnnexChoice, drain_ndp_gaps, ndp_number_or_gap};
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    const BODY: usize = 4096;
    const WORK: u64 = 1 << 20;
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let stock = RetainedCloneGrant { maximum_items: 1 << 28, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
    let mut bank = EffectBank::new(Wallet::new(stock, 1 << 30));
    let mut document = Din4108Snapshot::default();
    document.zones.clear();
    let source = match admit_owned(&mut bank, document, (), grant).result { Ok((source, _)) => source, Err(_) => panic!("document source admission") };
    let populated = match admit_owned(&mut bank, Din4108Snapshot::compliant_etics_dwelling(), (), grant).result { Ok((source, _)) => source, Err(_) => panic!("populated source admission") };
    session_open(&bank);
    assert!(drain_ndp_gaps().is_empty());
    let demand = zones_none::admission_demand();
    let denials = [
        RetainedCloneGrant { maximum_items: 0, ..grant },
        RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant },
        RetainedCloneGrant { maximum_depth: 0, ..grant },
    ];
    for denied in denials {
        let ((result, spent), heap) = observe(|| session_step(&bank, grant, 1, |control, effect| {
            let before = effect.performed_work();
            let result = zones_none::admit_test_source(source.borrow(), 7, [9; 32], control, &mut effect.nested(denied));
            (result, effect.performed_work() - before)
        }).expect("denial turn"));
        assert!(result.unwrap().is_none());
        assert_eq!(spent, 0);
        assert_eq!(heap, (0, 0));
    }
    let _ = ndp_number_or_gap("test.unregistered", AnnexChoice::De);
    let (empty_result, heap) = observe(|| session_step(&bank, grant, 1, |control, effect| zones_none::admit_test_source(populated.borrow(), 7, [9; 32], control, effect)).expect("populated turn"));
    let (decision, receipt) = empty_result.unwrap().unwrap();
    let Admission::NoRows(empty) = decision else { panic!("populated source must emit no rows") };
    assert!(empty.into_rows().is_empty());
    bank.post(receipt, grant, heap);
    let (refused, heap) = observe(|| session_step(&bank, grant, 1, |control, effect| zones_none::admit_test_source(source.borrow(), 7, [9; 32], control, effect)).expect("gap turn"));
    let (decision, receipt) = refused.unwrap().unwrap();
    assert!(matches!(decision, Admission::PendingNdpGaps));
    bank.post(receipt, grant, heap);
    let gaps = drain_ndp_gaps();
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].id, "test.unregistered");
    let (admitted, heap) = observe(|| session_step(&bank, grant, 1, |control, effect| zones_none::admit_test_source(source.borrow(), 7, [9; 32], control, effect)).expect("cursor admission"));
    let (decision, receipt) = admitted.unwrap().unwrap();
    bank.post(receipt, grant, heap);
    let Admission::Decode(mut cursor) = decision else { panic!("gap-free cursor") };
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    let ((denied_request, spent), heap) = observe(|| session_step(&bank, grant, 1, |_, effect| {
        let before = effect.performed_work();
        let result = cursor.arm_advance_test_source(source.borrow(), 7, [9; 32], BODY, WORK, grant, &mut effect.nested(denied));
        (result, effect.performed_work() - before)
    }).unwrap());
    assert!(denied_request.unwrap().is_none());
    assert_eq!((spent, heap), (0, (0, 0)));
    assert!(!cursor.advance_pending());
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| cursor.arm_advance_test_source(source.borrow(), 7, [9; 32], BODY, WORK, grant, effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    let (wrong, heap) = observe(|| session_nested(&bank, grant, |control, _| cursor.advance_test_source(source.borrow(), 8, [9; 32], control, BODY, WORK, grant)));
    assert_eq!(heap, (0, 0));
    let RetainedWorkPoll::Complete(wrong) = wrong else { panic!("mismatched generation pending") };
    assert!(wrong.result.is_err());
    assert_eq!(wrong.work, 0);
    let _ = ndp_number_or_gap("test.after-selection", AnnexChoice::De);
    for _ in 0..1_000_000 {
        if cursor.ready() { break; }
        let (poll, heap) = observe(|| session_nested(&bank, grant, |control, _witness| cursor.advance_test_source(source.borrow(), 7, [9; 32], control, BODY, WORK, grant)));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("native input turn stayed pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(cursor.ready());
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| cursor.finish_decoder_recovery(effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    let mut output = None;
    for _ in 0..16 {
        if output.is_some() { break; }
        let work = cursor.take_work_demand().unwrap().max(1);
        let (turn, heap) = observe(|| session_step(&bank, grant, work, |control, effect| cursor.take_test_source(source.borrow(), 7, [9; 32], control, &mut output, effect)).expect("result transfer admitted"));
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    let actual = output.expect("funded native output");
    let later = drain_ndp_gaps();
    assert_eq!(later.len(), 1);
    assert_eq!(later[0].id, "test.after-selection");
    let unit = crate::Din4108Units::units(source.borrow().get()).into_iter().find(|unit| unit.id.0 == "part:zones-none").unwrap();
    let expected = unit.execute(source.borrow().get());
    assert!(drain_ndp_gaps().is_empty());
    assert_eq!(actual.rows().unwrap(), expected.as_slice());
    cursor.begin_close().unwrap();
    for _ in 0..1_000_000 {
        if cursor.terminal_is_empty() { break; }
        let demand = cursor.close_demands(BODY).unwrap();
        let work = cursor.close_work_demand(BODY).unwrap().max(1);
        let mut closed = None;
        let (_, heap) = observe(|| session_nested(&bank, grant, |control, _| {
            closed = Some(control.with_allocated_effect(demand, work, |control, effect| control.with_retirement::<_, ValueError>(grant, |retirement| Ok(cursor.close_step(retirement, effect)))));
            RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok::<(), ValueError>(()), work: 0 })
        }));
        let RetainedWorkPoll::Complete(turn) = closed.unwrap().unwrap().expect("close admitted").unwrap() else { panic!("close stayed pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(cursor.terminal_is_empty());
    let mut owner = ControlledRetirement::new(actual).unwrap_or_else(|_| panic!("native result supports retirement"));
    for _ in 0..1_000_000 {
        if owner.terminal_is_empty() { break; }
        let work = owner.next_computational_work(BODY).unwrap().max(1);
        let ((poll, _), heap) = observe(|| driven::<OriginalRetirementFailure>(&mut bank, grant, work, |effect, reply, recover| if recover { owner.recover_step_into(BODY, effect, reply) } else { owner.step_into(BODY, effect, reply) }));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("result retirement stayed pending") };
        match turn.result.unwrap() { RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => bank.post(progress, grant, heap) }
    }
    assert!(owner.terminal_is_empty());
    for mut source in [source, populated] {
    for _ in 0..1_000_000 {
        if source.terminal_is_empty() { break; }
        let work = source.next_close_work_demand(BODY).unwrap().max(1);
        let ((poll, _), heap) = observe(|| driven::<OriginalRetirementFailure>(&mut bank, grant, work, |effect, reply, recover| if recover { source.recover_close_into(BODY, effect, reply) } else { source.close_into(BODY, effect, reply) }));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("document source close stayed pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(source.terminal_is_empty());
    }
}

#[test]
fn empty_zone_admission_requires_current_snapshot_issuer() {
    use crate::units::zones_none::{self, Admission};
    use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll, ValueError};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
    use semio_framework_value_clone_source_testing::drive::drive_reply;
    use semio_framework_value_snapshot_read::{SnapshotRead, SnapshotReadRegistryHandle, SnapshotReadSourceStaging};
    use semio_framework_value_testing_admission::{driven, session_nested, session_open, session_step, EffectBank, Wallet};
    use std::sync::Arc;
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let registry = SnapshotReadRegistryHandle::new();
    let revision = [9; 32];
    assert!(semio_s_plugin_norm_compliance::drain_ndp_gaps().is_empty());
    assert!(registry.publish_authority(7, revision));
    let mut document = Din4108Snapshot::default();
    document.zones.clear();
    let snapshot = Arc::new(document);
    let lease = registry.try_issue(snapshot.clone()).unwrap();
    let read = SnapshotRead::new_captured(snapshot.clone(), lease, 7, revision);
    let identity = read.lease_identity().unwrap();
    let mut stage = SnapshotReadSourceStaging::default();
    stage.begin(read).ok().unwrap();
    let mut source = None;
    for _ in 0..256 {
        if stage.terminal_is_empty() { break; }
        drive_reply(grant, 64, |result| result.as_ref().map_or_else(ValueError::retained_progress, |step: &RetainedCloneStep| step.progress()), |effect, reply, recover| {
            assert!(!recover);
            Ok(reply.complete(stage.step(&mut source, effect).result))
        }).result.unwrap();
    }
    assert!(stage.terminal_is_empty());
    let source = source.as_mut().expect("snapshot source");
    let stock = RetainedCloneGrant { maximum_items: 1 << 28, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
    let mut bank = EffectBank::new(Wallet::new(stock, 1 << 30));
    session_open(&bank);
    use crate::units::zones_none_admission::ZoneRecoveryPostOwner;
    let (mut owner, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| { assert!(effect.performed(1).unwrap()); ZoneRecoveryPostOwner::vacant() }).unwrap());
    bank.post(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: ZoneRecoveryPostOwner::constructor_demand().copy_bytes, ..Default::default() }, grant, heap);
    let birth_demand = ZoneRecoveryPostOwner::birth_demand();
    let (born, heap) = observe(|| session_nested(&bank, grant, |control, _| {
        let result = control.with_retirement::<_, ValueError>(grant, |retirement| retirement.with_original_effect_retirement_reported(birth_demand, 1, |_, effect| owner.birth(effect)));
        RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result, work: 0 })
    }));
    let RetainedWorkPoll::Complete(born) = born else { panic!("admission owner Birth pending") };
    let (born, _) = born.result.unwrap().expect("admission owner Birth admitted");
    bank.post(born.unwrap().expect("admission owner born"), grant, heap);
    assert!(owner.is_born());
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        if owner.may_select_original_birth() {
            let mut selected = false;
            let (poll, heap) = observe(|| session_nested(&bank, grant, |control, _| {
                let result = control.with_retirement::<_, ValueError>(grant, |retirement| retirement.with_original_close(|loan| owner.selected_original_birth(loan, 4096, grant)));
                match result.unwrap() { Some(poll) => { selected = true; poll }, None => RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())), work: 0 }) }
            }));
            if selected {
                let RetainedWorkPoll::Complete(turn) = poll else { panic!("owner original Birth pending") };
                bank.post(turn.result.unwrap().progress(), grant, heap);
                continue;
            }
        }
        let demand = owner.close_demand(4096).unwrap();
        let work = owner.close_work_demand(4096).unwrap().max(1);
        let mut closed = None;
        let (_, heap) = observe(|| session_nested(&bank, grant, |control, _| {
            closed = Some(control.with_allocated_effect(demand, work, |control, effect| control.with_retirement::<_, ValueError>(grant, |retirement| Ok(owner.close_step(retirement, effect)))));
            RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok::<(), ValueError>(()), work: 0 })
        }));
        let RetainedWorkPoll::Complete(turn) = closed.unwrap().unwrap().expect("owner close admitted").unwrap() else { panic!("owner close pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(owner.terminal_is_empty());
    let wrong = session_step(&bank, grant, 1, |control, effect| zones_none::admit(source, 7, [8; 32], control, effect)).unwrap();
    assert!(wrong.is_err());
    let current = session_step(&bank, grant, 1, |control, effect| zones_none::admit(source, 7, revision, control, effect)).unwrap().unwrap().unwrap();
    let Admission::Decode(mut cursor) = current.0 else { panic!("current snapshot cursor") };
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| cursor.arm_advance(source, 7, revision, 4096, 1 << 20, grant, effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    let mut unready_frame = semio_framework_value::native_decoding::NativeReceivingEffect::<OriginalRetirementFailure>::default();
    let mut unready_authority = semio_framework_value_native_owned::owned::NativeLocalAuthority::<OriginalRetirementFailure>::new(semio_framework_value_native_owned::owned::NativeLocalProducer::new());
    let (denied, heap) = observe(|| session_nested(&bank, grant, |control, _| {
        let result = control.with_retirement::<_, ValueError>(grant, |retirement| {
            let before = retirement.actual_work();
            let result = cursor.drive_local_recovery_admission(retirement, &mut unready_frame, &mut unready_authority);
            Ok((result, retirement.actual_work() - before))
        });
        RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result, work: 0 })
    }));
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("unready admission pending") };
    let (denied, spent) = denied.result.unwrap();
    assert!(denied.is_err());
    assert_eq!((spent, heap), (0, (0, 0)));
    assert!(unready_frame.has_no_retained_custody());
    assert!(unready_authority.into_producer().is_ok());
    let (admission, heap) = observe(|| session_step(&bank, grant, 1, |control, effect| zones_none::admit(source, 7, revision, control, effect)).unwrap().unwrap().unwrap());
    let (decision, receipt) = admission;
    bank.post(receipt, grant, heap);
    let Admission::Decode(mut idle_cursor) = decision else { panic!("idle issuer cursor") };
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| idle_cursor.arm_advance(source, 7, revision, 4096, 1 << 20, grant, effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    idle_cursor.begin_close().unwrap();
    assert_eq!(idle_cursor.decoder_recovery(), zones_none::DecoderRecovery::Release);
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| idle_cursor.finish_decoder_recovery(effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    for _ in 0..100_000 {
        if idle_cursor.terminal_is_empty() { break; }
        let demand = idle_cursor.close_demands(4096).unwrap();
        let work = idle_cursor.close_work_demand(4096).unwrap().max(1);
        let mut closed = None;
        let (_, heap) = observe(|| session_nested(&bank, grant, |control, _| {
            closed = Some(control.with_allocated_effect(demand, work, |control, effect| control.with_retirement::<_, ValueError>(grant, |retirement| Ok(idle_cursor.close_step(retirement, effect)))));
            RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok::<(), ValueError>(()), work: 0 })
        }));
        let RetainedWorkPoll::Complete(turn) = closed.unwrap().unwrap().expect("idle close admitted").unwrap() else { panic!("idle close pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(idle_cursor.terminal_is_empty());
    for _ in 0..1_000_000 {
        if cursor.ready() { break; }
        let (poll, heap) = observe(|| session_nested(&bank, grant, |control, _| cursor.advance(source, 7, revision, control, 4096, 1 << 20, grant)));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("native advance pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(cursor.ready());
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| cursor.finish_decoder_recovery(effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    let mut native = None;
    for _ in 0..16 {
        if native.is_some() { break; }
        let work = cursor.take_work_demand().unwrap().max(1);
        let (turn, heap) = observe(|| session_step(&bank, grant, work, |control, effect| cursor.take(source, 7, revision, control, &mut native, effect)).unwrap());
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    let mut native = native.expect("opaque result");
    let mut paid = None;
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    let (turn, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| native.prepare_handoff(source, &mut paid, &mut effect.nested(denied))).unwrap());
    assert!(turn.unwrap().is_none());
    assert_eq!(heap, (0, 0));
    assert!(native.rows().is_some());
    let (turn, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| native.prepare_handoff(source, &mut paid, effect)).unwrap());
    bank.post(turn.unwrap().unwrap(), grant, heap);
    assert!(native.rows().is_none());
    let rows = paid.expect("paid result").into_rows();
    let cases: serde_json::Value = serde_json::from_str(include_str!("zones-none-cases.json")).unwrap();
    assert_eq!(rows.len(), cases[0]["resultRows"].as_u64().unwrap() as usize);
    let unit = crate::Din4108Units::units(snapshot.as_ref()).into_iter().find(|unit| unit.id.0 == "part:zones-none").unwrap();
    assert_eq!(rows, unit.execute(snapshot.as_ref()));
    assert_eq!(!semio_s_plugin_norm_compliance::drain_ndp_gaps().is_empty(), cases[0]["pendingGap"].as_bool().unwrap());
    for value in [ControlledRetirement::new(rows).unwrap_or_else(|_| panic!("row retirement"))] {
        let mut value = value;
        for _ in 0..100_000 {
            if value.terminal_is_empty() { break; }
            let work = value.next_computational_work(4096).unwrap().max(1);
            let ((poll, _), heap) = observe(|| driven::<OriginalRetirementFailure>(&mut bank, grant, work, |effect, reply, recover| if recover { value.recover_step_into(4096, effect, reply) } else { value.step_into(4096, effect, reply) }));
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("row close pending") };
            bank.post(turn.result.unwrap().progress(), grant, heap);
        }
        assert!(value.terminal_is_empty());
    }
    use crate::units::zones_none_receiver::{ReceiverStatus, ZoneReceiver};
    let (mut receiver, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| { assert!(effect.performed(1).unwrap()); ZoneReceiver::vacant() }).unwrap());
    bank.post(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: ZoneReceiver::constructor_demand().copy_bytes, ..Default::default() }, grant, heap);
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    let ((denied_result, spent), heap) = observe(|| session_step(&bank, grant, 1, |_, effect| {
        let before = effect.performed_work();
        let result = receiver.arm(source, 7, revision, 4096, 1 << 20, &mut effect.nested(denied));
        (result, effect.performed_work() - before)
    }).unwrap());
    assert!(denied_result.unwrap().is_none());
    assert_eq!((spent, heap), (0, (0, 0)));
    assert!(receiver.needs_arm());
    let mut pending_heap = (0usize, 0usize);
    for _ in 0..1_000_000 {
        if receiver.status() == ReceiverStatus::Ready { break; }
        if receiver.needs_arm_advance() {
            let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.arm_advance(source, 4096, 1 << 20, grant, effect)).unwrap().unwrap().unwrap());
            bank.post(receipt, grant, heap);
            continue;
        }
        if receiver.needs_release_advance() {
            let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.release_advance(effect)).unwrap().unwrap().unwrap());
            bank.post(receipt, grant, heap);
            continue;
        }
        if receiver.needs_finish_advance() {
            let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.finish_advance(source, effect)).unwrap().unwrap().unwrap());
            bank.post(receipt, grant, heap);
            continue;
        }
        if receiver.needs_arm() {
            let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.arm(source, 7, revision, 4096, 1 << 20, effect)).unwrap().unwrap().unwrap());
            bank.post(receipt, grant, heap);
            continue;
        }
        if receiver.needs_finish() {
            let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.finish_action(effect)).unwrap().unwrap().unwrap());
            bank.post(receipt, grant, heap);
            continue;
        }
        let (poll, heap) = observe(|| session_nested(&bank, grant, |control, _| receiver.step(source, 7, revision, control, 4096, 1 << 20, grant).unwrap()));
        pending_heap.0 += heap.0; pending_heap.1 += heap.1;
        if let RetainedWorkPoll::Complete(turn) = poll { bank.post(turn.result.unwrap().progress(), grant, pending_heap); pending_heap = (0, 0); }
    }
    assert_eq!(receiver.status(), ReceiverStatus::Ready);
    let mut received = None;
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.take(source, &mut received, effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    let received = received.expect("persistent receiver output").into_rows();
    assert_eq!(received, unit.execute(snapshot.as_ref()));
    let mut retired = ControlledRetirement::new(received).unwrap_or_else(|_| panic!("persistent row retirement"));
    for _ in 0..100_000 {
        if retired.terminal_is_empty() { break; }
        let work = retired.next_computational_work(4096).unwrap().max(1);
        let ((poll, _), heap) = observe(|| driven::<OriginalRetirementFailure>(&mut bank, grant, work, |effect, reply, recover| if recover { retired.recover_step_into(4096, effect, reply) } else { retired.step_into(4096, effect, reply) }));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("persistent row close pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(retired.terminal_is_empty());
    let close_case:serde_json::Value=serde_json::from_str(include_str!("json-ready-transition.json")).unwrap();
    let short=RetainedCloneGrant{maximum_copy_bytes:0,..grant};
    let ((denied,work),heap)=observe(||session_step(&bank,grant,1,|_,effect|{let before=effect.performed_work();let denied=receiver.begin_paid_close(&mut effect.nested(short));(denied,effect.performed_work()-before)}).unwrap());
    assert!(denied.unwrap().is_none());assert_eq!((work,heap),(0,(0,0)));assert_eq!(receiver.is_closing(),close_case["closeDenied"].as_bool().unwrap());
    let (receipt,heap)=observe(||session_step(&bank,grant,1,|_,effect|receiver.begin_paid_close(effect)).unwrap().unwrap().unwrap());bank.post(receipt,grant,heap);
    assert_eq!(receiver.is_closing(),close_case["closeAfter"].as_bool().unwrap());
    for _ in 0..100_000 {
        if receiver.terminal_is_empty() { break; }
        let demand = receiver.close_demands(4096).unwrap();
        let work = receiver.close_work_demand(4096).unwrap().max(1);
        let mut closed = None;
        let (_, heap) = observe(|| session_nested(&bank, grant, |control, _| {
            closed = Some(control.with_allocated_effect(demand, work, |control, effect| control.with_retirement::<_, ValueError>(grant, |retirement| Ok(receiver.close_step(retirement, effect)))));
            RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok::<(), ValueError>(()), work: 0 })
        }));
        let RetainedWorkPoll::Complete(turn) = closed.unwrap().unwrap().expect("receiver close admitted").unwrap() else { panic!("receiver close pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(receiver.terminal_is_empty());
    let release_case:serde_json::Value=serde_json::from_str(include_str!("json-release-cancel.json")).unwrap();
    let (mut release_cancelled,heap)=observe(||session_step(&bank,grant,1,|_,effect|{assert!(effect.performed(1).unwrap());ZoneReceiver::vacant()}).unwrap());
    bank.post(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:ZoneReceiver::constructor_demand().copy_bytes,..Default::default()},grant,heap);
    let mut pending_heap=(0usize,0usize);
    for _ in 0..1_000_000 {
        if release_cancelled.needs_release_advance(){break}
        if release_cancelled.needs_arm_advance(){let(receipt,heap)=observe(||session_step(&bank,grant,1,|_,effect|release_cancelled.arm_advance(source,4096,1<<20,grant,effect)).unwrap().unwrap().unwrap());bank.post(receipt,grant,heap);continue}
        if release_cancelled.needs_arm(){let(receipt,heap)=observe(||session_step(&bank,grant,1,|_,effect|release_cancelled.arm(source,7,revision,4096,1<<20,effect)).unwrap().unwrap().unwrap());bank.post(receipt,grant,heap);continue}
        if release_cancelled.needs_finish(){let(receipt,heap)=observe(||session_step(&bank,grant,1,|_,effect|release_cancelled.finish_action(effect)).unwrap().unwrap().unwrap());bank.post(receipt,grant,heap);continue}
        let(poll,heap)=observe(||session_nested(&bank,grant,|control,_|release_cancelled.step(source,7,revision,control,4096,1<<20,grant).unwrap()));pending_heap.0+=heap.0;pending_heap.1+=heap.1;if let RetainedWorkPoll::Complete(turn)=poll{bank.post(turn.result.unwrap().progress(),grant,pending_heap);pending_heap=(0,0)}
    }
    assert_eq!(release_cancelled.needs_release_advance(),release_case["readyBeforeClose"].as_bool().unwrap());
    release_cancelled.begin_close();assert!(release_cancelled.needs_begin_decoder_recovery());
    let(receipt,heap)=observe(||session_step(&bank,grant,1,|_,effect|release_cancelled.begin_decoder_recovery(effect)).unwrap().unwrap().unwrap());bank.post(receipt,grant,heap);
    assert_eq!(matches!(release_cancelled.decoder_recovery(),crate::units::zones_none::DecoderRecovery::Release),release_case["releaseAfterClose"].as_bool().unwrap());
    let(receipt,heap)=observe(||session_step(&bank,grant,1,|_,effect|release_cancelled.finish_decoder_recovery(effect)).unwrap().unwrap().unwrap());bank.post(receipt,grant,heap);
    assert!(matches!(release_cancelled.decoder_recovery(),crate::units::zones_none::DecoderRecovery::None));
    for _ in 0..100_000{if release_cancelled.terminal_is_empty(){break}let demand=release_cancelled.close_demands(4096).unwrap();let work=release_cancelled.close_work_demand(4096).unwrap().max(1);let mut closed=None;let(_,heap)=observe(||session_nested(&bank,grant,|control,_|{closed=Some(control.with_allocated_effect(demand,work,|control,effect|control.with_retirement::<_,ValueError>(grant,|retirement|Ok(release_cancelled.close_step(retirement,effect)))));RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok::<(),ValueError>(()),work:0})}));let RetainedWorkPoll::Complete(turn)=closed.unwrap().unwrap().expect("release cancellation close admitted").unwrap()else{panic!("release cancellation close pending")};bank.post(turn.result.unwrap().progress(),grant,heap);}
    assert_eq!(release_cancelled.terminal_is_empty(),release_case["closed"].as_bool().unwrap());
    let (mut cancelled, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| { assert!(effect.performed(1).unwrap()); ZoneReceiver::vacant() }).unwrap());
    bank.post(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: ZoneReceiver::constructor_demand().copy_bytes, ..Default::default() }, grant, heap);
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| cancelled.arm(source, 7, revision, 4096, 1 << 20, effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    cancelled.begin_close();
    assert!(cancelled.requires_recovery() && cancelled.needs_finish());
    assert!(!cancelled.needs_begin_decoder_recovery());
    assert_eq!(cancelled.decoder_recovery(), crate::units::zones_none::DecoderRecovery::None);
    let mut recovery = None;
    let (_, heap) = observe(|| session_nested(&bank, grant, |control, _| {
        recovery = Some(control.with_retirement::<_, ValueError>(grant, |retirement| Ok(cancelled.recover_outer_frame(retirement))));
        RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok::<(), ValueError>(()), work: 0 })
    }));
    let recovery = recovery.unwrap().unwrap();
    assert!(matches!(recovery.result.unwrap(), crate::units::zones_none_receiver::OuterFrameRecovery::Idle));
    assert_eq!((recovery.work, heap), (0, (0, 0)));
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| cancelled.finish_action(effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    assert!(!cancelled.requires_recovery());
    for _ in 0..100_000 {
        if cancelled.terminal_is_empty() { break; }
        let demand = cancelled.close_demands(4096).unwrap();
        let work = cancelled.close_work_demand(4096).unwrap().max(1);
        let mut closed = None;
        let (_, heap) = observe(|| session_nested(&bank, grant, |control, _| {
            closed = Some(control.with_allocated_effect(demand, work, |control, effect| control.with_retirement::<_, ValueError>(grant, |retirement| Ok(cancelled.close_step(retirement, effect)))));
            RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok::<(), ValueError>(()), work: 0 })
        }));
        let RetainedWorkPoll::Complete(turn) = closed.unwrap().unwrap().expect("cancel close admitted").unwrap() else { panic!("cancel close pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(cancelled.terminal_is_empty());
    assert!(registry.publish_authority(8, [10; 32]));
    let relabelled = session_step(&bank, grant, 1, |control, effect| zones_none::admit(source, 8, [10; 32], control, effect)).unwrap();
    assert!(relabelled.is_err());
    let stale = session_step(&bank, grant, 1, |control, effect| zones_none::admit(source, 7, revision, control, effect)).unwrap();
    assert!(stale.is_err());
    let stale_advance = session_nested(&bank, grant, |control, _| cursor.advance(source, 7, revision, control, 4096, 64, grant));
    let RetainedWorkPoll::Complete(stale_advance) = stale_advance else { panic!("stale advance pending") };
    assert!(stale_advance.result.is_err());
    let mut output = None;
    let stale_take = session_step(&bank, grant, 1, |control, effect| cursor.take(source, 7, revision, control, &mut output, effect)).unwrap();
    assert!(stale_take.result.is_err());
    assert!(output.is_none());
    cursor.begin_close().unwrap();
    for _ in 0..100_000 {
        if cursor.terminal_is_empty() { break; }
        let demand = cursor.close_demands(4096).unwrap();
        let work = cursor.close_work_demand(4096).unwrap().max(1);
        let mut closed = None;
        session_nested(&bank, grant, |control, _| {
            closed = Some(control.with_allocated_effect(demand, work, |control, effect| control.with_retirement::<_, ValueError>(grant, |retirement| Ok(cursor.close_step(retirement, effect)))));
            RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok::<(), ValueError>(()), work: 0 })
        });
        let RetainedWorkPoll::Complete(turn) = closed.unwrap().unwrap().expect("close admitted").unwrap() else { panic!("close pending") };
        turn.result.unwrap();
    }
    assert!(cursor.terminal_is_empty());
    let mut returned = None;
    for _ in 0..256 {
        if source.terminal_is_empty() { break; }
        let copy = source.next_take_copy_byte_demand().unwrap();
        let capacity = source.next_take_capacity_byte_demand(grant.maximum_copy_bytes).unwrap();
        let loan = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: capacity, maximum_release_bytes: source.next_take_release_byte_demand().unwrap(), maximum_depth: source.next_take_depth_demand().unwrap() };
        let work = source.next_take_work_demand(4096).unwrap();
        drive_reply(loan, work, |result| result.as_ref().map_or_else(|error: &semio_framework_value::OriginalRetirementFailure| error.retained_progress(), |step: &RetainedCloneStep| step.progress()), |effect: &mut RetainedAllocationEffect<'_>, reply, recover| {
            if recover { source.recover_take_authority_into(&mut returned, 4096, effect, reply) } else { source.take_authority_into(&mut returned, 4096, effect, reply) }
        }).result.unwrap();
    }
    assert!(source.terminal_is_empty());
    let read = returned.expect("original read returned");
    assert_eq!(read.lease_identity(), Some(identity));
    assert!(read.return_to_registry());
    if registry.has_returned() {
        let value = registry.try_take(identity.1, identity.2).unwrap().downcast::<Din4108Snapshot>().ok().unwrap();
        assert!(Arc::ptr_eq(&value, &snapshot));
    }
    assert!(registry.terminal_is_empty());
}

#[test]
fn populated_zone_registered_unit_preserves_gap_and_closes_issuer_receiver() {
    use crate::units::zones_none_receiver::{ReceiverStatus, ZoneReceiver};
    use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value_clone_source_testing::drive::drive_reply;
    use semio_framework_value_snapshot_read::{SnapshotRead, SnapshotReadRegistryHandle, SnapshotReadSourceStaging};
    use semio_framework_value_testing_admission::{driven, session_nested, session_open, session_step, EffectBank, Wallet};
    use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
    use semio_s_plugin_norm_compliance::{AnnexChoice, drain_ndp_gaps, ndp_number_or_gap, incremental_evaluation::UnitSource};
    use std::sync::Arc;
    let cases: serde_json::Value = serde_json::from_str(include_str!("zones-none-cases.json")).unwrap();
    let case = &cases[1];
    assert_eq!(case["zones"], "populated");
    assert!(drain_ndp_gaps().is_empty());
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let stock = RetainedCloneGrant { maximum_items: 1 << 28, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
    let registry = SnapshotReadRegistryHandle::new();
    let revision = [11; 32];
    assert!(registry.publish_authority(13, revision));
    let snapshot = Arc::new(Din4108Snapshot::compliant_etics_dwelling());
    assert!(!snapshot.zones.is_empty());
    let lease = registry.try_issue(snapshot.clone()).unwrap();
    let read = SnapshotRead::new_captured(snapshot.clone(), lease, 13, revision);
    let identity = read.lease_identity().unwrap();
    let mut stage = SnapshotReadSourceStaging::default();
    stage.begin(read).ok().unwrap();
    let mut source = None;
    for _ in 0..256 {
        if stage.terminal_is_empty() { break; }
        drive_reply(grant, 64, |result| result.as_ref().map_or_else(ValueError::retained_progress, |step: &RetainedCloneStep| step.progress()), |effect, reply, recover| {
            assert!(!recover);
            Ok(reply.complete(stage.step(&mut source, effect).result))
        }).result.unwrap();
    }
    assert!(stage.terminal_is_empty());
    let source = source.as_mut().expect("issuer source");
    let mut bank = EffectBank::new(Wallet::new(stock, 1 << 30));
    session_open(&bank);
    let _ = ndp_number_or_gap("test.populated-unrelated", AnnexChoice::De);
    let (mut receiver, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| { assert!(effect.performed(1).unwrap()); ZoneReceiver::vacant() }).unwrap());
    bank.post(RetainedCloneProgress { copied_items: 1, copied_bytes: ZoneReceiver::constructor_demand().copy_bytes, ..Default::default() }, grant, heap);
    let mut pending_heap = (0usize, 0usize);
    for _ in 0..100_000 {
        if receiver.status() == ReceiverStatus::Ready { break; }
        if receiver.needs_arm() {
            let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.arm(source, 13, revision, 4096, 1 << 20, effect)).unwrap().unwrap().unwrap());
            bank.post(receipt, grant, heap);
        } else if receiver.needs_finish() {
            let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.finish_action(effect)).unwrap().unwrap().unwrap());
            bank.post(receipt, grant, heap);
        } else {
            let (poll, heap) = observe(|| session_nested(&bank, grant, |control, _| receiver.step(source, 13, revision, control, 4096, 1 << 20, grant).unwrap()));
            pending_heap.0 += heap.0; pending_heap.1 += heap.1;
            if let RetainedWorkPoll::Complete(turn) = poll { bank.post(turn.result.unwrap().progress(), grant, pending_heap); pending_heap = (0, 0); }
        }
    }
    assert_eq!(receiver.status(), ReceiverStatus::Ready);
    let mut paid = None;
    let (receipt, heap) = observe(|| session_step(&bank, grant, 1, |_, effect| receiver.take(source, &mut paid, effect)).unwrap().unwrap().unwrap());
    bank.post(receipt, grant, heap);
    let rows = paid.expect("paid populated result").into_rows();
    let unit = crate::Din4108Units::units(snapshot.as_ref()).into_iter().find(|unit| unit.id.0 == "part:zones-none").unwrap();
    assert_eq!(rows, unit.execute(snapshot.as_ref()));
    assert_eq!(rows.len(), case["resultRows"].as_u64().unwrap() as usize);
    let gaps = drain_ndp_gaps();
    assert_eq!(!gaps.is_empty(), case["pendingGap"].as_bool().unwrap());
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].id, "test.populated-unrelated");
    let mut retired = ControlledRetirement::new(rows).unwrap_or_else(|_| panic!("paid result retirement"));
    for _ in 0..100_000 {
        if retired.terminal_is_empty() { break; }
        let work = retired.next_computational_work(4096).unwrap().max(1);
        let ((poll, _), heap) = observe(|| driven::<OriginalRetirementFailure>(&mut bank, grant, work, |effect, reply, recover| if recover { retired.recover_step_into(4096, effect, reply) } else { retired.step_into(4096, effect, reply) }));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("paid result close pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(retired.terminal_is_empty());
    receiver.begin_close();
    for _ in 0..100_000 {
        if receiver.terminal_is_empty() { break; }
        let demand = receiver.close_demands(4096).unwrap();
        let work = receiver.close_work_demand(4096).unwrap().max(1);
        let mut closed = None;
        let (_, heap) = observe(|| session_nested(&bank, grant, |control, _| {
            closed = Some(control.with_allocated_effect(demand, work, |control, effect| control.with_retirement::<_, ValueError>(grant, |retirement| Ok(receiver.close_step(retirement, effect)))));
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok::<(), ValueError>(()), work: 0 })
        }));
        let RetainedWorkPoll::Complete(turn) = closed.unwrap().unwrap().expect("receiver close admitted").unwrap() else { panic!("receiver close pending") };
        bank.post(turn.result.unwrap().progress(), grant, heap);
    }
    assert!(receiver.terminal_is_empty());
    let mut returned = None;
    for _ in 0..256 {
        if source.terminal_is_empty() { break; }
        let loan = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: source.next_take_copy_byte_demand().unwrap(), maximum_capacity_bytes: source.next_take_capacity_byte_demand(grant.maximum_copy_bytes).unwrap(), maximum_release_bytes: source.next_take_release_byte_demand().unwrap(), maximum_depth: source.next_take_depth_demand().unwrap() };
        let work = source.next_take_work_demand(4096).unwrap();
        drive_reply(loan, work, |result| result.as_ref().map_or_else(|error: &OriginalRetirementFailure| error.retained_progress(), |step: &RetainedCloneStep| step.progress()), |effect: &mut RetainedAllocationEffect<'_>, reply, recover| {
            if recover { source.recover_take_authority_into(&mut returned, 4096, effect, reply) } else { source.take_authority_into(&mut returned, 4096, effect, reply) }
        }).result.unwrap();
    }
    assert!(source.terminal_is_empty());
    let read = returned.expect("original issuer read returned");
    assert_eq!(read.lease_identity(), Some(identity));
    assert!(read.return_to_registry());
    if registry.has_returned() {
        let value = registry.try_take(identity.1, identity.2).unwrap().downcast::<Din4108Snapshot>().ok().unwrap();
        assert!(Arc::ptr_eq(&value, &snapshot));
    }
    assert!(registry.terminal_is_empty());
}
