//! 🏛️ Original Kernel receiving laws retain actual runtime ownership and paid turn protocol.
use super::*;
use semio_framework_value::RetainedCloneProgress;
#[test]
fn original_actor_wire_refusals_preserve_exact_original_backing_without_heap(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/📄️checkpoint/🔣️.json")).unwrap();let mut input=receiving_input();input.operation=law["invalidOriginalOperation"].as_u64().unwrap();let budget=crate::lane_defaults::budget_for(crate::Lane::Interactive);let turn=crate::TurnGrant{actor:crate::ActorId(7),shard:crate::ShardId(0),budget,retained:input,loan:receiving_loan(input),envelopes:Vec::new()};let decision=crate::Decision{run:vec![turn.clone()],wake_at:None};let sentinel:Vec<u8>=serde_json::from_value(law["wireOutputSentinel"].clone()).unwrap();let mut output=Vec::with_capacity(256);output.extend_from_slice(&sentinel);let pointer=output.as_ptr();let original=(output.len(),output.capacity());
 macro_rules! producer{($producer:expr)=>{let(result,physical)=heap(||semio_framework_async::poll::resolve_ready($producer.pack_encode(&mut output)));assert_eq!(physical,(0,0));assert_eq!(result.unwrap_err().to_string(),law["wireRefusal"].as_str().unwrap());assert_eq!(output,sentinel);assert_eq!(output.as_ptr(),pointer);assert_eq!((output.len(),output.capacity()),original);assert_eq!(*turn.original_input(),input);};}
 producer!(turn);producer!(decision);
}
#[semio_framework_async_macros::async_test]
async fn original_actor_zero_spend_replay_cannot_return_authority_for_a_new_issued_epoch(){
 let law=receiving_law();let input=receiving_input();let mut kernel=crate::Kernel::new(crate::ShardKind::Native,2,0,1).await;let actor=receiving_actor(&mut kernel,input).await;
 assert!(kernel.tick(0).await.run.is_empty());let entry=&kernel.scheduler.actors[&actor];assert_eq!(kernel.retained_turn(actor).unwrap(),input);assert!(entry.issued.is_none());assert!(!entry.returned);
 receiving_submit(&mut kernel,actor,1).await;let first=kernel.tick(1).await.run.pop().unwrap();assert_eq!(first.original_input().epoch,law["zeroSpend"]["firstEpoch"].as_u64().unwrap());let spent=serde_json::from_value(law["zeroSpend"]["spent"].clone()).unwrap();let result=receiving_result(*first.original_input(),spent);kernel.complete(actor,&result,2).await.unwrap();
 assert!(kernel.tick(3).await.run.is_empty());let entry=&kernel.scheduler.actors[&actor];assert_eq!(kernel.retained_turn(actor).unwrap(),input);assert!(entry.issued.is_none());assert!(entry.returned);
 receiving_submit(&mut kernel,actor,2).await;let second=kernel.tick(4).await.run.pop().unwrap();assert_eq!(second.original_input().epoch,law["zeroSpend"]["secondEpoch"].as_u64().unwrap());assert_eq!(second.original_input().grant,input.grant);let before=serde_json::to_value(&kernel.actors[&actor].metrics).unwrap();let pointer=result.effects.as_ptr();let(refusal,physical)=heap(||semio_framework_async::poll::resolve_ready(kernel.complete(actor,&result,5)));assert_eq!(physical,(0,0));assert_eq!(refusal.unwrap_err().to_string(),law["receiptRefusal"].as_str().unwrap());assert_eq!(result.effects.as_ptr(),pointer);assert_eq!(serde_json::to_value(&kernel.actors[&actor].metrics).unwrap(),before);assert_eq!(kernel.scheduler.actors[&actor].issued,Some(*second.original_input()));let (actual,held)=kernel.original_call_receiving(actor).unwrap();assert_eq!(actual,spent);assert_eq!(held.unwrap().input,result.retained_receipt.input);assert!(kernel.tick(6).await.run.is_empty());assert!(kernel.complete(actor,&receiving_result(*second.original_input(),spent),7).await.is_err());
}

#[semio_framework_async_macros::async_test]
async fn original_actor_epoch_overflow_refuses_before_removing_the_original_envelope(){
 let law=receiving_law();let input=RetainedTurnInput{epoch:law["overflow"]["epoch"].as_str().unwrap().parse().unwrap(),..receiving_input()};let mut kernel=crate::Kernel::new(crate::ShardKind::Native,2,0,1).await;let actor=receiving_actor(&mut kernel,input).await;
 receiving_submit(&mut kernel,actor,1).await;let first=kernel.tick(1).await.run.pop().unwrap();assert_eq!(*first.original_input(),input);let result=receiving_result(*first.original_input(),Default::default());kernel.complete(actor,&result,2).await.unwrap();receiving_submit(&mut kernel,actor,2).await;let entry=&kernel.scheduler.actors[&actor];let prior=(kernel.retained_turn(actor).unwrap(),entry.issued,entry.returned,entry.mailbox.len());assert_eq!(prior.3,1);
 for time in [3,4]{assert!(kernel.tick(time).await.run.is_empty());let entry=&kernel.scheduler.actors[&actor];assert_eq!((kernel.retained_turn(actor).unwrap(),entry.issued,entry.returned,entry.mailbox.len()),prior);}
}
fn heap<T>(body:impl FnOnce()->T)->(T,(usize,usize)){let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(body);(value,(heap.requested_bytes,heap.released_bytes))}

fn receiving_law()->serde_json::Value{serde_json::from_str(include_str!("../../🎟️retained-turn/🫴️receiving/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn receiving_input()->RetainedTurnInput{let law:serde_json::Value=serde_json::from_str(include_str!("../../🎟️retained-turn/📃️policy/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();serde_json::from_value(law["input"].clone()).unwrap()}
fn receiving_loan(input:RetainedTurnInput)->OriginalActorTurnLoan{OriginalActorTurnLoan{retained_policy:input.grant,work_fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us}}
fn receiving_result(input:RetainedTurnInput,spent:RetainedCloneProgress)->crate::TurnResult{crate::TurnResult{retained_receipt:input.return_original(spent,spent.copied_items as u64).unwrap(),ui_patches:Vec::new(),effects:vec![81],command_ingress:Vec::new(),cold_pair_ingress:Default::default(),lifecycle_receipt:None,ui_patch_receipt:None,next_wake:None,status:crate::TurnStatus::Idle,usage:crate::Usage{fuel:100,wall_us:50,memory_bytes:1024}}}
async fn receiving_actor(kernel:&mut crate::Kernel,input:RetainedTurnInput)->crate::ActorId{let package=crate::PackageId("original-receiving".into());kernel.activate(package.clone(),7,crate::ActorKind::PluginApp{plugin:package,app_id:"original".into(),instance_id:0},crate::Lane::Interactive,None,crate::ActivationEvent::Manual,input,receiving_loan(input)).await}
async fn receiving_submit(kernel:&mut crate::Kernel,actor:crate::ActorId,seq:u64){let envelope=crate::Envelope{to:actor,from:crate::Origin::Kernel,lane:crate::Lane::Interactive,seq,deadline_ms:None,coalesce:None,cancel_of:None,payload:crate::Payload::Event{bytes:vec![1]}};assert_ne!(kernel.submit(&envelope).await,crate::Backpressure::Rejected)}

#[semio_framework_async_macros::async_test]
async fn original_actor_unissued_completion_refuses_before_metrics_and_preserves_result(){
 let law=receiving_law();let input=receiving_input();let mut kernel=crate::Kernel::new(crate::ShardKind::Native,2,0,1).await;let actor=receiving_actor(&mut kernel,input).await;let result=receiving_result(input,Default::default());let pointer=result.effects.as_ptr();let before=serde_json::to_value(&kernel.actors[&actor].metrics).unwrap();let status=kernel.actors[&actor].status.clone();let(refused,physical)=heap(||semio_framework_async::poll::resolve_ready(kernel.complete(actor,&result,1)));assert_eq!(serde_json::to_value([physical.0,physical.1]).unwrap(),law["refusalHeap"]);assert_eq!(refused.unwrap_err().to_string(),law["unissuedRefusal"].as_str().unwrap());assert_eq!(serde_json::to_value(&kernel.actors[&actor].metrics).unwrap(),before);assert_eq!(kernel.actors[&actor].status,status);assert_eq!(result.effects.as_ptr(),pointer);assert_eq!(result.retained_receipt.input,input);
}

#[semio_framework_async_macros::async_test]
async fn original_actor_issued_turn_refuses_forgery_and_duplicate_then_conserves_every_axis(){
 let law=receiving_law();let input=receiving_input();let mut kernel=crate::Kernel::new(crate::ShardKind::Native,2,0,1).await;let actor=receiving_actor(&mut kernel,input).await;receiving_submit(&mut kernel,actor,1).await;let first=kernel.tick(1).await.run.pop().unwrap();assert_eq!(*first.original_input(),input);receiving_submit(&mut kernel,actor,2).await;assert_eq!(serde_json::to_value(kernel.tick(2).await.run.is_empty()).unwrap(),law["blockedWhileIssued"]);
 let spent:RetainedCloneProgress=serde_json::from_value(law["spent"][0].clone()).unwrap();let result=receiving_result(*first.original_input(),spent);let pointer=result.effects.as_ptr();let before=serde_json::to_value(&kernel.actors[&actor].metrics).unwrap();let status=kernel.actors[&actor].status.clone();
 for axis in 0..13{let mut refused_kernel=crate::Kernel::new(crate::ShardKind::Native,2,0,1).await;let refused_actor=receiving_actor(&mut refused_kernel,input).await;receiving_submit(&mut refused_kernel,refused_actor,1).await;refused_kernel.tick(1).await;let refused_before=serde_json::to_value(&refused_kernel.actors[&refused_actor].metrics).unwrap();let refused_status=refused_kernel.actors[&refused_actor].status.clone();let mut forged=result.clone();match axis{0=>forged.retained_receipt.input.operation+=1,1=>forged.retained_receipt.input.generation+=1,2=>forged.retained_receipt.input.epoch+=1,3=>forged.retained_receipt.input.grant.maximum_items+=1,4=>forged.retained_receipt.input.grant.maximum_copy_bytes+=1,5=>forged.retained_receipt.input.grant.maximum_capacity_bytes+=1,6=>forged.retained_receipt.input.grant.maximum_release_bytes+=1,7=>forged.retained_receipt.input.grant.maximum_depth+=1,8=>forged.retained_receipt.remaining.maximum_items+=1,9=>forged.retained_receipt.remaining.maximum_copy_bytes+=1,10=>forged.retained_receipt.remaining.maximum_capacity_bytes+=1,11=>forged.retained_receipt.remaining.maximum_release_bytes+=1,_=>forged.retained_receipt.remaining.maximum_depth+=1};let original=forged.effects.as_ptr();let(refused,physical)=heap(||semio_framework_async::poll::resolve_ready(refused_kernel.complete(refused_actor,&forged,3)));assert_eq!(serde_json::to_value([physical.0,physical.1]).unwrap(),law["refusalHeap"]);assert_eq!(refused.unwrap_err().to_string(),law["receiptRefusal"].as_str().unwrap());assert_eq!(forged.effects.as_ptr(),original);assert_eq!(serde_json::to_value(&refused_kernel.actors[&refused_actor].metrics).unwrap(),refused_before);assert_eq!(refused_kernel.actors[&refused_actor].status,refused_status);let(raw,held)=refused_kernel.original_call_receiving(refused_actor).unwrap();assert_eq!(raw,forged.retained_receipt.spent);assert_eq!(*held.unwrap(),OriginalActorGuestReturn{input:forged.retained_receipt.input,spent:forged.retained_receipt.spent,work_units_spent:forged.retained_receipt.work_units_spent,claimed_remaining:Some(forged.retained_receipt.remaining),claimed_remaining_fuel:Some(forged.retained_receipt.remaining_fuel)});assert!(refused_kernel.tick(4).await.run.is_empty());assert!(refused_kernel.complete(refused_actor,&result,5).await.is_err());}
 kernel.complete(actor,&result,4).await.unwrap();assert_eq!(result.effects.as_ptr(),pointer);let accepted=serde_json::to_value(&kernel.actors[&actor].metrics).unwrap();let duplicate=kernel.complete(actor,&result,5).await;assert_eq!(serde_json::to_value(duplicate.is_err()).unwrap(),law["duplicateRefused"]);assert_eq!(serde_json::to_value(&kernel.actors[&actor].metrics).unwrap(),accepted);let second=kernel.tick(6).await.run.pop().unwrap();assert_eq!(second.original_input().operation,input.operation);assert_eq!(second.original_input().generation,input.generation);assert_eq!(serde_json::to_value(second.original_input().epoch).unwrap(),law["epochs"][1]);assert_eq!(serde_json::to_value(second.original_input().grant).unwrap(),law["remaining"][0]);assert_eq!(serde_json::to_value(&kernel.actors[&actor].metrics).unwrap(),accepted);let spent:RetainedCloneProgress=serde_json::from_value(law["spent"][1].clone()).unwrap();let result=receiving_result(*second.original_input(),spent);assert_eq!(serde_json::to_value(result.retained_receipt.remaining).unwrap(),law["remaining"][1]);kernel.complete(actor,&result,8).await.unwrap();receiving_submit(&mut kernel,actor,3).await;assert_eq!(serde_json::to_value(kernel.tick(9).await.run.is_empty()).unwrap(),law["exhaustedNotReissued"]);
}
#[semio_framework_async_macros::async_test]
async fn original_actor_lane_policy_preserves_supplied_retained_input_without_heap_or_renewal(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🎟️retained-turn/📃️policy/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let input:RetainedTurnInput=serde_json::from_value(law["input"].clone()).unwrap();let pointer=&input as*const _;
 for lane in [crate::Lane::Interactive,crate::Lane::UserVisible,crate::Lane::Background,crate::Lane::Maintenance]{
  let(budget,measured)=heap(||crate::lane_defaults::budget_for(lane));assert_eq!(measured,(0,0));let(scaled,measured)=heap(||semio_framework_async::poll::resolve_ready(budget.scaled(0.125)));assert_eq!(measured,(0,0));assert!(scaled.fuel<budget.fuel);
  let mut kernel=crate::Kernel::new(crate::ShardKind::Native,2,0,1).await;let package=crate::PackageId("original-lane-policy".into());let actor=kernel.activate(package.clone(),7,crate::ActorKind::PluginApp{plugin:package,app_id:"original".into(),instance_id:0},lane,None,crate::ActivationEvent::Manual,input,receiving_loan(input)).await;kernel.scheduler.set_throttle(actor,0.125).await;receiving_submit(&mut kernel,actor,1).await;let turn=kernel.tick(1).await.run.pop().unwrap();assert_eq!(*turn.original_input(),input);assert_eq!(turn.budget,scaled);let wire=crate::TurnGrant{envelopes:Vec::new(),..turn.clone()};let mut packed=Vec::with_capacity(256);let backing=packed.as_ptr();let(result,measured)=heap(||semio_framework_async::poll::resolve_ready(wire.pack_encode(&mut packed)));result.unwrap();assert_eq!(measured,(0,0));assert_eq!(packed.as_ptr(),backing);let mut cursor=0;let(decoded,measured)=heap(||semio_framework_async::poll::resolve_ready(crate::TurnGrant::pack_decode(&packed,&mut cursor)));assert_eq!(measured,(0,0));assert_eq!(decoded.unwrap(),wire);assert_eq!(cursor,packed.len());assert_eq!(&input as*const _,pointer);
  let original=turn.original_input().return_original(RetainedCloneProgress{copied_items:1,..Default::default()},1).unwrap();assert_eq!(original.remaining.maximum_items,input.grant.maximum_items-1);assert_eq!(original.remaining.maximum_copy_bytes,input.grant.maximum_copy_bytes);assert_eq!(original.remaining.maximum_capacity_bytes,input.grant.maximum_capacity_bytes);assert_eq!(original.remaining.maximum_release_bytes,input.grant.maximum_release_bytes);assert_eq!(original.remaining.maximum_depth,input.grant.maximum_depth);
 }
}

fn wire_producer_retained_turn()->RetainedTurnInput{let value:serde_json::Value=serde_json::from_str(include_str!("../../🧬️ownership/🧪️tests/🎟️input.json")).unwrap();let number=|name:&str|value[name].as_u64().unwrap();RetainedTurnInput{operation:number("operation"),generation:number("generation"),epoch:number("epoch"),work:OriginalActorTurnWork{clock_binding:number("clockBinding"),absolute_deadline_us:number("deadlineUs"),fuel:number("fuel")},grant:semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:262144,maximum_depth:64}}}
    #[semio_framework_async_macros::async_test]
    async fn original_actor_wire_producers_retain_invalid_original_input_and_output() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../📄️checkpoint/🔣️.json")).unwrap();
        let mut original = wire_producer_retained_turn();
        original.operation = fixture["invalidOriginalOperation"].as_u64().unwrap();
        let budget = lane_defaults::budget_for(Lane::Interactive);
        let grant = TurnGrant { actor: ActorId(7), shard: ShardId(0), budget, retained: original, loan:OriginalActorTurnLoan{retained_policy:original.grant,work_fuel:original.work.fuel,deadline_us:original.work.absolute_deadline_us}, envelopes: Vec::new() };
        let decision = Decision { run: vec![grant.clone()], wake_at: None };
        let mut output = Vec::with_capacity(256);
        let sentinel: Vec<u8> = serde_json::from_value(fixture["wireOutputSentinel"].clone()).unwrap();
        output.extend_from_slice(&sentinel);
        let pointer = output.as_ptr();
        for result in [grant.pack_encode(&mut output).await, decision.pack_encode(&mut output).await] {
            let error = result.unwrap_err();
            assert_eq!(error.to_string(), fixture["wireRefusal"].as_str().unwrap());
            assert_eq!(output, sentinel);
            assert_eq!(output.as_ptr(), pointer);
            assert_eq!(grant.retained, original);
        }
    }



/// 🧭 Observing close readiness never issues or changes an actor Source.
#[semio_framework_async_macros::async_test]
async fn close_readiness_reports_the_real_scheduler_frontier_without_issuing() {
    use crate::OriginalActorCloseReadiness as R;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("close-readiness.json")).unwrap();
    let mut observed = Vec::new();
    let mut kernel = crate::Kernel::new(crate::ShardKind::Native, 2, 0, 1).await;
    let label = |value| match value { R::Missing => "missing", R::Ready => "ready", R::Mailbox => "mailbox", R::Issued => "issued", R::Continuation => "continuation", R::RefusedReturn => "refused", R::Inactive => "inactive", R::NoAuthority => "no-authority" };
    observed.push(label(kernel.original_actor_close_readiness(crate::ActorId(0))));
    let input = receiving_input();
    let actor = receiving_actor(&mut kernel, input).await;
    observed.push(label(kernel.original_actor_close_readiness(actor)));
    assert_eq!(kernel.retained_turn(actor), Some(input));
    assert!(kernel.issued_original_input(actor).is_none());
    receiving_submit(&mut kernel, actor, 1).await;
    observed.push(label(kernel.original_actor_close_readiness(actor)));
    let first = kernel.tick(1).await.run.pop().unwrap();
    observed.push(label(kernel.original_actor_close_readiness(actor)));
    kernel.complete(actor, &receiving_result(*first.original_input(), Default::default()), 2).await.unwrap();
    observed.push(label(kernel.original_actor_close_readiness(actor)));
    receiving_submit(&mut kernel, actor, 2).await;
    let next = kernel.tick(3).await.run.pop().unwrap();
    let returned = crate::retained_turn::OriginalActorGuestReturn { input: *next.original_input(), spent: Default::default(), work_units_spent: 0, claimed_remaining: None, claimed_remaining_fuel: None };
    kernel.receive_original_call(actor, returned, true).unwrap();
    observed.push(label(kernel.original_actor_close_readiness(actor)));
    kernel.scheduler.set_active(actor, false).await;
    observed.push(label(kernel.original_actor_close_readiness(actor)));
    let other = receiving_actor(&mut kernel, input).await;
    receiving_submit(&mut kernel, other, 3).await;
    let issued = kernel.tick(4).await.run.pop().unwrap();
    let foreign = RetainedTurnInput { epoch: issued.original_input().epoch + 1, ..*issued.original_input() };
    assert!(kernel.complete(other, &receiving_result(foreign, Default::default()), 5).await.is_err());
    observed.push(label(kernel.original_actor_close_readiness(other)));
    let exhausted = RetainedTurnInput { work: crate::OriginalActorTurnWork { fuel: 0, ..input.work }, ..input };
    let without_fuel = receiving_actor(&mut kernel, exhausted).await;
    observed.push(label(kernel.original_actor_close_readiness(without_fuel)));
    let expected: Vec<String> = serde_json::from_value(fixture["states"].clone()).unwrap();
    assert_eq!(observed, expected);
}
