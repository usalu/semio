//! 🧪️ The canonical sealer delegates the exact live retirement Work and pays terminal release.

#[path="../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit/♻️active-close/🦀️.rs"]
mod active_close;
use semio_framework_value::{ErasedSnapshotRetirement,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};

struct Probe{calls:Arc<AtomicUsize>,drops:Arc<AtomicUsize>,done:bool,units:u64,body:usize}
impl Drop for Probe{fn drop(&mut self){self.drops.fetch_add(1,Ordering::SeqCst);}}
impl ErasedSnapshotRetirement for Probe{
    fn terminal_is_empty(&self)->bool{self.done}
    fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{assert_eq!(body,self.body);Ok(self.units)}
    fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(1)}
    fn next_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}
    fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
    fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}
    fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
        assert_eq!(body,self.body);self.calls.fetch_add(1,Ordering::SeqCst);assert!(effect.performed(self.units).unwrap());self.done=true;
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})),work:u128::from(self.units)})
    }
}

#[test]
fn canonical_active_close_uses_child_work_then_a_separate_paid_box_release(){
    let law:serde_json::Value=serde_json::from_str(include_str!("sealer-active-close.json")).unwrap();let units=law["work"].as_u64().unwrap();let body=law["body"].as_u64().unwrap() as usize;let calls=Arc::new(AtomicUsize::new(0));let drops=Arc::new(AtomicUsize::new(0));
    let mut slot:Option<Box<dyn ErasedSnapshotRetirement>>=Some(Box::new(Probe{calls:Arc::clone(&calls),drops:Arc::clone(&drops),done:false,units,body}));let original=slot.as_ref().unwrap().as_ref() as *const dyn ErasedSnapshotRetirement as *const ();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:64,maximum_release_bytes:4096,maximum_depth:8};
    for(index,row) in law["cases"].as_array().unwrap().iter().enumerate(){
        let expected=if index<2{units}else{1};assert_eq!(active_close::work(slot.as_ref().unwrap().as_ref(),body).unwrap(),expected);
        let available=row["available"].as_u64().unwrap();let((poll,heap),actual)=semio_framework_value::testing::with_effect(grant,available,&mut None,|effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||active_close::step(&mut slot,body,effect)));
        let RetainedWorkPoll::Complete(turn)=poll else{panic!("probe unexpectedly remained pending")};let step=turn.result.unwrap();assert_eq!(actual,turn.work);assert_eq!(calls.load(Ordering::SeqCst),row["calls"].as_u64().unwrap() as usize);assert_eq!(step.progress().copied_bytes,row["progress"].as_u64().unwrap() as usize);
        if index==0||index==2{assert_eq!(actual,0);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(slot.as_ref().unwrap().as_ref() as *const dyn ErasedSnapshotRetirement as *const (),original);}
        if index==3{assert_eq!(actual,1);assert_eq!(step.progress().released_bytes,std::mem::size_of::<Probe>());assert_eq!(drops.load(Ordering::SeqCst),1);assert!(slot.is_none());}
    }
}

#[test]
fn canonical_terminal_factory_slot_is_cleared_only_with_its_own_work_and_grant(){
    struct Marker{drops:Arc<AtomicUsize>,terminal:bool}
    impl Drop for Marker{fn drop(&mut self){self.drops.fetch_add(1,Ordering::SeqCst);}}
    let drops=Arc::new(AtomicUsize::new(0));let mut slot=Some(Marker{drops:Arc::clone(&drops),terminal:false});let demand=active_close::clear_demand::<Marker>();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:demand.depth};
    let(poll,work)=semio_framework_value::testing::with_effect(grant,1,&mut None,|effect|active_close::clear(&mut slot,|owner|owner.terminal,effect));let RetainedWorkPoll::Complete(turn)=poll else{panic!("nonterminal slot unexpectedly pending")};assert!(turn.result.is_err());assert_eq!(work,0);assert!(slot.is_some());
    slot.as_mut().unwrap().terminal=true;
    for (allowed,units) in [(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant},1),(grant,0)]{
        let(poll,work)=semio_framework_value::testing::with_effect(allowed,units,&mut None,|effect|active_close::clear(&mut slot,|owner|owner.terminal,effect));let RetainedWorkPoll::Complete(turn)=poll else{panic!("denied slot unexpectedly pending")};assert_eq!(turn.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!(work,0);assert!(slot.is_some());assert_eq!(drops.load(Ordering::SeqCst),0);
    }
    let(poll,work)=semio_framework_value::testing::with_effect(grant,1,&mut None,|effect|active_close::clear(&mut slot,|owner|owner.terminal,effect));let RetainedWorkPoll::Complete(turn)=poll else{panic!("funded slot unexpectedly pending")};assert_eq!(work,1);assert_eq!(turn.result.unwrap().progress().copied_bytes,demand.copy_bytes);assert!(slot.is_none());assert_eq!(drops.load(Ordering::SeqCst),1);
}

#[test]
fn canonical_terminal_real_factory_authority_keeps_a_separate_paid_clear(){
    use semio_framework_value::{FactoryAuthority,FactoryRetirement,OwnedValueRetirementFactory};
    let original=Arc::new(OwnedValueRetirementFactory::<u8>::default());let erased:Arc<dyn FactoryRetirement>=original.clone();let mut factory=FactoryAuthority::new(erased);
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
    for _ in 0..256{
        if factory.terminal_is_empty(){break;}
        let units=factory.next_computational_work(grant.maximum_copy_bytes).unwrap();let(mut result,mut performed)=(None,0);
        let(_,actual)=semio_framework_value::testing::with_effect(grant,units,&mut None,|effect|{semio_framework_value::retained_clone::with_original_invocation(None,effect,&mut |effect|{let before=effect.performed_boundary();result=Some(factory.step(grant.maximum_copy_bytes,effect));performed=effect.performed_since(before).unwrap();}).unwrap();});
        let RetainedWorkPoll::Complete(turn)=result.unwrap() else{panic!("real shared factory remained pending")};turn.result.unwrap();assert_eq!(actual,performed);assert!(actual<=u128::from(units));
    }
    assert!(factory.terminal_is_empty());assert_eq!(Arc::strong_count(&original),1);let mut slot=Some(factory);let d=active_close::clear_demand::<FactoryAuthority>();let exact=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:d.depth};
    let(denied,work)=semio_framework_value::testing::with_effect(exact,0,&mut None,|effect|active_close::clear(&mut slot,FactoryAuthority::terminal_is_empty,effect));let RetainedWorkPoll::Complete(turn)=denied else{panic!("denied real factory clear remained pending")};assert_eq!(turn.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!(work,0);assert!(slot.is_some());
    let(done,work)=semio_framework_value::testing::with_effect(exact,1,&mut None,|effect|active_close::clear(&mut slot,FactoryAuthority::terminal_is_empty,effect));let RetainedWorkPoll::Complete(turn)=done else{panic!("real factory clear remained pending")};assert_eq!(turn.result.unwrap().progress().copied_bytes,d.copy_bytes);assert_eq!(work,1);assert!(slot.is_none());assert_eq!(Arc::strong_count(&original),1);
}

#[test]
fn canonical_boxed_close_quotes_the_wrapper_minimum_for_zero_work_child(){
    let law:serde_json::Value=serde_json::from_str(include_str!("sealer-active-close.json")).unwrap();let zero=&law["zeroChild"];
    let calls=Arc::new(AtomicUsize::new(0));let drops=Arc::new(AtomicUsize::new(0));let mut slot:Option<Box<dyn ErasedSnapshotRetirement>>=Some(Box::new(Probe{calls:Arc::clone(&calls),drops:Arc::clone(&drops),done:false,units:zero["work"].as_u64().unwrap(),body:7}));
    assert_eq!(active_close::work(slot.as_ref().unwrap().as_ref(),7).unwrap(),zero["wrapperCeiling"].as_u64().unwrap());
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:0,maximum_release_bytes:4096,maximum_depth:8};
    let(denied,work)=semio_framework_value::testing::with_effect(grant,0,&mut None,|effect|active_close::step(&mut slot,7,effect));let RetainedWorkPoll::Complete(turn)=denied else{panic!("zero ceiling unexpectedly pending")};assert_eq!(turn.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!(work,0);assert_eq!(calls.load(Ordering::SeqCst),0);
    let(done,work)=semio_framework_value::testing::with_effect(grant,1,&mut None,|effect|active_close::step(&mut slot,7,effect));let RetainedWorkPoll::Complete(turn)=done else{panic!("funded zero-work child unexpectedly pending")};assert_eq!(turn.result.unwrap().progress().copied_bytes,1);assert_eq!(work,0);assert_eq!(calls.load(Ordering::SeqCst),1);
    let(done,work)=semio_framework_value::testing::with_effect(grant,1,&mut None,|effect|active_close::step(&mut slot,7,effect));let RetainedWorkPoll::Complete(turn)=done else{panic!("terminal box unexpectedly pending")};turn.result.unwrap();assert_eq!(work,1);assert!(slot.is_none());assert_eq!(drops.load(Ordering::SeqCst),1);
}
