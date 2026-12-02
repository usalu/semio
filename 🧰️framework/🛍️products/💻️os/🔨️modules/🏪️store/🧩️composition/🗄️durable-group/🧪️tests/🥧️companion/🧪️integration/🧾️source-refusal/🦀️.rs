//! 🧾️ Real Assembly admission survives refusal by its original Source.
use std::sync::Arc;
use semio_os_store_testing_prelude::*;
use semio_os_store_testing_fixtures::*;
use semio_os_store_testing_doubles::*;
use semio_os_store_testing_doubles::store::ArtifactStore;
use semio_os_store_testing_fixtures::demo::{DemoMutation,SetN};
use semio_framework_value::{ErasedSnapshotRetirement as _,ValueError,RetainedCloneGrant};
use semio_os_store_durable_group::{DurableOwnedThreeStoreMapAssemblyV1,DurableOwnedThreeStoreMapAssemblyOwnersV1};
use semio_os_store_durable_group_wire::lifted_durable_group::{DurableOwnedGroupDecisionError,DurableOwnedGroupJournalSinkV1,DurableOwnedGroupJournalCommitV1,DurableOwnedMapMemberAdmissionV1,DurableOwnedThreeStoreMapAssemblyAdvanceV1,DurableOwnedThreeStoreMapAssemblyPhaseV1,DURABLE_OWNED_GROUP_EVENT_MAX_BYTES,DRAWING_ROLE,VALUE_ROLE};

struct NeverJournal;
impl DurableOwnedGroupJournalSinkV1 for NeverJournal {
    fn begin_commit(&mut self,_:Vec<u8>,_:String)->Box<dyn DurableOwnedGroupJournalCommitV1>{panic!("cancelled intake cannot start a journal")}
}
async fn store_with_identity(id:&str,dialect:Option<semio_framework_artifact_reference::ArtifactDialect>,owner:Option<semio_os_store_envelope::owner::OwnerRef>)->ArtifactStore<DemoSnapshot,DemoMutation>{
    let mut envelope=create_document_envelope::<DemoSnapshot,DemoMutation>("demo/v1",id,DemoSnapshot{n:Some(0)},None,&semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);envelope.dialect=dialect;envelope.owner=owner;
    let mut store=ArtifactStore::bare(envelope).await;
    store.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded owners: {error}"));
    store
}
async fn store(id:&str)->ArtifactStore<DemoSnapshot,DemoMutation>{store_with_identity(id,None,None).await}
async fn owned_three_stores()->(ArtifactStore<DemoSnapshot,DemoMutation>,ArtifactStore<DemoSnapshot,DemoMutation>,ArtifactStore<DemoSnapshot,DemoMutation>){
    let parent_dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.gis.gismap".into(),standard:"1".into(),subset:"*".into()};
    let child_dialect=|subset:&str|semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.stdio.semio".into(),standard:"v1".into(),subset:subset.into()};
    let parent=semio_framework_artifact_reference::ArtifactRef{artifact_id:"source-parent".into(),dialect:parent_dialect.clone()};
    let owner=|id:&str,slot:&str|semio_os_store_envelope::owner::OwnerRef{parent:parent.clone(),slot:slot.into(),child_id:id.into()};
    (store_with_identity("source-parent",Some(parent_dialect),None).await,store_with_identity("source-drawing",Some(child_dialect(DRAWING_ROLE)),Some(owner("source-drawing",DRAWING_ROLE))).await,store_with_identity("source-value",Some(child_dialect(VALUE_ROLE)),Some(owner("source-value",VALUE_ROLE))).await)
}
fn admission(store:&ArtifactStore<DemoSnapshot,DemoMutation>,id:u64,value:i32)->DurableOwnedMapMemberAdmissionV1<DemoMutation>{
    let mut actual=None;
    let actor=semio_framework_value::SharedUtf8::admit(format!("source-owner-{id}"),semio_framework_value::testing::physical_test_close_grant(),&mut actual).result.unwrap_or_else(|(error,_)|panic!("funded actor: {error}")).0;
    DurableOwnedMapMemberAdmissionV1::new(semio_framework_job::OperationId(id),store.generation_now(),store.content_revision_now(),actor,DemoMutation::SetN(SetN{n:value}))
}
fn map_assembly(parent:ArtifactStore<DemoSnapshot,DemoMutation>,drawing:ArtifactStore<DemoSnapshot,DemoMutation>,value:ArtifactStore<DemoSnapshot,DemoMutation>)->DurableOwnedThreeStoreMapAssemblyV1<DemoSnapshot,DemoMutation,DemoSnapshot,DemoMutation,DemoSnapshot,DemoMutation>{
    let a=admission(&parent,1,7);let b=admission(&drawing,2,11);let c=admission(&value,3,13);
    let factory=||Arc::new(DemoOneItemPreparationFactory::admissible()) as Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot,DemoMutation>>;
    DurableOwnedThreeStoreMapAssemblyV1::new(parent.into_inner(),drawing.into_inner(),value.into_inner(),a,b,c,factory(),factory(),factory(),Box::new(NeverJournal))
}
fn close_assembly_owners(owners:DurableOwnedThreeStoreMapAssemblyOwnersV1<DemoSnapshot,DemoMutation,DemoSnapshot,DemoMutation,DemoSnapshot,DemoMutation>){
    let DurableOwnedThreeStoreMapAssemblyOwnersV1{parent,drawing,value,..}=owners;
    let (mut parent,mut drawing,mut value)=(ArtifactStore(parent,None),ArtifactStore(drawing,None),ArtifactStore(value,None));
    close_demo_artifact_store(&mut value);close_demo_artifact_store(&mut drawing);close_demo_artifact_store(&mut parent);
}

#[semio_framework_async_macros::async_test]
async fn authority_child_survives_original_source_post_refusal_and_cancellation(){
    use semio_framework_job_native_decode::{OriginalNativeDecodeIssued,OriginalNativeDecodePolicy,OriginalNativeDecodeSource};
    use semio_framework_job_headless::{HeadlessSite,ResidentNativeCaller};
    let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (parent,drawing,value)=owned_three_stores().await;let mut assembly=map_assembly(parent,drawing,value);
    let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
    let site=HeadlessSite{site:"store.assembly.authority",label:"assembly-authority-refusal",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:4096,step_budget_us:100_000,retained_stock:RetainedCloneGrant{maximum_items:law["mountItemStock"].as_u64().unwrap() as usize,maximum_copy_bytes:law["mountCopyStockBytes"].as_u64().unwrap() as usize,maximum_capacity_bytes:law["mountCapacityStockBytes"].as_u64().unwrap() as usize,maximum_release_bytes:law["mountReleaseStockBytes"].as_u64().unwrap() as usize,maximum_depth:128},lifetime_fuel:10_000_000,lifetime_budget_us:10_000_000};
    let mut caller=ResidentNativeCaller::new(operation,||Some(1),site).unwrap();assert!((0..4096).any(|_|caller.admit_step().unwrap()));
    let source_id=caller.turn(|cx|Ok(cx.original_source_parent()?.source_identity()?)).unwrap();
    let mut source=OriginalNativeDecodeSource::empty(OriginalNativeDecodePolicy{maximum_owned_bytes:1<<20});assert!((0..4096).any(|_|caller.turn(|cx|source.admit_step(cx)).unwrap()));
    let mut refusal=None;let mut original=None;
    for _ in 0..1_000_000{
        caller.turn(|cx|{let outcome=source.receive_step(cx,|control,grant|{
            let before=control.actual_work();let result=assembly.advance(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES,semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant),control);
            let progress=match &result{Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,progress))=>*progress,Err(DurableOwnedGroupDecisionError::Retirement(error))=>error.retained_progress(),_=>Default::default()};
            if let Err(error)=result{panic!("authority child refused before injection: {error}; phase={:?}; failure={:?}; closing={}; binding={}",assembly.phase(),assembly.failure,assembly.closing_witness(),assembly.binding_witness())}
            let reject=assembly.binding_authority_child_ready()&&progress!=Default::default();let work=u64::try_from(control.actual_work()-before).unwrap();
            if reject{assert!(work>0);original=Some(progress);}
            let mut posted=grant;if reject{posted.maximum_depth=0;}OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant:posted,progress,work}
        })?;if let Some(mut outcome)=outcome{if let Some(ticket)=outcome.receiving_refusal.take(){assert_eq!(Some(outcome.progress),original);refusal=Some(ticket)}}Ok(())}).unwrap();
        if refusal.is_some(){break}
    }
    assert_eq!(refusal.is_some(),law["authorityChildPostRefusal"].as_bool().unwrap());assert!(assembly.binding_authority_child_ready());
    assert_eq!(caller.turn(|cx|Ok(cx.original_source_parent()?.source_identity()?)).unwrap(),source_id);
    let mut refusal=semio_framework_value::retirement::controlled::ControlledRetirement::retain(source.take_receiving_refusal(refusal.take().unwrap()));
    for _ in 0..4096{if caller.native_retirement_turn(|cx|{let demand=refusal.next_demand(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_source_effect_step(cx,demand,|effect|refusal.step(effect.grant().maximum_copy_bytes,effect))?;Ok(refusal.terminal_is_empty())}).unwrap(){break}}assert!(refusal.terminal_is_empty());
    assert!(assembly.cancel());let mut transfers=0usize;let mut terminal=false;let mut last=String::new();let(mut actual_born,mut actual_released,mut reported_born,mut reported_released)=(0usize,0usize,0usize,0usize);let(mut pending_born,mut pending_released)=(0usize,0usize);
    for turn_index in 0..1_000_000{let mut step=None;caller.native_retirement_turn(|cx|{let outcome=source.close_producer_step(cx,|control,grant|{
        let before=control.actual_work();let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||assembly.advance(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES,semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant),control));
        let progress=match &result{Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,progress))=>*progress,Err(DurableOwnedGroupDecisionError::Retirement(error))=>error.retained_progress(),_=>Default::default()};
        actual_born+=heap.requested_bytes;actual_released+=heap.released_bytes;reported_born+=progress.retained_capacity_bytes;reported_released+=progress.released_bytes;
        assert!(reported_born<=actual_born&&reported_released<=actual_released,"cancelled authority cleanup duplicated physical progress: result={result:?}; binding={}",assembly.binding_witness());
        if heap.requested_bytes>progress.retained_capacity_bytes{assert_eq!(pending_born,0);pending_born=heap.requested_bytes-progress.retained_capacity_bytes;}else if progress.retained_capacity_bytes>heap.requested_bytes{assert_eq!(progress.retained_capacity_bytes-heap.requested_bytes,pending_born);pending_born=0;}
        if heap.released_bytes>progress.released_bytes{assert_eq!(pending_released,0);pending_released=heap.released_bytes-progress.released_bytes;}else if progress.released_bytes>heap.released_bytes{assert_eq!(progress.released_bytes-heap.released_bytes,pending_released);pending_released=0;}
        let work=u64::try_from(control.actual_work()-before).unwrap();step=Some(result);OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant,progress,work}
    })?;if let Some(outcome)=outcome{assert!(outcome.receiving_refusal.is_none())}Ok(())}).unwrap();
        if !assembly.binding_authority_child_ready()&&transfers==0{assert!(matches!(&step,Some(Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,progress))) if progress.copied_bytes>0&&progress.retained_capacity_bytes==0&&progress.released_bytes==0));transfers+=1;}
        if turn_index>=999_992{if let Some(ref result)=step{last=format!("{result:?}");}}
        if matches!(step,Some(Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Terminal))){terminal=true;break}if let Some(Err(error))=step{panic!("authority cancellation refused: {error}; turn={turn_index}; closing={}; binding={}",assembly.closing_witness(),assembly.binding_witness())}
    }
    assert_eq!(terminal,law["authorityTerminal"].as_bool().unwrap(),"last={last}; actual=({actual_born},{actual_released}); reported=({reported_born},{reported_released}); closing={}; binding={}",assembly.closing_witness(),assembly.binding_witness());assert_eq!((pending_born,pending_released),(0,0));assert_eq!((reported_born,reported_released),(actual_born,actual_released),"the original settled actions must return every physical byte exactly once");assert_eq!(transfers,law["authorityTransfers"].as_u64().unwrap() as usize);assert!(original.is_some());close_assembly_owners(assembly.take_terminal_owners().expect("original cancelled owners"));
    for _ in 0..4096{caller.native_retirement_turn(|cx|{source.close_step(cx)?;Ok(())}).unwrap();if source.terminal_is_empty(){break}}assert!(source.terminal_is_empty());for _ in 0..4096{if caller.close_step().unwrap(){return}}panic!("authority Source did not close");
}

#[semio_framework_async_macros::async_test]
async fn assembly_receipt_survives_the_original_source_post_refusal() {
    use semio_framework_job_native_decode::{OriginalNativeDecodeIssued,OriginalNativeDecodePolicy,OriginalNativeDecodeSource};
    use semio_framework_job_headless::{HeadlessSite,ResidentNativeCaller};
    let expected:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (parent,drawing,value)=owned_three_stores().await;
    let mut assembly=map_assembly(parent,drawing,value);
    let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
    let site=HeadlessSite{site:"store.assembly.refusal",label:"assembly-source-law",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:4096,step_budget_us:100_000,retained_stock:RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128},lifetime_fuel:1_000_000,lifetime_budget_us:1_000_000};
    let mut caller=ResidentNativeCaller::new(operation,||Some(1),site).unwrap();
    assert!((0..4096).any(|_|caller.admit_step().unwrap()));
    let first=caller.turn(|cx|Ok(cx.original_source_parent()?.source_identity()?)).unwrap();
    let mut source=OriginalNativeDecodeSource::empty(OriginalNativeDecodePolicy{maximum_owned_bytes:1<<20});
    assert!((0..4096).any(|_|caller.turn(|cx|source.admit_step(cx)).unwrap()));
    let mut issued=None;
    let mut lower=None;
    for _ in 0..4096 {
        caller.turn(|cx|{
            issued=source.receive_step(cx,|control,grant|{
                let before=control.actual_work();
                let step=assembly.advance(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES,semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant),control);
                let progress=match &step{Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,progress))=>*progress,_=>Default::default()};
                let work=u64::try_from(control.actual_work()-before).unwrap();
                let reject=matches!(&step,Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(DurableOwnedThreeStoreMapAssemblyPhaseV1::AdmittingDrawing, _)));
                lower=Some(step);
                let mut posted_grant=grant;if reject{posted_grant.maximum_depth=0;}
                OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant:posted_grant,progress,work}
            })?;
            Ok(())
        }).unwrap();
        if issued.as_ref().is_some_and(|outcome|outcome.receiving_refusal.is_some()){break;}
        if let Some(Err(error))=lower.take(){panic!("assembly admission refused before the Source post: {error}");}
        issued=None;
    }
    let step=lower.take().expect("actual Assembly callback ran").expect("first Store admission");
    let DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,progress)=step else{panic!("assembly did not return its paid Store admission")};
    let mut outcome=issued.take().expect("original Source returned its outcome");
    assert_eq!(outcome.progress,progress);
    assert!(outcome.value.is_ok());
    assert_eq!(outcome.receiving_refusal.is_some(),expected["sourceRefusal"].as_bool().unwrap());
    let ticket=outcome.receiving_refusal.take().expect("original Source retained its post refusal");
    let refusal=source.take_receiving_refusal(ticket);
    assert_eq!(caller.turn(|cx|Ok(cx.original_source_parent()?.source_identity()?)).unwrap(),first);
    assert!(assembly.cancel());
    let mut refusal=semio_framework_value::retirement::controlled::ControlledRetirement::retain(refusal);
    for _ in 0..4096 {if caller.native_retirement_turn(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=refusal.next_demand(body)?;semio_framework_job::close_original_source_effect_step(cx,demand,|effect|refusal.step(body,effect))?;Ok(refusal.terminal_is_empty())}).unwrap(){break;}}
    assert!(refusal.terminal_is_empty());
    let mut transition_receipts_due=0usize;
    let mut transitions=0usize;
    for _ in 0..65536 {
        let before=assembly.phase();
        let mut step=None;
        caller.native_retirement_turn(|cx|{
            let outcome=source.close_producer_step(cx,|control,grant|{
                let before=control.actual_work();
                let result=assembly.advance(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES,semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant),control);
                let progress=match &result{Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,progress))=>*progress,Err(DurableOwnedGroupDecisionError::Retirement(error))=>error.retained_progress(),_=>Default::default()};
                let work=u64::try_from(control.actual_work()-before).unwrap();
                step=Some(result);
                OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant,progress,work}
            })?;
            if let Some(outcome)=outcome {assert!(outcome.receiving_refusal.is_none());}
            Ok(())
        }).unwrap();
        if matches!(before,DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingValue|DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingDrawing)&&assembly.phase()!=before{transition_receipts_due+=1;transitions+=1;}
        if transition_receipts_due!=0&&matches!(&step,Some(Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,receipt))) if receipt.copied_items==1&&receipt.copied_bytes==std::mem::size_of::<DurableOwnedThreeStoreMapAssemblyPhaseV1>()){transition_receipts_due-=1;}
        if matches!(step,Some(Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Terminal))){break;}
        if let Some(Err(error))=step{panic!("original Assembly retirement refused: {error}");}
    }
    assert_eq!(transitions,2);assert_eq!(transition_receipts_due,0,"each phase transition returned its paid physical receipt");
    let mut actor=None;
    for _ in 0..4096 {
        caller.native_retirement_turn(|cx|{
            let outcome=source.close_producer_step(cx,|control,grant|{
                let before=control.actual_work();
                let progress=control.with_effect(grant,1,|_,effect|assembly.take_terminal_actor_into(DRAWING_ROLE,&mut actor,effect)).expect("original actor Work").expect("actor effect admitted").expect("original actor transfer").unwrap_or_default();
                let work=u64::try_from(control.actual_work()-before).unwrap();
                OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant,progress,work}
            })?;
            if let Some(outcome)=outcome {assert!(outcome.receiving_refusal.is_none());}
            Ok(())
        }).unwrap();
        if actor.is_some(){break;}
    }
    assert_eq!(actor.as_ref().map(|actor|actor.as_str()),expected["selectedActor"].as_str());
    let owners=assembly.take_terminal_owners().expect("same Source returned the original assembly owners");
    assert_eq!(owners.drawing_actor.is_some(),expected["remainingSelectedActor"].as_bool().unwrap(),"the selected original actor transferred exactly once");
    close_assembly_owners(owners);
    drop(actor);
    for _ in 0..4096{caller.native_retirement_turn(|cx|{source.close_step(cx)?;Ok(())}).unwrap();if source.terminal_is_empty(){break;}}
    assert!(source.terminal_is_empty());
    for _ in 0..4096{if caller.close_step().unwrap(){return;}}
    panic!("same original Source did not close");
}

#[semio_framework_async_macros::async_test]
async fn assembly_preparation_transition_posts_its_own_phase_receipt() {
    use semio_framework_job_native_decode::{OriginalNativeDecodeIssued,OriginalNativeDecodePolicy,OriginalNativeDecodeSource};
    use semio_framework_job_headless::{HeadlessSite,ResidentNativeCaller};
    let (parent,drawing,value)=owned_three_stores().await;
    let mut assembly=map_assembly(parent,drawing,value);
    let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
    let site=HeadlessSite{site:"store.assembly.preparation",label:"assembly-preparation-law",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:4096,step_budget_us:100_000,retained_stock:RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128},lifetime_fuel:1_000_000,lifetime_budget_us:1_000_000};
    let mut caller=ResidentNativeCaller::new(operation,||Some(1),site).unwrap();
    assert!((0..4096).any(|_|caller.admit_step().unwrap()));
    let mut source=OriginalNativeDecodeSource::empty(OriginalNativeDecodePolicy{maximum_owned_bytes:1<<20});
    assert!((0..4096).any(|_|caller.turn(|cx|source.admit_step(cx)).unwrap()));
    let mut reached=false;let mut due=false;
    for _ in 0..65536 {
        let before=assembly.phase();let mut step=None;let mut settled=false;
        caller.turn(|cx|{let outcome=source.receive_step(cx,|control,grant|{
            let start=control.actual_work();let result=assembly.advance(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES,semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant),control);
            let progress=match &result{Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,progress))=>*progress,Err(DurableOwnedGroupDecisionError::Retirement(error))=>error.retained_progress(),_=>Default::default()};
            let work=u64::try_from(control.actual_work()-start).unwrap();step=Some(result);
            OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant,progress,work}
        })?;if let Some(outcome)=outcome{assert!(outcome.receiving_refusal.is_none());settled=true;}Ok(())}).unwrap();
        if before==DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingParent&&assembly.phase()==DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingDrawing{due=true;reached=true;}
        if due&&matches!(&step,Some(Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,receipt))) if receipt.copied_items==1&&receipt.copied_bytes==std::mem::size_of::<DurableOwnedThreeStoreMapAssemblyPhaseV1>()){due=false;}
        if let Some(Err(error))=step{panic!("assembly preparation refused: {error}");}
        if reached&&!due&&settled{break;}
    }
    assert!(reached);assert!(!due,"preparation phase transfer must post its own exact receipt");
    assert!(assembly.cancel());
    let mut callbacks=0usize;let mut last=String::new();
    for _ in 0..65536 {let mut step=None;caller.native_retirement_turn(|cx|{let outcome=source.close_producer_step(cx,|control,grant|{let start=control.actual_work();let result=assembly.advance(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES,semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant),control);let progress=match &result{Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,progress))=>*progress,Err(DurableOwnedGroupDecisionError::Retirement(error))=>error.retained_progress(),_=>Default::default()};let work=u64::try_from(control.actual_work()-start).unwrap();step=Some(result);OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant,progress,work}})?;if let Some(outcome)=outcome{assert!(outcome.receiving_refusal.is_none());}Ok(())}).unwrap();if let Some(ref result)=step{callbacks+=1;last=format!("{result:?}");}if matches!(step,Some(Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Terminal))){break;}if let Some(Err(error))=step{panic!("assembly retirement refused: {error}");}}
    assert_eq!(assembly.phase(),DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal,"closing witness: {}; callbacks={callbacks} last={last}",assembly.closing_witness());
    close_assembly_owners(assembly.take_terminal_owners().expect("terminal owners"));
    for _ in 0..4096{caller.native_retirement_turn(|cx|{source.close_step(cx)?;Ok(())}).unwrap();if source.terminal_is_empty(){break;}}assert!(source.terminal_is_empty());
    for _ in 0..4096{if caller.close_step().unwrap(){return;}}panic!("original Source did not close");
}

#[semio_framework_async_macros::async_test]
async fn mounted_birth_denial_preserves_owners_and_posts_actual_receipt() {
    use semio_framework_job_native_decode::{OriginalNativeDecodeIssued,OriginalNativeDecodePolicy,OriginalNativeDecodeSource};
    use semio_framework_job_headless::{HeadlessSite,ResidentNativeCaller};
    use semio_os_store_durable_group_wire::lifted_durable_group::DurableOwnedThreeStoreCommitAdvanceV1;
    let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (parent,drawing,value)=owned_three_stores().await;let mut assembly=map_assembly(parent,drawing,value);
    let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
    let site=HeadlessSite{site:"store.assembly.mount",label:"assembly-mount-law",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:4096,step_budget_us:100_000,retained_stock:RetainedCloneGrant{maximum_items:law["mountItemStock"].as_u64().unwrap() as usize,maximum_copy_bytes:law["mountCopyStockBytes"].as_u64().unwrap() as usize,maximum_capacity_bytes:law["mountCapacityStockBytes"].as_u64().unwrap() as usize,maximum_release_bytes:law["mountReleaseStockBytes"].as_u64().unwrap() as usize,maximum_depth:128},lifetime_fuel:10_000_000,lifetime_budget_us:10_000_000};
    let mut caller=ResidentNativeCaller::new(operation,||Some(1),site).unwrap();assert!((0..4096).any(|_|caller.admit_step().unwrap()));
    let mut source=OriginalNativeDecodeSource::empty(OriginalNativeDecodePolicy{maximum_owned_bytes:1<<20});assert!((0..4096).any(|_|caller.turn(|cx|source.admit_step(cx)).unwrap()));
    let mut denied=false;let mut mounted=false;let mut issuer_denied=false;let mut issuer_receipt=false;let mut requested=0usize;let mut released=0usize;let mut refusal_coordinates=String::new();let mut history=[(0u8,0usize,0usize,0usize,0usize);16];let mut history_index=0usize;let mut last_binding=(None,0u64,0usize,0usize);let mut reported_items=0usize;let mut callback_count=0usize;
    for _ in 0..1_000_000 {let mut step=None;let mut settled=false;
        let turn=caller.turn(|cx|{let outcome=source.receive_step(cx,|control,grant|{
            let birth=assembly.phase()==DurableOwnedThreeStoreMapAssemblyPhaseV1::Binding&&assembly.prepared.as_ref().is_some_and(|prepared|prepared.binding_step()==15);
            let issuer_short=assembly.phase()==DurableOwnedThreeStoreMapAssemblyPhaseV1::Binding&&!issuer_denied;let reject=birth&&!denied;let local=if issuer_short{semio_os_store_one_item::ArtifactStoreOneItemGrant{maximum_copy_bytes:0,..semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant)}}else if reject{semio_os_store_one_item::ArtifactStoreOneItemGrant{maximum_capacity_bytes:0,..semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant)}}else{semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant)};
            let before=control.actual_work();let before_owned=control.owned_bytes();let before_phase=assembly.phase();let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||assembly.advance(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES,local,control));
            if control.owned_bytes()!=before_owned{let reported=match &result{Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(_,p))=>p.retained_capacity_bytes,_=>0};history[history_index%history.len()]=(before_phase as u8,before_owned,control.owned_bytes(),reported,heap.requested_bytes);history_index+=1;}
            if before_phase==DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingDrawing&&assembly.failure.is_some(){refusal_coordinates=format!("owned_before={before_owned}, owned_after={}, maximum={}, grant={grant:?}, result={result:?}, history={history:?}",control.owned_bytes(),control.maximum_bytes());}
            if issuer_short{assert!(matches!(&result,Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)));assert_eq!(control.actual_work(),before);assert!(assembly.prepared.is_some());issuer_denied=true;}
            if reject{assert!(matches!(&result,Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)));assert!(assembly.parent.is_some()&&assembly.drawing.is_some()&&assembly.value.is_some()&&assembly.prepared.is_some());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));denied=true;}
            else if birth||assembly.phase()==DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted{requested+=heap.requested_bytes;released+=heap.released_bytes;}
            let progress=match &result{Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(phase,progress))=>{if *phase==DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted{assert!(denied&&progress.copied_bytes>0&&progress.retained_capacity_bytes>0);assert_eq!((requested,released),(progress.retained_capacity_bytes,progress.released_bytes));mounted=true;}*progress},Err(DurableOwnedGroupDecisionError::Retirement(error))=>error.retained_progress(),_=>Default::default()};
            callback_count+=1;reported_items+=progress.copied_items;let work=u64::try_from(control.actual_work()-before).unwrap();if before_phase==DurableOwnedThreeStoreMapAssemblyPhaseV1::Binding{last_binding=(assembly.prepared.as_ref().map(|prepared|prepared.binding_step()),work,progress.copied_bytes,progress.retained_capacity_bytes);}if !issuer_receipt&&before_phase==DurableOwnedThreeStoreMapAssemblyPhaseV1::Binding&&progress.copied_items!=0{assert!(work>=1,"issuer capture must charge actual original Work");issuer_receipt=true;}step=Some(result);OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant,progress,work}
        })?;if let Some(outcome)=outcome{assert!(outcome.receiving_refusal.is_none());settled=true;}Ok(())});if let Err(error)=turn{panic!("assembly Source turn refused: {error:?}; last={last_binding:?}; callbacks={callback_count}; items={reported_items}; phase={:?}; binding={}",assembly.phase(),assembly.binding_witness());}
        if let Some(Err(error))=step{panic!("assembly mount refused: {error}; step={:?}; binding={}",assembly.prepared.as_ref().map(|prepared|prepared.binding_step()),assembly.binding_witness());}if (mounted&&settled)||assembly.phase()==DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal{break;}
    }
    assert!(issuer_denied&&issuer_receipt&&denied&&mounted,"real original Source must admit the measured mounted birth: denied={denied}, mounted={mounted}, binding={:?}, failure={:?}, {refusal_coordinates}, {}",assembly.prepared.as_ref().map(|prepared|prepared.binding_step()),assembly.failure,assembly.closing_witness());
    let mut host=None;
    for _ in 0..4096{let mut settled=false;caller.turn(|cx|{let outcome=source.receive_step(cx,|control,grant|{let before=control.actual_work();let progress=control.with_effect(grant,1,|_,effect|assembly.take_mounted_host_into(&mut host,effect)).expect("mounted owner Work").expect("mounted owner effect").expect("mounted owner transfer").unwrap_or_default();let work=u64::try_from(control.actual_work()-before).unwrap();OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant,progress,work}})?;if let Some(outcome)=outcome{assert!(outcome.receiving_refusal.is_none());settled=true;}Ok(())}).unwrap();if host.is_some()&&settled{break;}}
    let mut host=host.expect("funded original mounted host");assert!(host.cancel());
    let mut terminal=false;
    for _ in 0..65536{let mut step=None;let mut settled=false;caller.native_retirement_turn(|cx|{let outcome=source.close_producer_step(cx,|control,grant|{let before=control.actual_work();let result=host.advance(semio_os_store_one_item::ArtifactStoreOneItemGrant::from_retained(grant),control);let progress=match &result{Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(_,progress))=>*progress,Err(DurableOwnedGroupDecisionError::Retirement(error))=>error.retained_progress(),_=>Default::default()};let work=u64::try_from(control.actual_work()-before).unwrap();step=Some(result);OriginalNativeDecodeIssued{value:Ok::<(),ValueError>(()),grant,progress,work}})?;if let Some(outcome)=outcome{assert!(outcome.receiving_refusal.is_none());settled=true;}Ok(())}).unwrap();if matches!(step,Some(Ok(DurableOwnedThreeStoreCommitAdvanceV1::Complete))){terminal=true;}if terminal&&settled{break;}if let Some(Err(error))=step{panic!("mounted cancellation refused: {error}");}}
    let owners=host.take_terminal_owners().expect("mounted host returned original stores");let (mut parent,mut drawing,mut value)=(ArtifactStore(owners.parent,None),ArtifactStore(owners.drawing,None),ArtifactStore(owners.value,None));drop(owners.sink);close_demo_artifact_store(&mut value);close_demo_artifact_store(&mut drawing);close_demo_artifact_store(&mut parent);
    for _ in 0..4096{caller.native_retirement_turn(|cx|{source.close_step(cx)?;Ok(())}).unwrap();if source.terminal_is_empty(){break;}}assert!(source.terminal_is_empty());for _ in 0..4096{if caller.close_step().unwrap(){return;}}panic!("mounted birth Source did not close");
}

#[semio_framework_async_macros::async_test]
async fn store_paged_birth_uses_its_exact_quote_and_preserves_denied_inputs() {
    let mut store=store("source-birth-quote").await;
    let factory=Arc::new(DemoOneItemPreparationFactory::admissible()) as Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot,DemoMutation>>;
    let full=semio_framework_value::testing::physical_test_close_grant();
    let mut marker=None;
    let actor=semio_framework_value::SharedUtf8::admit("quoted-actor".to_owned(),full,&mut marker).result.unwrap_or_else(|(error,_)|panic!("funded actor: {error}")).0;
    let mut actor=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(actor));
    let mut pages=semio_os_store_one_item_publication::ArtifactMutationPages::new(1).unwrap();
    pages.admit_page(full).unwrap();pages.push(DemoMutation::SetN(SetN{n:17})).unwrap();
    let mut pages=Some(pages);
    let demand=store.apply_batch_birth_demand(true,&factory).unwrap();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let operation=semio_framework_job::OperationId(71);let generation=store.generation_now();let revision=store.content_revision_now();
    let denied=store.admit_apply_batch_with_pages(operation,generation,revision,&mut actor,&mut Vec::new(),&mut pages,HistoryLane::Document,Some(&factory),&mut None,None,None,false,RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..grant}).unwrap();
    assert!(denied.is_none());assert!(actor.as_ref().is_some_and(|owner|owner.original_is_untouched()));assert_eq!(pages.as_ref().unwrap().len(),1);
    let (mut publication,receipt)=store.admit_apply_batch_with_pages(operation,generation,revision,&mut actor,&mut Vec::new(),&mut pages,HistoryLane::Document,Some(&factory),&mut None,None,None,false,grant).unwrap().expect("exact quote admits the original inputs");
    assert_eq!((receipt.copied_bytes,receipt.retained_capacity_bytes),(demand.copy_bytes,demand.capacity_bytes));assert!(actor.is_none()&&pages.is_none());
    publication.begin_close();close_durable_publication(&mut publication);close_demo_artifact_store(&mut store);
}
