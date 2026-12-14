use super::*;
#[path = "🧸️fixtures.rs"]
mod fixtures;
use fixtures::*;
use std::sync::atomic::{AtomicUsize, Ordering};

#[semio_framework_async_macros::async_test]
async fn populated_cache_retires_its_concrete_value_layouts() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};

    let mut cache = InferenceCache::new(InferenceCacheConfig { enabled: true, ..Default::default() }).await;
    cache.insert(DepHash([1; 32]), 7u64, 8);
    cache.insert(DepHash([2; 32]), vec![String::from("typed value")], 128);
    let mut owned = ControlledRetirement::new(cache).ok().expect("typed cache retirement");
    let stock = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(13), Generation(1), stock, || Some(1), 1000, 1 << 20);
    for _ in 0..1024 {
        if owned.terminal_is_empty() {
            break;
        }
        let demand = owned.next_demand(4096).expect("concrete cache retirement demand");
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: demand.copy_bytes,
            maximum_capacity_bytes: demand.capacity_bytes,
            maximum_release_bytes: demand.release_bytes,
            maximum_depth: demand.depth,
        };
        caller.retirement_turn(grant, |cx| {
            let (turn, work) = cx.with_original_effect(grant, |_, effect| owned.step(4096, effect))?.expect("original cache retirement effect");
            cx.consume_fuel(work.try_into().expect("work fits u64"));
            if let RetainedWorkPoll::Complete(turn) = turn {
                cx.consume_retained(turn.result.expect("concrete cache retirement turn").progress())?;
            }
            Ok(())
        }).expect("admitted cache retirement turn");
    }
    assert!(owned.terminal_is_empty(), "both layouts must close under their own exact quote");
    caller.retire(stock);
}

#[semio_framework_async_macros::async_test]
async fn clear_drops_every_entry_and_resets_used_bytes() {
    let mut cache = InferenceCache::new(InferenceCacheConfig { enabled: true, ..Default::default() }).await;
    let _ = infer_field::<DagSnapshot, WeightSum>(&base_snapshot().await, Some(&mut cache));
    assert!(!cache.entries.is_empty());
    cache.clear().await;
    assert!(cache.entries.is_empty());
    assert_eq!(cache.used_bytes, 0);
}
//#endregion 🧪️Config

#[semio_framework_async_macros::async_test]
async fn original_stepped_cancel_retains_finished_rows_and_closes_pending_before_source(){
 let fixture=stepped_fixture();let snapshot=SlowSnapshot::from_fixture(&fixture);let mut cursor=InferenceCursor::new();let mut values=InferenceValues::new();let(mut caller,grant)=original_inference_fixture_caller(1);
 for turn in 0..10000{
  let report=caller.turn(grant,|cx|Ok(infer_field_step::<SlowSnapshot,SlowWeightSum>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap().unwrap();assert!(!report.done);assert!(turn<9999);
  if cursor.completed()==1&&cursor.pending.is_some(){break}
 }
 cursor.cancel();assert!(cursor.is_cancelled());assert_eq!(snapshot.cancelled.load(Ordering::SeqCst),1);let finished:BTreeMap<String,i64>=serde_json::from_value(fixture["cancelledValues"].clone()).unwrap();assert_eq!(stepped_projection(&snapshot,&values),finished);
 let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(grant,|cx|Ok(infer_field_step::<SlowSnapshot,SlowWeightSum>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap());assert!(matches!(result,Err(InferenceWorkFailure::Driver(InferenceError::Cancelled))));assert_eq!((born,freed),(0,0));
 caller.cancel().cancel().await;close_stepped(&mut caller,grant,&mut cursor,&mut values);caller.retire(grant);assert!(values.terminal_is_empty());
 let before=snapshot.computes.load(Ordering::SeqCst);let(resumed,_,_)=run_stepped(&snapshot,None,1);assert_eq!(resumed,expected_values(&fixture));assert_eq!(snapshot.computes.load(Ordering::SeqCst)-before,fixture["resumeComputes"].as_u64().unwrap()as usize);
}

#[semio_framework_async_macros::async_test]
async fn the_cache_never_exceeds_its_budget_evicts_least_recently_used_first_and_reconciles_a_re_insert() {
    let mut cache = InferenceCache::new(InferenceCacheConfig { enabled: true, budget_bytes: 100, record_stats: true, ..Default::default() }).await;
    let key = |name: &str| DepHash::root("test.cache", 1, name.as_bytes());
    cache.insert(key("a"), 1_i64, 40);
    cache.insert(key("b"), 2_i64, 40);
    assert_eq!(cache.get::<i64>(key("a")), Some(1), "a hit refreshes recency");
    cache.insert(key("c"), 3_i64, 40);
    assert_eq!(cache.get::<i64>(key("b")), None, "the least recently used entry is the one evicted");
    assert_eq!((cache.get::<i64>(key("a")), cache.get::<i64>(key("c"))), (Some(1), Some(3)));
    assert_eq!(cache.used_bytes(), 80);
    cache.insert(key("a"), 9_i64, 50);
    assert_eq!((cache.used_bytes(), cache.len()), (90, 2), "re-inserting a key replaces its accounting");
    assert_eq!(cache.get::<i64>(key("a")), Some(9));
    cache.insert(key("huge"), 0_i64, 101);
    assert_eq!(cache.get::<i64>(key("huge")), None, "an entry above the whole budget is never stored");
    assert!(cache.used_bytes() <= 100);
    assert_eq!(cache.get::<String>(key("a")), None, "another value type under the same hash is a miss, never a mis-cast");
    assert_eq!(cache.stats().await.evictions, 1);
}

#[semio_framework_async_macros::async_test]
async fn original_inferred_source_binding_preserves_actual_caller_before_unfunded_plan(){
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎟️caller/🔣️.json")).unwrap();let p=&law["caller"];let v=p["sourceGrant"].as_array().unwrap();let source=RetainedCloneGrant{maximum_items:v[0].as_u64().unwrap()as usize,maximum_copy_bytes:v[1].as_u64().unwrap()as usize,maximum_capacity_bytes:v[2].as_u64().unwrap()as usize,maximum_release_bytes:v[3].as_u64().unwrap()as usize,maximum_depth:v[4].as_u64().unwrap()as usize};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(p["operation"].as_u64().unwrap()),Generation(p["generation"].as_u64().unwrap()),source,||Some(1),p["deadlineUs"].as_u64().unwrap(),p["fuel"].as_u64().unwrap());let snapshot=base_snapshot().await;let original=&snapshot as*const _ as usize;let mut cursor=InferenceCursor::new();let mut values=InferenceValues::new();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
 for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(denied,|cx|Ok(infer_field_step::<DagSnapshot,WeightSum>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap());let step=result.unwrap();assert_eq!(step.fuel_used,0);assert_eq!((born,freed),(0,0));assert_eq!(caller.receipt(),Default::default());assert!(cursor.original_caller.is_none()&&cursor.plan.is_none()&&values.is_empty());}
 let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(grant,|cx|Ok(infer_field_step::<DagSnapshot,WeightSum>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap());assert_eq!(result.unwrap().fuel_used,1);assert_eq!((born,freed),(0,0));assert_eq!(caller.receipt(),RetainedCloneProgress{copied_items:1,..Default::default()});assert_eq!(cursor.original_caller,Some((961,13,original)));assert!(cursor.plan.is_none()&&values.is_empty());
 let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(grant,|cx|Ok(infer_field_step::<DagSnapshot,WeightSum>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap());let failure=result.unwrap_err();assert_eq!((born,freed),(0,0));assert_eq!(caller.receipt(),Default::default());assert!(matches!(&failure,InferenceWorkFailure::Original(original) if original.primary_value().unwrap().kind==semio_framework_value::ValueRefusalKind::UnsupportedOwner));assert_eq!(cursor.original_caller,Some((961,13,original)));assert!(cursor.plan.is_none()&&values.is_empty());drop(failure);
 assert!(!caller.turn(grant,|cx|Ok(cursor.close_original_plan_step(cx))).unwrap().unwrap());assert!(caller.turn(grant,|cx|Ok(cursor.close_original_plan_step(cx))).unwrap().unwrap());caller.retire(source);let(_,born,freed)=semio_framework_trace_memory_testing::observe_backing(||drop((cursor,values)));assert_eq!((born,freed),(0,0));
}

#[semio_framework_async_macros::async_test]
async fn original_inferred_graph_planning_quotes_each_borrowed_source_and_page(){
 use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧭️plan/🔣️.json")).unwrap();let snapshot=OriginalPlanSnapshot{nodes:serde_json::from_value(law["nodes"].clone()).unwrap(),links:serde_json::from_value(law["links"].clone()).unwrap()};
 let original=snapshot.nodes.as_ptr();let link_original=snapshot.links.as_ptr();let expected:Vec<String>=serde_json::from_value(law["expected"].clone()).unwrap();
 for stop in [0usize,1,13,31,83,usize::MAX]{
  let(mut caller,source)=original_inference_fixture_caller(1);let mut cursor=InferenceCursor::new();let mut values=InferenceValues::new();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};let(mut turns,mut births,mut releases)=(0usize,0usize,0usize);
  loop{
   if turns==stop{cursor.cancel();caller.cancel().cancel().await;break}
   let position=cursor.original_plan().map(OriginalInferencePlan::position);let demand=cursor.original_plan().map(|plan|plan.demands::<OriginalPlanSnapshot,OriginalPlanField>(&snapshot,&snapshot).unwrap()).unwrap_or(semio_framework_value::RetirementDemand{depth:1,..Default::default()});
   let mut denials=vec![RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}];if demand.copy_bytes!=0{denials.push(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant})}if demand.capacity_bytes!=0{denials.push(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..grant})}
   for denied in denials{let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(denied,|cx|Ok(infer_field_step::<OriginalPlanSnapshot,OriginalPlanField>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap());assert_eq!(result.unwrap().fuel_used,0);assert_eq!((born,freed),(0,0));assert_eq!(caller.receipt(),RetainedCloneProgress::default());assert_eq!(cursor.original_plan().map(OriginalInferencePlan::position),position);}
   let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(grant,|cx|Ok(infer_field_step::<OriginalPlanSnapshot,OriginalPlanField>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap());
   let receipt=caller.receipt();assert_eq!(born,receipt.retained_capacity_bytes);assert_eq!(freed,receipt.released_bytes);births+=born;releases+=freed;assert!(receipt.fits(grant));turns+=1;assert!(turns<10000);
   match result{Ok(report)=>{assert!(report.fuel_used<=1);if cursor.original_plan().is_some_and(OriginalInferencePlan::complete){break}},Err(error)=>panic!("original graph planning refused: {error:?}")}
  }
  assert_eq!(snapshot.nodes.as_ptr(),original);assert_eq!(snapshot.links.as_ptr(),link_original);assert!(values.is_empty());
  if stop==usize::MAX{let plan=cursor.original_plan().unwrap();assert_eq!((0..plan.len()).map(|i|snapshot.nodes[plan.source_ordinal(i).unwrap()].clone()).collect::<Vec<_>>(),expected);assert_eq!(plan.edge_count(),law["expectedDistinctEdges"].as_u64().unwrap()as usize);assert_eq!(plan.cyclic_start(),5);}
  for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(denied,|cx|Ok(cursor.close_original_plan_step(cx))).unwrap());assert_eq!(result.unwrap(),cursor.original_caller.is_none());assert_eq!((born,freed),(0,0));assert_eq!(caller.receipt(),RetainedCloneProgress::default());}
  loop{
   if let Some(plan)=cursor.original_plan(){let demand=plan.close_demands().unwrap();let position=plan.position();let mut denied=vec![];for body in [0,1,3]{if body<demand.copy_bytes{denied.push(RetainedCloneGrant{maximum_copy_bytes:body,..grant})}}if demand.release_bytes!=0{denied.push(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..grant})}for denied in denied{let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(denied,|cx|Ok(cursor.close_original_plan_step(cx))).unwrap());assert!(!result.unwrap());assert_eq!((born,freed),(0,0));assert_eq!(caller.receipt(),RetainedCloneProgress::default());assert_eq!(cursor.original_plan().unwrap().position(),position);}}
   let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(grant,|cx|Ok(cursor.close_original_plan_step(cx))).unwrap());let receipt=caller.receipt();assert_eq!(born,receipt.retained_capacity_bytes);assert_eq!(freed,receipt.released_bytes);births+=born;releases+=freed;if result.unwrap(){break}}
  assert_eq!(births,releases);assert!(cursor.original_plan().is_none()&&cursor.original_caller.is_none());caller.retire(source);let(_,born,freed)=semio_framework_trace_memory_testing::observe_backing(||drop((cursor,values)));assert_eq!((born,freed),(0,0));
 }
}


#[semio_framework_async_macros::async_test]
async fn original_inferred_source_scope_refuses_foreign_root_with_same_business_identity(){
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueRefusalKind};
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎟️caller/🔣️.json")).unwrap();let declared=&law["caller"];let raw=law["sourceIdentity"]["nativeStock"].as_array().unwrap();let stock=RetainedCloneGrant{maximum_items:raw[0].as_u64().unwrap()as usize,maximum_copy_bytes:raw[1].as_u64().unwrap()as usize,maximum_capacity_bytes:raw[2].as_u64().unwrap()as usize,maximum_release_bytes:raw[3].as_u64().unwrap()as usize,maximum_depth:raw[4].as_u64().unwrap()as usize};
 let operation=OperationId(declared["operation"].as_u64().unwrap());let generation=Generation(declared["generation"].as_u64().unwrap());let deadline=declared["deadlineUs"].as_u64().unwrap();let fuel=law["sourceIdentity"]["nativeFuel"].as_u64().unwrap();let snapshot=base_snapshot().await;let mut cursor=InferenceCursor::new();let mut values=InferenceValues::new();
 let mut caller=OriginalJobFixtureCaller::admit(operation,generation,stock,original_inference_scope_clock,deadline,fuel);
 let metadata=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
 let first=caller.turn(metadata,|cx|Ok(infer_field_step::<DagSnapshot,WeightSum>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap().unwrap();assert_eq!(first.fuel_used,1);
 let mut foreign=OriginalJobFixtureCaller::admit(operation,generation,stock,original_inference_scope_clock,deadline,fuel);
 let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||foreign.turn(metadata,|cx|Ok(infer_field_step::<DagSnapshot,WeightSum>(&snapshot,&snapshot,None,&mut cursor,&mut values,cx))).unwrap());let failure=result.unwrap_err();assert!(matches!(&failure,InferenceWorkFailure::Original(original)if original.primary_value().unwrap().kind==ValueRefusalKind::InvariantViolated));assert_eq!((born,freed),(0,0));assert_eq!(foreign.receipt(),RetainedCloneProgress::default());assert!(values.is_empty());drop(failure);foreign.retire(stock);
 assert!(!caller.turn(metadata,|cx|Ok(cursor.close_original_plan_step(cx))).unwrap().unwrap());assert!(caller.turn(metadata,|cx|Ok(cursor.close_original_plan_step(cx))).unwrap().unwrap());assert!(cursor.original_scope.is_none()&&cursor.original_caller.is_none());caller.retire(stock);
}

