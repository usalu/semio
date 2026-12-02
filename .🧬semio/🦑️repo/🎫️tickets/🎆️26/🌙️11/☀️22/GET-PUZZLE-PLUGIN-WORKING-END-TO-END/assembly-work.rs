//! 🪙️ A denied original turn cannot move the Store post into a new Arc.

use semio_os_store_snapshot_clone::{OriginalPublicationAssembly, OriginalPublicationInputs};
use semio_framework_trace::observe_heap_allocations_on_this_thread;
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️snapshot-clone/📦️assembly/♻️terminal-sealer/🦀️.rs"]
mod terminal_sealer;

#[test]
fn original_empty_backing_requires_full_physical_and_work_grants() {
    use semio_framework_value::retained_clone::{OriginalEffectReply,RetainedCloneStep,with_original_invocation};
    use semio_framework_value_original_vector::OriginalVectorCursor;
    let law: serde_json::Value = serde_json::from_str(include_str!("assembly-empty-backing.json")).unwrap();
    let mut values = Vec::with_capacity(law["capacity"].as_u64().unwrap() as usize);
    values.extend(law["values"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()));
    let bytes = values.capacity() * std::mem::size_of::<u64>();
    let (mut original, mut owner, mut reply) = (Some(values), None, None);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: bytes, maximum_depth: 64 };
    let (result, work) = semio_framework_value::testing::with_effect(grant, 1, &mut None, |effect| OriginalVectorCursor::admit_into(&mut original, &mut owner, effect, OriginalEffectReply::borrow(&mut reply).unwrap()).map(drop));
    assert!(result.is_ok()); assert!(reply.take().unwrap().is_ok()); assert_eq!(work, 1); assert!(original.is_none());
    let mut owner = owner.unwrap();
    for expected in law["values"].as_array().unwrap() {
        let mut row = None; let mut reply = None;
        let (result, work) = semio_framework_value::testing::with_effect(grant, 1, &mut None, |effect| owner.take_front_into(&mut row, effect, OriginalEffectReply::borrow(&mut reply).unwrap()).map(drop));
        assert!(result.is_ok()); assert!(reply.unwrap().is_ok()); assert_eq!(work, 1); assert_eq!(row, expected.as_u64());
    }
    assert!(owner.remaining().is_empty());
    let (start, work) = semio_framework_value::testing::with_effect(grant, 1, &mut None, |effect| owner.begin_close_paid(effect));
    assert!(start.result.is_ok()); assert_eq!(work, 1);
    let demand = owner.next_demand(grant.maximum_copy_bytes).unwrap(); assert_eq!(demand.release_bytes, bytes); assert_eq!(owner.next_computational_work(grant.maximum_copy_bytes).unwrap(), law["work"].as_u64().unwrap());
    for (available, release) in [(0, bytes), (1, bytes - 1), (1, bytes)] {
        let selected = RetainedCloneGrant { maximum_release_bytes: release, ..grant }; let mut reply = None;
        let (result, work) = semio_framework_value::testing::with_effect(selected, available, &mut None, |effect| {
            let mut result = None;
            with_original_invocation(None, effect, &mut |effect| result = Some(owner.close_into(grant.maximum_copy_bytes, effect, OriginalEffectReply::borrow(&mut reply).unwrap()).map(drop))).unwrap();
            result.unwrap()
        });
        assert!(result.is_ok()); let step = reply.take().unwrap().unwrap();
        if release == bytes && available == 1 { assert!(matches!(step, RetainedCloneStep::Complete(_))); assert_eq!(step.progress().released_bytes, bytes); assert_eq!(work, 1); assert!(owner.terminal_is_empty()); }
        else { assert_eq!(step.progress(), Default::default()); assert_eq!(work, 0); assert!(!owner.terminal_is_empty()); assert_eq!(owner.next_demand(grant.maximum_copy_bytes).unwrap(), demand); }
    }
}

#[test]
fn terminal_sealer_header_is_paid_after_terminal_and_retains_identity_on_refusal() {
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
    struct Owner { terminal: bool, drops: Arc<AtomicUsize> }
    impl Drop for Owner { fn drop(&mut self) { self.drops.fetch_add(1, Ordering::SeqCst); } }
    let law: serde_json::Value = serde_json::from_str(include_str!("assembly-terminal-sealer.json")).unwrap();
    let drops = Arc::new(AtomicUsize::new(0));
    let mut slot = Some(Owner { terminal: false, drops: drops.clone() });
    let identity = slot.as_ref().unwrap() as *const Owner;
    let demand = terminal_sealer::demand::<Owner>();
    assert_eq!(demand.copy_bytes, std::mem::size_of::<Option<Owner>>());
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let (result, work) = semio_framework_value::testing::with_effect(grant, 1, &mut None, |effect| terminal_sealer::clear(&mut slot, |owner| owner.terminal, effect));
    assert!(result.is_err()); assert_eq!(work, 0); assert_eq!(slot.as_ref().unwrap() as *const Owner, identity);
    slot.as_mut().unwrap().terminal = true;
    let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
    let (result, work) = semio_framework_value::testing::with_effect(short, 1, &mut None, |effect| terminal_sealer::clear(&mut slot, |owner| owner.terminal, effect));
    assert!(matches!(result, Ok(step) if step.progress() == Default::default())); assert_eq!(work, 0); assert_eq!(slot.as_ref().unwrap() as *const Owner, identity);
    for row in law["cases"].as_array().unwrap() {
        let (result, work) = semio_framework_value::testing::with_effect(grant, row["available"].as_u64().unwrap(), &mut None, |effect| terminal_sealer::clear(&mut slot, |owner| owner.terminal, effect));
        let step = match result { Ok(step) => step, Err(_) => panic!("terminal sealer close failed") };
        if row["admitted"].as_bool().unwrap() {
            assert_eq!(work, law["work"].as_u64().unwrap() as u128); assert_eq!(step.progress().copied_items, 1); assert_eq!(step.progress().copied_bytes, demand.copy_bytes); assert!(slot.is_none()); assert_eq!(drops.load(Ordering::SeqCst), 1);
        } else {
            assert_eq!(work, 0); assert_eq!(step.progress(), Default::default()); assert_eq!(slot.as_ref().unwrap() as *const Owner, identity); assert_eq!(drops.load(Ordering::SeqCst), 0);
        }
    }
}

#[test]
fn original_assembly_requires_work_before_post_birth() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("assembly-work.json")).unwrap();
    let mut assembly = OriginalPublicationAssembly::<u8, u8>::default();
    let original = fixture["post"].as_u64().unwrap() as u8;
    let mut post = Some(original);
    let mut forward = Some(1);
    let mut inverse = Some(vec![2]);
    let (mut authority, mut mutations, mut snapshots) = (None, None, None);
    let body = 4096;
    let demand = assembly.advance_demands(None, body).unwrap();
    assert!(demand.capacity_bytes > 0);
    let grant = RetainedCloneGrant {
        maximum_items: 32, maximum_copy_bytes: body, maximum_capacity_bytes: body,
        maximum_release_bytes: body, maximum_depth: 64,
    };
    let work = fixture["work"].as_u64().unwrap();
    let ((), actual_work) = semio_framework_value::testing::with_effect(
        grant, work + 1, &mut None, |effect| {
            assert!(effect.performed(1).unwrap());
            assert_eq!(effect.remaining_work_units().unwrap(), work);
            let (result, heap) = observe_heap_allocations_on_this_thread(|| assembly.advance(
                OriginalPublicationInputs {
                    forward: &mut forward, post: &mut post, inverse: &mut inverse,
                    authority: &mut authority, mutations: &mut mutations, snapshots: &mut snapshots,
                },
                effect,
            ));
            let expected = &fixture["expected"];
            assert_eq!(post == Some(original), expected["postRetained"], "post changed without Work");
            assert_eq!(assembly.terminal_is_empty(), expected["assemblyEmpty"]);
            assert_eq!(heap.requested_bytes != 0, expected["allocated"]);
            assert!(matches!(result, Ok(None)));
            assert_eq!(forward, Some(1));
            assert_eq!(inverse, Some(vec![2]));
        },
    );
    assert_eq!(actual_work, 1);
}

#[test]
fn original_assembly_close_requires_actual_work_before_each_owned_frontier(){
    let law:serde_json::Value=serde_json::from_str(include_str!("assembly-close-work.json")).unwrap();
    let mut assembly=OriginalPublicationAssembly::<u8,u8>::default();let mut post=Some(law["post"].as_u64().unwrap() as u8);let mut forward=Some(1);let mut inverse=Some(vec![2]);let(mut authority,mut mutations,mut snapshots)=(None,None,None);
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
    let(result,work)=semio_framework_value::testing::with_effect(grant,1,&mut None,|effect|assembly.advance(OriginalPublicationInputs{forward:&mut forward,post:&mut post,inverse:&mut inverse,authority:&mut authority,mutations:&mut mutations,snapshots:&mut snapshots},effect));assert!(matches!(result,Ok(Some(_))));assert_eq!(work,1);assert!(!assembly.terminal_is_empty());
    let mut first=true;let mut denied=0;
    for _ in 0..law["maximumTurns"].as_u64().unwrap(){
        if assembly.terminal_is_empty(){break;}
        let demand=assembly.close_demands(grant.maximum_copy_bytes).unwrap().unwrap();let units=assembly.close_work_demand(grant.maximum_copy_bytes).unwrap();
        if first{assert_eq!(units,law["scalarWork"].as_u64().unwrap());first=false;}
        if units>0{
            let((turn,heap),actual)=semio_framework_value::testing::with_effect(grant,0,&mut None,|effect|observe_heap_allocations_on_this_thread(||assembly.close_step(effect)));
            assert!(matches!(turn,Ok(step) if step.progress()==Default::default()));assert_eq!(actual,law["zeroWork"]["work"].as_u64().unwrap() as u128);assert_eq!(heap.requested_bytes,0);assert_eq!(heap.released_bytes,0);assert_eq!(assembly.close_demands(grant.maximum_copy_bytes).unwrap(),Some(demand));assert!(!assembly.terminal_is_empty());denied+=1;
        }
        let(turn,actual)=semio_framework_value::testing::with_effect(grant,units,&mut None,|effect|assembly.close_step(effect));
        match turn{Ok(step)=>assert!(step.progress().fits(grant)),Err(_)=>panic!("assembly close did not settle")};assert!(actual<=u128::from(units));
    }
    assert!(denied>0);assert!(assembly.terminal_is_empty());assert_eq!(forward,Some(1));assert_eq!(inverse,Some(vec![2]));
}

#[test]
fn original_assembly_cancel_closes_live_inverse_with_its_actual_work(){
    fn close_invoked(assembly:&mut OriginalPublicationAssembly<u8,u8>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::retained_clone::RetainedCloneStep,semio_framework_value::RetirementPollExit>{
        let mut result=None;semio_framework_value::retained_clone::with_original_invocation(None,effect,&mut |effect|result=Some(assembly.close_step(effect))).unwrap();result.expect("original close action recorded")
    }
    let mut assembly=OriginalPublicationAssembly::<u8,u8>::default();let mut post=Some(7);let mut forward=Some(1);let mut inverse=Some(vec![2]);let(mut authority,mut mutations,mut snapshots)=(None,None,None);
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
    for _ in 0..2{let units=assembly.advance_work_demand(grant.maximum_copy_bytes).unwrap();let(result,actual)=semio_framework_value::testing::with_effect(grant,units,&mut None,|effect|assembly.advance(OriginalPublicationInputs{forward:&mut forward,post:&mut post,inverse:&mut inverse,authority:&mut authority,mutations:&mut mutations,snapshots:&mut snapshots},effect));assert!(matches!(result,Ok(Some(_))));assert!(actual<=u128::from(units));}
    assert!(post.is_none()&&inverse.is_none());let mut denied=0;
    for _ in 0..4096{
        if assembly.terminal_is_empty(){break;}
        let demand=assembly.close_demands(grant.maximum_copy_bytes).unwrap().unwrap();let units=assembly.close_work_demand(grant.maximum_copy_bytes).unwrap();
        if units>0{let((result,heap),actual)=semio_framework_value::testing::with_effect(grant,units-1,&mut None,|effect|observe_heap_allocations_on_this_thread(||close_invoked(&mut assembly,effect)));assert!(matches!(result,Ok(step) if step.progress()==Default::default()));assert_eq!(actual,0);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(assembly.close_demands(grant.maximum_copy_bytes).unwrap(),Some(demand));denied+=1;}
        let(result,actual)=semio_framework_value::testing::with_effect(grant,units,&mut None,|effect|close_invoked(&mut assembly,effect));match result{Ok(step)=>assert!(step.progress().fits(grant)),Err(semio_framework_value::RetirementPollExit::Failed(error))=>panic!("assembly inverse close failed: {error:?}"),Err(semio_framework_value::RetirementPollExit::Pending(work))=>panic!("assembly inverse close pending: {work}")};assert!(actual<=u128::from(units));
    }
    assert!(denied>1);assert!(assembly.terminal_is_empty());assert_eq!(forward,Some(1));
}
