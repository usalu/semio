//! 🧪️ Every Flow field retains logical work and actual allocation custody under independent grants.

use crate::FlowHostSnapshot;
use semio_framework_value::{retirement::controlled::ControlledRetirement,retained_clone::RetainedCloneGrant};

pub(crate) fn observe<T>(operation:impl FnOnce()->T)->(T,usize,usize) {let (value,(born,freed))=semio_framework_value_testing_allocator::observe_retirement_allocations(operation);(value,born,freed)}


pub(crate) trait Stepper{fn poll(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll;}
impl Stepper for crate::retained::FlowRetirement{fn poll(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{self.step(body,effect)}}
impl<T:semio_framework_value::retirement::RetireOwned> Stepper for ControlledRetirement<T>{fn poll(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{self.step(body,effect)}}
/// 🧵️ Drives one grant-selected close step under a real original action; the drive proves the heap equals the recorded progress, so the receipt is the observation.
pub(crate) fn observe_step<S:Stepper>(owner:&mut S,body:usize,grant:RetainedCloneGrant)->(semio_framework_value::RetainedCloneStep,usize,usize) {
    let step=semio_framework_value_clone_source_testing::drive::drive(grant,1<<20,|effect|owner.poll(body,effect)).result.unwrap_or_else(|failure|panic!("original Flow close refused: {}",failure.into_value_error()));
    let progress=step.progress();(step,progress.retained_capacity_bytes,progress.released_bytes)
}
/// 🧵️ Drives one outcome-shaped call (reservation, admission) under a real original action and returns its recorded progress.
pub(crate) fn outcome_progress(grant:RetainedCloneGrant,call:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>)->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError> {
    let mut call=Some(call);let mut admitted=None;
    let outcome=semio_framework_value_clone_source_testing::drive::drive(grant,1<<20,|effect|{let turn=(call.take().expect("one funded turn"))(effect);let work=turn.work;let result=match turn.result{Ok(progress)=>{admitted=progress;Ok(semio_framework_value::RetainedCloneStep::Progress(progress.unwrap_or_default()))}Err(error)=>Err(error.into())};semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result,work})});
    outcome.result.map_err(|failure|failure.into_value_error())?;Ok(admitted)
}

/// ⚖️ Structural JSON equality that ignores object key order and the integer/float spelling of equal numbers: `to_value` writes every `f64` field as a float literal while the committed wire spells `0` and `1` as integers.
fn same_json(left:&semio_framework_pack_json::Value,right:&semio_framework_pack_json::Value)->bool {
    use semio_framework_pack_json::Value;
    match (left,right) {
        (Value::Object(x),Value::Object(y))=>x.len()==y.len()&&x.iter().all(|(key,value)|y.get(key).is_some_and(|other|same_json(value,other))),
        (Value::Array(x),Value::Array(y))=>x.len()==y.len()&&x.iter().zip(y.iter()).all(|(l,r)|same_json(l,r)),
        (Value::Number(x),Value::Number(y))=>x.as_f64()==y.as_f64(),
        _=>left==right,
    }
}

#[test]
fn flow_all_widget_fields_close_under_independent_work_birth_release_and_depth() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧬️fields/🔣️.json")).unwrap();
    let expected=fixture["expectedCopyBytes"].as_u64().unwrap()as usize;
    assert_eq!(fixture["ownedStrings"].as_array().unwrap().iter().map(|text|text.as_str().unwrap().len()).sum::<usize>(),expected);
    for copy in fixture["copyGrants"].as_array().unwrap() {
        let copy=copy.as_u64().unwrap()as usize;
        let totals=[0,4096].map(|padding|{
        let mut snapshot=fixture["snapshot"].clone();let note=&mut snapshot["widgets"][2]["text"];*note=format!("{}{}",note.as_str().unwrap(),"x".repeat(padding)).into();
        let wire=semio_framework_pack_json::parse(&serde_json::to_string(&snapshot).unwrap(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let (source,born,freed)=observe(||semio_framework_value::FromValue::from_value(semio_framework_pack_json::to_dsl_value(&wire)).unwrap());
        let source:FlowHostSnapshot=source;
        let serialized=semio_framework_value::ToValue::to_value(&source);
        let back=semio_framework_pack_json::from_dsl_value(&serialized);assert!(same_json(&back,&wire),"the retained snapshot serializes back to its wire fixture: {} VS {}",semio_framework_pack_json::to_string(&back),semio_framework_pack_json::to_string(&wire));
        let original=born-freed;
        let mut owner=ControlledRetirement::new(source).map_err(|(error,_)|error).unwrap();
        let (mut allocated,mut released,mut copied)=(0,0,0);
        for turn in 0..1_000_000 {
            if owner.terminal_is_empty(){break;}
            let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:owner.next_copy_byte_demand().unwrap().max(copy),maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};
            let (zero,a,r)=observe_step(&mut owner,copy,RetainedCloneGrant {maximum_items:0,..grant});assert_eq!(zero.progress().copied_items,0);assert_eq!((a,r),(0,0));
            if grant.maximum_capacity_bytes!=0 {let (denied,a,r)=observe_step(&mut owner,copy,RetainedCloneGrant {maximum_capacity_bytes:grant.maximum_capacity_bytes-1,..grant});assert_eq!(denied.progress().copied_items,0);assert_eq!((a,r),(0,0));}
            if grant.maximum_release_bytes!=0 && owner.next_copy_byte_demand().unwrap()==0 {let (denied,a,r)=observe_step(&mut owner,copy,RetainedCloneGrant {maximum_release_bytes:grant.maximum_release_bytes-1,..grant});assert_eq!(denied.progress().copied_items,0);assert_eq!((a,r),(0,0));}
            let (step,a,r)=observe_step(&mut owner,copy,grant);let progress=step.progress();assert_eq!((progress.retained_capacity_bytes,progress.released_bytes),(a,r));assert!(progress.copied_items<=1&&progress.copied_bytes<=grant.maximum_copy_bytes);allocated+=a;released+=r;copied+=progress.copied_bytes;assert!(progress.copied_items!=0,"exact Flow field grant blocked on turn {turn}");
        }
        assert!(owner.terminal_is_empty());assert_eq!(released,original+allocated);assert!(released>=expected+padding);
        copied
        });
        assert_eq!(totals[0],totals[1],"payload text is released with its backing, never charged as copied bytes");
    }
}
