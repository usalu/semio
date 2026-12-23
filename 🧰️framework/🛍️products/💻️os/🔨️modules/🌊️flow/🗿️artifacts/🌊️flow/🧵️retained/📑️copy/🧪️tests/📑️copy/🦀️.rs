//! 🧪️ Selected typed Flow copies preserve canonical payloads and exact rooted ownership.

use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use crate::retained_laws::field_tests::{observe_step,Stepper};
impl<R: RetireOwned + Send + Sync + 'static, T: Copy> Stepper for CopyCursor<R, T> { fn poll(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.close_step(body, effect) } }

//#region 🧪️RootAuthority
fn normal<R:RetireOwned+Send+Sync+'static,T:Copy>(cursor:&mut CopyCursor<R,T>,items:usize,body:usize)->Result<Option<usize>,ValueError>{
    let d=cursor.next_normal_demands(body)?;
    cursor.advance(RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:body,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth})
}
#[derive(Debug)]
struct Root { host_snapshot: Option<FlowHostSnapshot>, drops: Arc<AtomicUsize> }
impl Drop for Root { fn drop(&mut self) { assert!(self.host_snapshot.is_none()); self.drops.fetch_add(1, Ordering::SeqCst); } }
impl semio_framework_value::retirement::RetireOwned for Root {
    type RetirementCursor=<FlowHostSnapshot as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(mut self)->Self::RetirementCursor {self.host_snapshot.take().unwrap().retirement_seed()}
    fn retirement_birth_bytes(&self)->Option<usize> {semio_framework_value::retirement::RetireOwned::retirement_birth_bytes(self.host_snapshot.as_ref().unwrap())}
    fn controlled_retirement_supported()->bool {true}
}
fn root_factory()->Arc<dyn SnapshotRetirementFactory<Root>> {Arc::new(semio_framework_value::factory::SharedValueRetirementFactory::<Root>::default())}
fn paid<R:RetireOwned+Send+Sync+'static,T:Copy>(cursor:&CopyCursor<R,T>,copy:usize)->RetainedCloneGrant {let d=cursor.next_close_demands(copy).unwrap();RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes.max(copy),maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}

fn source() -> (SharedOriginalStorage<Root>, Arc<AtomicUsize>) {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let host_snapshot=<FlowHostSnapshot as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(fixture.get("hostSnapshot").unwrap())).unwrap();
    let drops = Arc::new(AtomicUsize::new(0));
    let storage=SharedOriginalStorage::from_cold(Root { host_snapshot: Some(host_snapshot), drops: drops.clone() });
    (storage, drops)
}
fn close<R: RetireOwned + Send + Sync + 'static, T: Copy>(cursor: &mut CopyCursor<R, T>, grant: usize) {
    cursor.begin_close();
    for _ in 0..200_000 {
        let body=grant;let grant=paid(cursor,body);let step=observe_step(cursor,body,grant).0;assert!(step.progress().fits(grant));if cursor.terminal_is_empty(){break;}assert_ne!(step.progress(),RetainedCloneProgress::default(),"exact selected-copy close grant stalled");
    }
    assert!(cursor.terminal_is_empty());
}
//#endregion 🧪️RootAuthority

//#region 🧪️CanonicalCopy
#[test]
fn flow_selected_copy_matches_serde_and_shares_unchanged_ordered_roots() {
    let vectors = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for grant in [64, 4096] {
        for case in vectors.get("cases").and_then(semio_framework_pack_json::Value::as_array).unwrap() {
            let (root, drops) = source();
            let before = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(root.get().host_snapshot.as_ref().unwrap()));
            let source_pointer = root.identity();
            let kind = case.get("kind").and_then(semio_framework_pack_json::Value::as_str).unwrap();
            let index = case.get("index").and_then(semio_framework_pack_json::Value::as_u64).unwrap() as usize;
            macro_rules! run {
                ($type:ty, $project:expr) => {{
                    let mut cursor = CopyCursor::<Root, $type>::new(root, index, $project, root_factory(),[1;32]);
                    assert_eq!(normal(&mut cursor,0,grant).unwrap(), None);
                    let atomic=cursor.next_normal_demands(0).unwrap().copy_bytes;assert_eq!(normal(&mut cursor,1,0).unwrap(),if atomic==0{Some(0)}else{None});
                    for _ in 0..200_000 {
                        assert_eq!(cursor.owned.source.as_ref().unwrap().identity(), source_pointer);
                        let bytes = normal(&mut cursor,1,grant).unwrap().unwrap();
                        assert!(bytes <= grant);
                        if cursor.complete() { break; }
                    }
                    assert!(cursor.complete());
                    let copied = cursor.take().unwrap();
                    assert_eq!(semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&copied)), *before.pointer(case.get("pointer").and_then(semio_framework_pack_json::Value::as_str).unwrap()).unwrap());
                    assert_eq!(semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(cursor.owned.source.as_ref().unwrap().get().host_snapshot.as_ref().unwrap())), before);
                    copied.retire(&mut cursor.owned.retirement);
                    std::thread::spawn(move || { close(&mut cursor, grant); }).join().unwrap();
                }};
            }
            match kind {
                "widget" => run!(Widget, |root, index| root.host_snapshot.as_ref()?.widgets.get(index)),
                "synapse" => run!(SynapseSpec, |root, index| root.host_snapshot.as_ref()?.synapses.get(index)),
                "hostSnapshot" => {
                    let mut cursor = FlowHostSnapshotCopy::new(root, index, |root, index| (index == 0).then_some(root.host_snapshot.as_ref()?), root_factory(),[1;32]);
                    while !cursor.complete() { assert!(normal(&mut cursor.cursor,1,grant).unwrap().unwrap() <= grant); }
                    let copied = cursor.take().unwrap();
                    let original = cursor.cursor.owned.source.as_ref().unwrap().get().host_snapshot.as_ref().unwrap();
                    assert_eq!(semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&copied)), before);
                    for ((left_key, left), (right_key, right)) in copied.layout.iter().zip(original.layout.iter()) {
                        assert!(std::ptr::eq(left_key, right_key) && std::ptr::eq(left, right));
                    }
                    copied.retire(&mut cursor.cursor.owned.retirement);
                    std::thread::spawn(move || close(&mut cursor.cursor, grant)).join().unwrap();
                }
                _ => panic!("unknown shared copy fixture kind"),
            }
            assert_eq!(drops.load(Ordering::SeqCst), 1);
        }
    }
}

#[test]
fn flow_selected_copy_cancellation_and_invalid_projection_preserve_root_until_close() {
    for polls in [0, 1, 4, 25, 4097] {
        let (root, drops) = source();
        let source_address=root.identity();
        let mut cursor = FlowHostSnapshotCopy::new(root, 0, |root, _| root.host_snapshot.as_ref(), root_factory(),[1;32]);
        for _ in 0..polls { normal(&mut cursor.cursor,1,64).unwrap(); }
        cursor.begin_close();
        assert!(!cursor.complete());
        assert!(cursor.take().is_none());
        let grant=paid(&cursor.cursor,1);assert_eq!(observe_step(&mut cursor.cursor,1,RetainedCloneGrant {maximum_items:0,..grant}).0.progress(),RetainedCloneProgress::default());
        assert_eq!(cursor.cursor.owned.source.as_ref().unwrap().identity(),source_address);
        std::thread::spawn(move || close(&mut cursor.cursor, 1)).join().unwrap();
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }
    let (root, drops) = source();
    let mut cursor = FlowWidgetCopy::new(root, usize::MAX, |root, index| root.host_snapshot.as_ref()?.widgets.get(index), root_factory(),[1;32]);
    assert!(normal(&mut cursor.cursor,1,1).is_err());
    assert!(normal(&mut cursor.cursor,1,1).unwrap().is_none());
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    close(&mut cursor.cursor, 1);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn flow_selected_copy_nonterminal_drop_is_guarded_without_destroying_root() {
    let (root, drops) = source();
    let mut cursor = FlowWidgetCopy::new(root, 0, |root, index| root.host_snapshot.as_ref()?.widgets.get(index), root_factory(),[1;32]);
    normal(&mut cursor.cursor,1,64).unwrap();
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(cursor))).is_err());
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    assert!(std::thread::spawn(|| {
        let (root, _) = source();
        let _cursor = FlowHostSnapshotCopy::new(root, 0, |root, _| root.host_snapshot.as_ref(), root_factory(),[1;32]);
        panic!("primary selected Flow fault");
    }).join().is_err());
}

#[test]
fn flow_selected_copy_allocation_admission_is_separate_and_never_reallocates_payload_pages() {
    let(root,drops)=source();let pointer=root.identity();let mut denied=FlowWidgetCopy::new(root,0,|root,index|root.host_snapshot.as_ref()?.widgets.get(index),root_factory(),[1;32]);let demand=denied.next_normal_demands(64).unwrap();assert!(demand.capacity_bytes>0);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:demand.capacity_bytes-1,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(result,born,freed)=crate::retained_laws::field_tests::observe(||denied.cursor.advance(grant));assert_eq!(result.unwrap(),None);assert_eq!((born,freed),(0,0));assert_eq!(denied.cursor.owned.source.as_ref().unwrap().identity(),pointer);assert_eq!(denied.allocations().reserved_bytes(),0);close(&mut denied.cursor,1);assert_eq!(drops.load(Ordering::SeqCst),1);
    let (root, drops) = source();
    let mut cursor = FlowHostSnapshotCopy::new(root, 0, |root, _| root.host_snapshot.as_ref(), root_factory(),[1;32]);
    assert_eq!(cursor.allocations().reservation_count(), 0);
    let mut maximum_reservation = std::time::Duration::ZERO;
    while !cursor.complete() {
        let previous = cursor.allocations().reservation_count();
        let started = std::time::Instant::now();
        let copied = normal(&mut cursor.cursor,1,4096).unwrap().unwrap();
        let elapsed = started.elapsed();
        if cursor.allocations().reservation_count() != previous {
            assert_eq!(copied, 0, "uninitialized reservation must not copy source bytes");
            maximum_reservation = maximum_reservation.max(elapsed);
        }
    }
    assert!(cursor.allocations().reserved_bytes() > 0);
    assert!(maximum_reservation < std::time::Duration::from_secs(1), "an admitted reservation is one allocation, not a copy");
    close(&mut cursor.cursor, 4096);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    let (root, drops) = source();
    let source = Rooted { pointer: &root.get().host_snapshot.as_ref().unwrap().schema as *const String };
    let mut task = TextTask { source, bytes: Vec::new(), reserved: false };
    let mut admission = FlowCopyAllocations::new();
    assert!(matches!(task.advance(1, &mut admission), Advance::Bytes(0)));
    let address = task.bytes.as_ptr();
    while task.bytes.len() < task.source.get().len() {
        assert!(matches!(task.advance(1, &mut admission), Advance::Bytes(1)));
        assert_eq!(address, task.bytes.as_ptr());
    }
    let mut retirement = Retirement::default();
    Box::new(task).retire(&mut retirement);
    retirement.retire_cold();
    let mut retired=CopyCursor::<Root,Widget>::new(root,0,|root,index|root.host_snapshot.as_ref()?.widgets.get(index),root_factory(),[1;32]);close(&mut retired,4096);assert_eq!(drops.load(Ordering::SeqCst),1);
}
#[test]
fn flow_selected_copy_close_refuses_subexact_capacity_and_release_without_false_progress() {
    let (root,drops)=source();let mut cursor=FlowWidgetCopy::new(root,0,|root,index|root.host_snapshot.as_ref()?.widgets.get(index),root_factory(),[1;32]);cursor.begin_close();let mut saw_capacity=false;let mut saw_release=false;let mut total=RetainedCloneProgress::default();
    for _ in 0..200_000 {
        if cursor.terminal_is_empty(){break;}
        let grant=paid(&cursor.cursor,1);let quoted=cursor.next_close_demands(1).unwrap().copy_bytes;
        if quoted>0 {assert_eq!(observe_step(&mut cursor.cursor,1,RetainedCloneGrant {maximum_copy_bytes:quoted-1,..grant}).0.progress(),RetainedCloneProgress::default());}
        if grant.maximum_capacity_bytes>0 {saw_capacity=true;assert_eq!(observe_step(&mut cursor.cursor,1,RetainedCloneGrant {maximum_capacity_bytes:grant.maximum_capacity_bytes-1,..grant}).0.progress(),RetainedCloneProgress::default());}
        if grant.maximum_release_bytes>0 {saw_release=true;assert_eq!(observe_step(&mut cursor.cursor,1,RetainedCloneGrant {maximum_release_bytes:grant.maximum_release_bytes-1,..grant}).0.progress(),RetainedCloneProgress::default());}
        let progress=observe_step(&mut cursor.cursor,1,grant).0.progress();assert!(progress.fits(grant));assert_ne!(progress,RetainedCloneProgress::default());total=total.checked_add(progress).unwrap();
    }
    assert!(cursor.terminal_is_empty()&&saw_capacity&&saw_release);assert_eq!(drops.load(Ordering::SeqCst),1);
}
//#endregion 🧪️CanonicalCopy

#[test]
fn flow_selected_copy_preserves_original_factory_through_erased_handoff(){
 fn observe<T>(operation:impl FnOnce()->T)->(T,(usize,usize)){let(value,born,freed)=crate::retained_laws::field_tests::observe(operation);(value,(born,freed))}
 let text=include_str!("../🧫️fixtures/🔣️.json");let fixture:serde_json::Value=serde_json::from_str(text).unwrap();
 for copy in fixture["factoryCustody"]["copyGrants"].as_array().unwrap(){
  let copy=copy.as_u64().unwrap()as usize;let(root,drops)=source();let factory:Arc<dyn SnapshotRetirementFactory<Root>>=root_factory();let source_address=root.identity();let mut cursor=CopyCursor::<Root,Widget>::new(root,0,|root,index|root.host_snapshot.as_ref()?.widgets.get(index),factory,[1;32]);cursor.begin_close();let mut handoff=false;
  for _ in 0..1_048_576{
   if cursor.terminal_is_empty(){break;}
   let grant=paid(&cursor,copy);let(stage,heap)=observe(||{let d=cursor.next_close_demands(copy).unwrap();(d.capacity_bytes,d.release_bytes,d.depth)});assert_eq!((heap.0,heap.1),(0,0));assert_eq!(stage,(grant.maximum_capacity_bytes,grant.maximum_release_bytes,grant.maximum_depth));
   let(step,born,freed)=observe_step(&mut cursor,copy,RetainedCloneGrant{maximum_items:0,..grant});assert_eq!(step.progress(),Default::default());assert_eq!((born,freed),(0,0));
   let was_source=cursor.owned.source.as_ref().map(|source|source.identity())==Some(source_address);let(step,born,freed)=observe_step(&mut cursor,copy,grant);assert!(step.progress().fits(grant));assert_eq!((born,freed),(step.progress().retained_capacity_bytes,step.progress().released_bytes));
   if was_source&&cursor.owned.source.is_none()&&cursor.owned.active_root_retirement.is_some(){assert!(fixture["factoryCustody"]["sameOriginalSource"].as_bool().unwrap());assert!(born>0,"the factory ticket is born under the paid close step");assert_eq!((born,freed),(step.progress().retained_capacity_bytes,step.progress().released_bytes));handoff=true;}
  }
  assert!(handoff);assert!(cursor.terminal_is_empty());assert_eq!(drops.load(Ordering::SeqCst),1);let(_,heap)=observe(||drop(cursor));assert_eq!(heap.0,0);
 }
}

#[test]
fn flow_selected_copy_normal_frames_and_cancel_match_physical_receipts(){
    struct Heap{requested_bytes:usize,released_bytes:usize}
    fn observe<T>(operation:impl FnOnce()->T)->(T,Heap){let(value,requested_bytes,released_bytes)=crate::retained_laws::field_tests::observe(operation);(value,Heap{requested_bytes,released_bytes})}
    for body in [1,3,64]{
        let(root,drops)=source();let pointer=root.identity();
        let mut cursor=FlowHostSnapshotCopy::new(root,0,|root,_|root.host_snapshot.as_ref(),root_factory(),[1;32]);
        let(mut caller,_)=semio_framework_job::StepContextOwner::new(semio_framework_job::OperationId(17),semio_framework_job::Generation(9),RetainedCloneGrant{maximum_items:1,maximum_capacity_bytes:semio_framework_job::StepContextOwner::birth_bytes(),maximum_depth:1,..Default::default()}).unwrap();
        let mut sequence=0;
        for _ in 0..200000{
            let d=cursor.next_normal_demands(body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
            for denied in [Some(RetainedCloneGrant{maximum_items:0,..grant}),(d.copy_bytes>0&&cursor.next_normal_demands(d.copy_bytes-1).unwrap().copy_bytes>d.copy_bytes-1).then(||RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant}),(d.capacity_bytes>0).then(||RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..grant}),(d.release_bytes>0).then(||RetainedCloneGrant{maximum_release_bytes:d.release_bytes-1,..grant}),Some(RetainedCloneGrant{maximum_depth:0,..grant})].into_iter().flatten(){
                let mut physical=Default::default();let mut cx=caller.context(semio_framework_job::StepBudget::new(1,u64::MAX,denied),semio_framework_job::root_cancel_token(),||Some(1),&mut sequence,&mut physical).unwrap();
                let(result,heap)=observe(||cursor.advance([1;32],&mut cx));assert!(result.unwrap().is_none());assert_eq!(cx.retained_progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cursor.cursor.owned.source.as_ref().unwrap().identity(),pointer);
            }
            let mut physical=Default::default();let mut cx=caller.context(semio_framework_job::StepBudget::new(1,u64::MAX,grant),semio_framework_job::root_cancel_token(),||Some(1),&mut sequence,&mut physical).unwrap();
            let(result,heap)=observe(||cursor.advance([1;32],&mut cx));let result=result.unwrap();let p=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));if d.copy_bytes>body{assert!(result.is_none());assert_eq!(p,Default::default());assert_eq!(cx.fuel_remaining(),1);break}assert!(result.is_some());assert_eq!(cx.fuel_remaining(),0);if cursor.complete(){break}
        }
        assert_eq!(cursor.complete(),body>=64);cursor.begin_close();
        for _ in 0..200000{if cursor.terminal_is_empty(){break}let grant=paid(&cursor.cursor,body);let(step,born,freed)=observe_step(&mut cursor.cursor,body,grant);let p=step.progress();assert_eq!((born,freed),(p.retained_capacity_bytes,p.released_bytes));}
        assert!(cursor.terminal_is_empty());assert_eq!(drops.load(Ordering::SeqCst),1);assert_eq!(observe(||drop(cursor)).1.released_bytes,0);
        caller.close_step(RetainedCloneGrant{maximum_items:1,maximum_release_bytes:semio_framework_job::StepContextOwner::birth_bytes(),maximum_depth:1,..Default::default()});assert!(caller.terminal_is_empty());drop(caller);
    }
}

#[test]
fn flow_original_snapshot_intake_contract_keeps_actual_source_through_close(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📥️intake.json")).unwrap();
 for case in corpus["cases"].as_array().unwrap(){
  let(root,drops)=source();let source_address=root.identity();
  let mut cursor=FlowHostSnapshotCopy::new(root,0,|root,_|root.host_snapshot.as_ref(),root_factory(),[1;32]);
  for _ in 0..case["cancelAfter"].as_u64().unwrap(){normal(&mut cursor.cursor,1,64).unwrap();}
  let same_source=cursor.cursor.owned.source.as_ref().unwrap().identity()==source_address;
  let intake:&mut dyn semio_framework_job::OriginalSnapshotIntake<FlowHostSnapshot>=&mut cursor;
  intake.begin_close();let denied_take=intake.take().is_some();
  let body=case["copyBytes"].as_u64().unwrap()as usize;
  for _ in 0..200_000{
   if intake.terminal_is_empty(){break;}
   let demand=intake.next_close_demands(body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(body),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   let step=semio_framework_value_clone_source_testing::drive::drive(grant,1<<20,|effect|intake.close_step(body,effect)).result.unwrap_or_else(|failure|panic!("intake close refused: {}",failure.into_value_error()));assert!(step.progress().fits(grant));assert_ne!(step.progress(),RetainedCloneProgress::default());
  }
  let terminal=intake.terminal_is_empty();let demand=intake.next_close_demands(body).unwrap();
  let concrete_body=demand.release_bytes==size_of::<FlowHostSnapshotCopy<Root>>()&&demand.depth==1;
  let actual=serde_json::json!({"sameSourceAllocation":same_source,"takeAfterClose":denied_take,"finalRootDrops":drops.load(Ordering::SeqCst),"terminalEmpty":terminal,"terminalReleaseIsConcreteBody":concrete_body});
  assert_eq!(actual,case["expected"]);
 }
}
