//! 🧪️ Original Window genesis agrees with independent canonical and digest oracles and closes every actual allocation.
use super::*;
use semio_framework_job::*;
use semio_framework_value::RetainedWorkOutcome;
use semio_plugin_store_lifecycle::original_store_genesis::OriginalStoreBirth;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_framework_dsl_record::{BorrowedDslRecord,native_encoding::FieldProjectionSource};
#[path="🧸️fixture/🦀️.rs"]
mod fixture;
pub(crate) use fixture::{Owner,State,Mutation,grant,fixture};
pub(crate) fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(3301),Generation(19),RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<29,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:4096},default_now_us,u64::MAX,1<<28)}
fn turn<T>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,grant:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->T{let(result,heap)=observe(||caller.turn_with_decoder(grant,decoder,run));let p=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes),"original physical receipt differs: {p:?}");result.unwrap()}
fn born(name:&str,actor:&protocol::ActorId,frame:&mut OriginalStoreBirth,caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner)->Option<Box<WindowConfigPartitionBirth<Owner>>>{let mut birth=None;for index in 0..1048576{turn(caller,decoder,grant(),|cx|WindowConfigPartitionBirth::<Owner>::admit(name,actor,cx,frame,&mut birth));if birth.is_some(){break}assert!(index<1048575,"original Window genesis birth did not complete");}birth}
fn drain(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,birth:&mut Option<Box<WindowConfigPartitionBirth<Owner>>>,frame:&mut OriginalStoreBirth){for _ in 0..200000{if frame.terminal_is_empty(){break}turn(caller,decoder,grant(),|cx|cx.with_original_retirement(|cx|frame.close_step(cx).map(|_|())));}for _ in 0..200000{let Some(owner)=birth.as_mut()else{return};if owner.terminal_is_empty(){turn(caller,decoder,grant(),|cx|{close_original_retained_step(cx,WindowConfigPartitionBirth::<Owner>::boxed_release_demands(),|_|{*birth=None;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:WindowConfigPartitionBirth::<Owner>::boxed_release_demands().copy_bytes,released_bytes:WindowConfigPartitionBirth::<Owner>::boxed_release_demands().release_bytes,..Default::default()})),work:1}})?;Ok(())});return}turn(caller,decoder,grant(),|cx|cx.with_original_retirement(|cx|{let before=cx.retained_progress();let step=owner.close_step(cx)?;assert_eq!(before.checked_add(step.progress())?,cx.retained_progress(),"Window genesis close must report its actual context receipt");Ok(())}));}panic!("original Window genesis did not close")}
fn finish(mut caller:OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner){while !decoder.terminal_is_empty(){caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(4096)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(grant());}
#[test]
fn original_window_genesis_denied_birth_allocates_nothing(){let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let actor=protocol::ActorId("window-reader".into());let mut frame=OriginalStoreBirth::default();for axis in 0..4{let mut denied=grant();match axis{0=>denied.maximum_items=0,1=>denied.maximum_copy_bytes=0,2=>denied.maximum_capacity_bytes=0,_=>denied.maximum_depth=0}let mut birth=None;turn(&mut caller,&mut decoder,denied,|cx|WindowConfigPartitionBirth::<Owner>::admit("camera-left",&actor,cx,&mut frame,&mut birth));assert!(birth.is_none());}drain(&mut caller,&mut decoder,&mut None,&mut frame);finish(caller,&mut decoder);}
#[test]
fn original_window_genesis_native_store_matches_canonical_pack_and_independent_digest(){let law=fixture();let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let actor=protocol::ActorId(law["actor"].as_str().unwrap().into());let mut frame=OriginalStoreBirth::default();let mut birth=born(law["window"].as_str().unwrap(),&actor,&mut frame,&mut caller,&mut decoder);let mut candidate=None;for index in 0..law["maximumTurns"].as_u64().unwrap(){candidate=turn(&mut caller,&mut decoder,grant(),|cx|birth.as_mut().unwrap().step(cx));if candidate.is_some(){break}assert!(index+1<law["maximumTurns"].as_u64().unwrap(),"Window genesis stalled: {:?} caller={:?} fuel={}",birth.as_ref().unwrap().progress(),caller.remaining_grant(),caller.fuel_remaining());}let(window,mut store)=candidate.unwrap();assert_eq!(window,law["window"].as_str().unwrap());let state=State::default();assert_eq!(store.snapshot().unwrap(),state);assert_eq!(state.zoom,law["state"]["zoom"].as_f64().unwrap());let canonical=<State as pack::snapshot::ArtifactPack>::encode_pack_with(&state,&Default::default()).unwrap();assert_eq!(store.envelope().vcs.genesis.pack().to_vec(),canonical);assert_eq!(store.envelope().vcs.genesis.facts().digest(),*blake3::hash(&canonical).as_bytes());assert_eq!(store.snapshot_read_leases_terminal_is_empty(),law["registryEmptyBeforeCustodyClose"].as_bool().unwrap());assert!(!store.owners.snapshot_read_leases.closed());let mut idle=0;for index in 0..1048576{if store.close_owned_store_terminal_is_empty(){break}let before=caller.cumulative_receipt();turn(&mut caller,&mut decoder,grant(),|cx|cx.with_original_retirement(|cx|{let d=store.close_owned_demands(4096)?;close_original_effect_step(cx,d,|effect|store.close_owned_store_step(effect))?;Ok(())}));let after=caller.cumulative_receipt();if after==before{idle+=1}else{idle=0}assert!(idle<1024,"native Store close made no original progress: next={:?} total={after:?} disposer={:?} registry_closed={} returned_empty={} displaced_empty={} dag_empty={} histories={:?} registry={:?} queues={:?}",store.close_owned_demands(4096),store.owners.owned_disposer.as_ref().map(|owner|(owner.terminal_is_empty(store.as_ref()),owner.demands(store.as_ref(),4096))),store.owners.snapshot_read_leases.closed(),store.snapshot_read_leases_terminal_is_empty(),store.maintenance_retirements_terminal_is_empty(),store.log.dag.backing_is_empty(),[store.log.applied_edit_ids.capacity(),store.log.redo_edit_ids.capacity(),store.cursor.revision_accumulator.applied.capacity(),store.cursor.revision_accumulator.redo.capacity()],store.owners.snapshot_read_leases.empty_backing_demands(),[store.owners.displaced_retirements.owners.capacity(),store.live.prefix_ring.capacity(),store.wire.member_inbox.capacity()]);assert!(index<1048575,"native Store close horizon: next={:?} total={after:?}",store.close_owned_demands(4096));}drain(&mut caller,&mut decoder,&mut birth,&mut frame);finish(caller,&mut decoder);}
#[test]
fn original_window_genesis_cancellation_closes_actual_prefixes(){let law=fixture();for cut in law["cancelAt"].as_array().unwrap(){let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let actor=protocol::ActorId(law["actor"].as_str().unwrap().into());let mut frame=OriginalStoreBirth::default();let mut birth=born(law["window"].as_str().unwrap(),&actor,&mut frame,&mut caller,&mut decoder);for index in 0..cut.as_u64().unwrap(){if birth.as_ref().unwrap().progress().0==8{break}if let Some((_,candidate))=turn(&mut caller,&mut decoder,grant(),|cx|birth.as_mut().unwrap().step(cx)){let mut candidate=Some(candidate);for _ in 0..law["maximumTurns"].as_u64().unwrap(){if candidate.as_ref().unwrap().close_owned_store_terminal_is_empty(){break}turn(&mut caller,&mut decoder,grant(),|cx|cx.with_original_retirement(|cx|{let store=candidate.as_mut().unwrap();let d=store.close_owned_demands(4096)?;close_original_effect_step(cx,d,|effect|store.close_owned_store_step(effect))?;Ok(())}));}assert!(candidate.as_ref().unwrap().close_owned_store_terminal_is_empty(),"completed Window Store did not close");let d=RetirementDemand{copy_bytes:size_of_val(&candidate),release_bytes:size_of_val(candidate.as_ref().unwrap().as_ref()),depth:1,..Default::default()};turn(&mut caller,&mut decoder,grant(),|cx|cx.with_original_retirement(|cx|{close_original_retained_step(cx,d,|_|{candidate.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;Ok(())}));birth.as_mut().unwrap().begin_close();drain(&mut caller,&mut decoder,&mut birth,&mut frame);finish(caller,&mut decoder);panic!("Window genesis completed at step {} before cancellation cut {cut}",index+1);}}birth.as_mut().unwrap().begin_close();drain(&mut caller,&mut decoder,&mut birth,&mut frame);finish(caller,&mut decoder);}}

#[test]
fn original_window_genesis_cancelled_birth_closes_staged_actor_lease() {
    let law = fixture();
    for case in law["birthCloseActorCases"].as_array().unwrap() {
        let mut caller = caller();
        let mut decoder = OriginalJobDecodeOwner::empty();
        let mut actor = Some(protocol::ActorId(law["actor"].as_str().unwrap().into()));
        let allocation = actor.as_ref().unwrap().0.original_allocation_bytes();
        let mut frame = OriginalStoreBirth::default();
        let mut birth = None;
        turn(&mut caller, &mut decoder, grant(), |cx| {
            WindowConfigPartitionBirth::<Owner>::admit(law["window"].as_str().unwrap(), actor.as_ref().unwrap(), cx, &mut frame, &mut birth)
        });
        assert!(birth.is_none());
        let mut receipt = caller.receipt();
        if case["referencesBefore"].as_u64().unwrap() == 1 {
            drop(actor.take());
        }
        for _ in 0..law["maximumTurns"].as_u64().unwrap() {
            if frame.terminal_is_empty() { break; }
            turn(&mut caller, &mut decoder, grant(), |cx| cx.with_original_retirement(|cx| frame.close_step(cx)));
            receipt = receipt.checked_add(caller.receipt()).unwrap();
        }
        assert!(frame.terminal_is_empty());
        assert!(frame.take_actor().is_none());
        let original_release = if case["releasesAllocation"].as_bool().unwrap() { allocation } else { 0 };
        assert_eq!(receipt.released_bytes, receipt.retained_capacity_bytes + original_release);
        finish(caller, &mut decoder);
    }
}

#[test]
fn original_window_registry_close_debits_work_for_each_physical_effect() {
    let law = fixture();
    let minimum_work = law["minimumWorkWithPhysicalClose"].as_u64().unwrap();
    let mut caller = caller();
    let mut decoder = OriginalJobDecodeOwner::empty();
    let actor = protocol::ActorId(law["actor"].as_str().unwrap().into());
    let mut registry = WindowConfigOwnerRegistry::new(actor);
    let mut physical_steps = 0;
    for _ in 0..law["maximumTurns"].as_u64().unwrap() {
        if registry.terminal_is_empty() { break; }
        turn(&mut caller, &mut decoder, grant(), |cx| cx.with_original_retirement(|cx| {
            let before = cx.original_turn_fuel_remaining();
            let step = registry.close_step_context(cx.retained_grant(), cx).map_err(OriginalTurnFailure::from)?;
            if let Some(progress) = step.progress().filter(|progress| *progress != RetainedCloneProgress::default()) {
                assert!(before - cx.original_turn_fuel_remaining() >= minimum_work, "original Window close posted {progress:?} without work");
                physical_steps += 1;
            }
            Ok(())
        }));
    }
    assert!(physical_steps > 0);
    assert!(registry.terminal_is_empty());
    finish(caller, &mut decoder);
}
