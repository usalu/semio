//! 🧪️ Retained reducers bind the exact captured window-config owner and version.

use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin_window_config::{ErasedWindowConfigStoreOwner, WindowConfigAuthorityIdentity, TypedWindowConfigPublication, TypedWindowConfigStoreOwner, WindowConfigMutation, WindowConfigOwner, WindowConfigSnapshot};
use semio_plugin_window_config::retained::ErasedWindowConfigPackLoad;
use semio_framework_value::FactoryBoxedValue;
use std::future::Future;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value_testing_admission::{bank_run,EffectBank,Wallet};
fn bank()->EffectBank{EffectBank::new(Wallet::from_profile(&serde_json::json!({"items":1<<16,"copyBytes":1<<28,"capacityBytes":1<<28,"releaseBytes":1<<28,"depth":1<<16,"fuel":1<<20})))}
/// 🏦️ Runs one result-shaped owner turn under exactly `grant`, charging the work it performed.
fn funded<T,E>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,E>)->Result<T,E>{
 match bank_run(&mut bank(),grant,1<<16,|effect|{let before=effect.performed_work();let result=run(effect);let work=effect.performed_work()-before;RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work})}).0{RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{..}=>panic!("funded window turn stayed pending")}
}
/// 🏦️ Runs one poll-shaped owner turn under exactly `grant`.
fn polled<T,E>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<T,E>)->Result<T,E>{
 match bank_run(&mut bank(),grant,1<<16,run).0{RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{..}=>panic!("funded window turn stayed pending")}
}
/// 🧵️ Runs one owner turn as the original effect of a fresh original caller turn quoted exactly `grant`, so its retirement fields carry their producer invocation.
fn original_turn<T>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->(T,u128))->T{
    let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096};
    let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(9),semio_framework_job::Generation(1),stock,||Some(1),u64::MAX,1<<24);
    let mut decoder=semio_framework_job::OriginalJobDecodeOwner::empty();
    let (mut out,mut run)=(None,Some(run));
    let demand=semio_framework_value::RetirementDemand{copy_bytes:grant.maximum_copy_bytes,capacity_bytes:grant.maximum_capacity_bytes,release_bytes:grant.maximum_release_bytes,depth:grant.maximum_depth};
    caller.turn_with_decoder(grant,&mut decoder,|cx|{cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,demand,|effect|{let(value,work)=(run.take().unwrap())(effect);out=Some(value);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,semio_framework_value::ValueError>(semio_framework_value::RetainedCloneStep::Progress(Default::default())),work})}))?;Ok(())}).unwrap();
    caller.retire(stock);
    out.expect("the original turn admitted the quoted grant")
}
/// 🏦️ [`funded`] under an original caller turn.
fn funded_original<T,E>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,E>)->Result<T,E>{
    original_turn(grant,|effect|{let before=effect.performed_work();let result=run(effect);(result,effect.performed_work()-before)})
}
/// 🏦️ [`polled`] under an original caller turn.
fn polled_original<T,E>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<T,E>)->Result<T,E>{
    original_turn(grant,|effect|match run(effect){RetainedWorkPoll::Complete(turn)=>(turn.result,turn.work),RetainedWorkPoll::Pending{..}=>panic!("original window turn stayed pending")})
}
fn admit_actor(original:String,grant:RetainedCloneGrant)->(semio_framework_value::SharedUtf8,RetainedCloneProgress){let mut actual=None;semio_framework_value::SharedUtf8::admit(original,grant,&mut actual).result.unwrap_or_else(|(error,_)|panic!("{error:?}"))}
use crate::window_config_tests::{pack_identity_tests, retained_pack_load_tests};
use semio_os_kernel as protocol;
use semio_os_kernel as store;

macro_rules! drain_returned_read{($owner:expr,$read:expr)=>{{
 if $read.is_some(){let demand=store::os_store::snapshot_read::artifact_retirement_box_demands($read.as_ref().unwrap(),4096).unwrap();let grant=retained_pack_load_tests::quoted(demand,4096);polled_original(grant,|effect|store::os_store::snapshot_read::artifact_retirement_box_close_step($read,grant.maximum_copy_bytes,effect)).unwrap();}
 else{let demand=$owner.returned_snapshot_read_retirement_demand().unwrap();let grant=retained_pack_load_tests::quoted(demand,4096);let(child,_)=funded_original(grant,|effect|$owner.take_returned_snapshot_read_retirement(effect)).unwrap();*$read=child;}
}}}
#[semio_framework_async_macros::async_test]
async fn original_window_constructor_cancellation_preserves_carriers_and_full_physical_receipts(){
    use semio_framework_trace::observe_heap_allocations_on_this_thread;
    type Owner=crate::window_config_tests::pack_identity_tests::IdentityWindowOwner;
    type Mutation=crate::window_config_tests::retained_pack_load_tests::RetainedLoadCameraConfigMutation;
    let law:serde_json::Value=serde_json::from_str(include_str!("../../../../🧪️tests/🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/🪟️window-publication/🔣️.json")).unwrap();
    let original=law["nativeGrant"].as_array().unwrap();
    let grant=RetainedCloneGrant{maximum_items:original[0].as_u64().unwrap()as usize,maximum_copy_bytes:original[1].as_u64().unwrap()as usize,maximum_capacity_bytes:original[2].as_u64().unwrap()as usize,maximum_release_bytes:original[3].as_u64().unwrap()as usize,maximum_depth:original[4].as_u64().unwrap()as usize};
    for capacity in [1usize,257,4096]{
        let mut owner=TypedWindowConfigStoreOwner::<Owner>::new(protocol::ActorId("window-test".into()));
        let mut fixture=semio_plugin_window_config::FixtureLifetime::new();
        drop(fixture.open_partition(&mut owner,"original-window").await.unwrap());
        let mut authority=owner.capture("original-window").await.unwrap();
        let mut inputs=Vec::with_capacity(1);
        let((mutation,mut actor),source_heap)=observe_heap_allocations_on_this_thread(||{
            let mut address=String::with_capacity(capacity.max("original-window".len()));address.push_str("original-window");
            let mutation=WindowConfigMutation::of::<Owner>(address,Mutation::Snapshot{config:Box::new(Default::default())});
            let(actor,_)=admit_actor("window-actor".to_owned(),grant);
            (mutation,Some(ControlledRetirement::new(actor).map_err(|(error,_)|error).unwrap()))
        });
        assert_eq!(source_heap.released_bytes,0);inputs.push(mutation);
        let input_pointer=inputs[0].window_id.as_ptr();
        let payload_pointer=inputs[0].mutation.as_any().downcast_ref::<Mutation>().unwrap()as *const Mutation;
        let actor_pointer=actor.as_ref().unwrap().original().unwrap().as_ptr();
        let fresh=authority.revision;authority.revision[0]^=1;
        let stale=owner.admit_begin(semio_framework_job::OperationId(17),&mut actor,&mut inputs,&authority,grant).err().expect("a begin on a superseded window root is refused");
        assert_eq!(stale.kind,semio_framework_value::ValueRefusalKind::Canceled);assert_eq!(stale.to_string(),"original window authority is stale");
        assert_eq!(inputs.len(),1);assert!(actor.is_some());assert_eq!(inputs[0].window_id.as_ptr(),input_pointer);assert_eq!(actor.as_ref().unwrap().original().unwrap().as_ptr(),actor_pointer);
        authority.revision=fresh;
        let frame=std::mem::size_of::<TypedWindowConfigPublication<Owner>>();
        let copy=frame+std::mem::size_of::<WindowConfigMutation>()+std::mem::size_of::<FactoryBoxedValue<Mutation>>()+std::mem::size_of::<Mutation>();
        let birth=frame+std::mem::size_of::<Mutation>();
        assert!(copy<=grant.maximum_copy_bytes&&birth<=grant.maximum_capacity_bytes);
        for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:copy-1,..grant},RetainedCloneGrant{maximum_capacity_bytes:birth-1,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{
            let(result,heap)=observe_heap_allocations_on_this_thread(||owner.admit_begin(semio_framework_job::OperationId(17),&mut actor,&mut inputs,&authority,denied).unwrap());
            assert!(result.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
            assert_eq!(inputs[0].window_id.as_ptr(),input_pointer);assert_eq!(inputs[0].mutation.as_any().downcast_ref::<Mutation>().unwrap()as *const Mutation,payload_pointer);assert_eq!(actor.as_ref().unwrap().original().unwrap().as_ptr(),actor_pointer);
        }
        let(admitted,heap)=observe_heap_allocations_on_this_thread(||owner.admit_begin(semio_framework_job::OperationId(17),&mut actor,&mut inputs,&authority,grant).unwrap().unwrap());
        let(mut publication,receipt)=admitted;
        assert_eq!(receipt,RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:birth,released_bytes:0});assert_eq!((heap.requested_bytes,heap.released_bytes),(birth,0));assert!(inputs.is_empty()&&actor.is_none());
        let typed=publication.as_any_mut().downcast_mut::<TypedWindowConfigPublication<Owner>>().unwrap();
        assert_eq!(typed.window_id.original().unwrap().as_ptr(),input_pointer);assert_eq!(typed.actor.as_ref().unwrap().original().unwrap().as_ptr(),actor_pointer);assert!(typed.publication.is_none());assert_eq!(typed.pending.len(),1);
        publication.begin_close();let mut births=birth;let mut releases=0usize;let mut turns=0usize;
        for _ in 0..4096{
            if publication.terminal_is_empty(){break;}
            let(demand,heap)=observe_heap_allocations_on_this_thread(||publication.retirement_demands(grant.maximum_copy_bytes).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
            let mut denials=vec![RetainedCloneGrant{maximum_items:0,..grant}];
            if demand.copy_bytes!=0{denials.push(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant});}if demand.capacity_bytes!=0{denials.push(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..grant});}if demand.release_bytes!=0{denials.push(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..grant});}if demand.depth!=0{denials.push(RetainedCloneGrant{maximum_depth:demand.depth-1,..grant});}
            for denied in denials{let mut heap_out=None;let step=polled(denied,|effect|{let(poll,heap)=observe_heap_allocations_on_this_thread(||publication.close_step(denied.maximum_copy_bytes,effect));heap_out=Some(heap);poll}).unwrap();let heap=heap_out.unwrap();assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(!publication.terminal_is_empty());}
            let mut heap_out=None;let step=polled(grant,|effect|{let(poll,heap)=observe_heap_allocations_on_this_thread(||publication.close_step(grant.maximum_copy_bytes,effect));heap_out=Some(heap);poll}).unwrap();let heap=heap_out.unwrap();let receipt=step.progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));assert!(matches!(step,RetainedCloneStep::Progress(_)));births+=receipt.retained_capacity_bytes;releases+=receipt.released_bytes;turns+=1;
        }
        assert!(publication.terminal_is_empty());
        let released_frame=std::mem::size_of_val(&*publication);assert_eq!(released_frame,frame);assert!(released_frame<=grant.maximum_release_bytes);
        let(_,heap)=observe_heap_allocations_on_this_thread(||drop(publication));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,released_frame));releases+=released_frame;
        assert_eq!(releases,source_heap.requested_bytes+births);
        drop(authority);
        fixture.close(|turn,cx|{if owner.terminal_is_empty(){return Ok(true)}owner.close_step_context(turn,cx).map_err(|error|format!("{error:?}"))?;Ok(owner.terminal_is_empty())});
        assert!(owner.terminal_is_empty());
    }
}

#[test]
fn retained_window_config_context_identity_binds_owner_generation_and_revision() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️retained-window-config/🔣️.json")).unwrap();
    let mut digests=std::collections::BTreeSet::new();
    let mut owner=semio_framework_async::block_on(async{let envelope=store::create_config_envelope::<semio_plugin_decl_views::NoConfig,semio_plugin_decl_views::NoConfigMutation>("test.window-config.original","original-window-config",semio_plugin_decl_views::NoConfig{},None).await;let mut store=store::ConfigStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope,protocol::ActorId("window-test".into())).await.unwrap();store::install_unscheduled_catalog(&mut store,semio_plugin_decl_views::no_config_retirement::no_config_store_owners()).unwrap();store});
    let mut returned_read=None;
    for row in fixture["cases"].as_array().unwrap() {
        let generation = row["generation"].as_u64().unwrap();
        let revision = [row["revisionByte"].as_u64().unwrap() as u8; 32];
        let snapshot = WindowConfigSnapshot { authority: WindowConfigAuthorityIdentity::issue().unwrap(), window_id: row["windowId"].as_str().unwrap().into(), window_kind_id: "graph", generation, revision, snapshot: owner.snapshot_read().unwrap().into_erased() };
        assert_eq!(snapshot.generation(), generation);
        assert_eq!(snapshot.revision(), revision);
        let digest = semio_plugin_job::test_window_config_context_identity(Some(&snapshot));
        let duplicate=snapshot.try_duplicate().unwrap();
        assert_eq!(digest, semio_plugin_job::test_window_config_context_identity(Some(&duplicate)));
        crate::window_mutation_tests::tests::close_with(duplicate,||drain_returned_read!(owner,&mut returned_read));
        assert_ne!(digest, semio_plugin_job::test_window_config_context_identity(None));
        digests.insert(digest);
        crate::window_mutation_tests::tests::close_with(snapshot,||drain_returned_read!(owner,&mut returned_read));
    }
    assert_eq!(digests.len(), fixture["expectedUniqueContexts"].as_u64().unwrap() as usize);    while returned_read.is_some(){drain_returned_read!(owner,&mut returned_read);}let mut disposer=semio_plugin_decl_views::no_config_retirement::no_config_store_disposer();
    for _ in 0..1000000{if disposer.terminal_is_empty(&owner){break;}let demand=disposer.retirement_demands(&owner,4096).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(4096),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};disposer.close_step_cold(&mut owner,grant).unwrap();}
    assert!(disposer.terminal_is_empty(&owner));
}
