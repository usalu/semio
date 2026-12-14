//! 📐 Source-bound destination proof for a recognized local range expression.
use super::{Arc,NumericPreview,OriginalTurnFailure,OriginalWorksheetRead,RangeExpression,RangeExpressionStatus,RangeExpressionWork,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,XlsxSnapshot,receive_original_retained_work,size_of};
use semio_plugin::retained_command::__job::OriginalSourceBinding;

/// 🚦 Whether the calculator can use the recognized range for this destination.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RangeDestinationRelation { Broadcast, Elementwise, NeedGeneral }

fn relation(source:(u32,u32,u32,u32),destination:(u32,u32,u32,u32))->RangeDestinationRelation {
    let (a,b,c,d)=source;let (e,f,g,h)=destination;
    if a==0||e==0||a>c||b>d||e>g||f>h||a<=g&&e<=c&&b<=h&&f<=d { return RangeDestinationRelation::NeedGeneral; }
    if a==c&&b==d { return RangeDestinationRelation::Broadcast; }
    if c-a==g-e&&d-b==h-f { RangeDestinationRelation::Elementwise } else { RangeDestinationRelation::NeedGeneral }
}

/// 🧷 Holds only a paid fixed-size result bound to the exact original preview and range work.
pub struct RangeDestination {
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,preview:usize,work:usize,
    expression:RangeExpression,bounds:(u32,u32,u32,u32),relation:RangeDestinationRelation,settled:bool,closed:bool,
}
impl Drop for RangeDestination { fn drop(&mut self){assert!(std::thread::panicking()||self.closed,"range destination needs paid retirement")} }
impl RangeDestination {
    /// 📏 Quotes the fixed proof and its settlement marker.
    pub fn birth_demand()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()} }
    /// 🎟️ Publishes only after authenticating the completed range and original destination in the paid turn.
    pub fn receive(work:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("range destination output occupied").into())}
        let RangeExpressionStatus::Complete(expression)=work.status(read,generation,revision,owner,preview,cx)? else{return Err(ValueError::invariant("completed range expression required").into())};
        let bounds=preview.destination_bounds(read,generation,revision,owner,cx)?;
        let (height,width)=expression.shape();let count=u64::from(height)*u64::from(width);
        let (first_row,first_col)=expression.coordinate(0).ok_or_else(||ValueError::invariant("range source is empty"))?;
        let (last_row,last_col)=expression.coordinate(count-1).ok_or_else(||ValueError::invariant("range source end absent"))?;
        let result=relation((first_row,first_col,last_row,last_col),bounds);
        let lease=read.lease().ok_or_else(||ValueError::invariant("range destination lease absent"))?;
        let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;let pointer=std::ptr::from_ref(preview) as usize;let work_pointer=std::ptr::from_ref(work) as usize;let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((turn,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if work.status(read,generation,revision,owner,preview,cx).map_err(|_|ValueError::invariant("range source changed during admission"))?!=RangeExpressionStatus::Complete(expression)||preview.destination_bounds(read,generation,revision,owner,cx)?!=bounds{return Err(ValueError::invariant("range destination changed during admission"))}
            *output=Some(Self{binding,lease,snapshot,preview:pointer,work:work_pointer,expression,bounds,relation:result,settled:false,closed:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result:turn,work:units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,work:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled||self.closed||!self.binding.matches(cx)||!read.matches_turn(cx)||read.lease()!=Some(self.lease)||!read.matches(generation,revision,owner)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||std::ptr::from_ref(preview) as usize!=self.preview||std::ptr::from_ref(work) as usize!=self.work||work.status(read,generation,revision,owner,preview,cx)?!=RangeExpressionStatus::Complete(self.expression)||preview.destination_bounds(read,generation,revision,owner,cx)?!=self.bounds{return Err(ValueError::invariant("range destination source changed").into())}Ok(())
    }
    /// 📍 Returns the authenticated calculator relation.
    pub fn status(&self,work:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<RangeDestinationRelation,OriginalTurnFailure>{self.current(work,read,generation,revision,owner,preview,cx)?;Ok(self.relation)}
    /// 🔢 Maps one destination offset to its source, or refuses an unsupported or out-of-range request.
    pub fn source_coordinate(&self,index:u64,work:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<Option<(u32,u32)>,OriginalTurnFailure>{
        self.current(work,read,generation,revision,owner,preview,cx)?;let (a,b,c,d)=self.bounds;let count=u64::from(c-a+1)*u64::from(d-b+1);if index>=count{return Ok(None)}
        Ok(match self.relation{RangeDestinationRelation::NeedGeneral=>None,RangeDestinationRelation::Broadcast=>self.expression.coordinate(0),RangeDestinationRelation::Elementwise=>self.expression.coordinate(index)})
    }
    /// 📏 Quotes returning the fixed proof.
    pub fn close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ♻️ Returns the proof on the same original retirement source, even after staleness.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(ValueError::invariant("range destination retirement source changed").into())}
        let demand=Self::close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((turn,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mut value=output.take().expect("range destination checked");value.closed=true;drop(value);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result:turn,work:units})?;Ok(output.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rectangle_relation_matches_neutral_vectors(){
        for line in include_str!("range-destination.tsv").lines(){let columns:Vec<_>=line.split('\t').collect();let n:Vec<u32>=columns[..8].iter().map(|value|value.parse().unwrap()).collect();let expected=match columns[8]{"broadcast"=>RangeDestinationRelation::Broadcast,"elementwise"=>RangeDestinationRelation::Elementwise,"general"=>RangeDestinationRelation::NeedGeneral,_=>panic!("fixture relation")};assert_eq!(relation((n[0],n[1],n[2],n[3]),(n[4],n[5],n[6],n[7])),expected)}
    }
}
