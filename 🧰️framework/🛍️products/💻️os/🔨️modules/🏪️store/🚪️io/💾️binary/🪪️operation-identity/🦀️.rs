//! ⚙️ Controlled operation-source commitments with deferred original cursor retirement.
use semio_os_store_operation_wire::{ArtifactPreparedOperationCursor, ArtifactPreparedOperationSource};
use semio_framework_value::ErasedSnapshotRetirement;
use semio_os_store_canonical_json::ARTIFACT_CANONICAL_JSON_DEPTH;
use semio_framework_value::{NativeEncodeControl,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneStep,RetainedCloneProgress}};
use semio_os_vcs::io::binary::entity_identity::NativeIdentityPreimage;

#[path="📑️rows/🦀️.rs"]
mod rows;
pub use rows::OperationWireRows;
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

/// ⛽️ The least computational work one source-cursor step is granted in its own original effect.
const OPERATION_IDENTITY_STEP_WORK: u64 = 64;
/// ⏱️ The most computational work one source-cursor step may quote: the work one store turn spends on an edit.
pub const OPERATION_IDENTITY_TURN_WORK: u64 = 1 << 12;

pub struct OperationIdentityCursor{pub cursor:ArtifactPreparedOperationCursor,pub terminal:bool}
impl OperationIdentityCursor{
    pub fn new()->Self{Self{cursor:ArtifactPreparedOperationCursor::default(),terminal:false}}
    fn step(&mut self,source:ArtifactPreparedOperationSource<'_>,output:&mut [u8],control:&mut NativeEncodeControl<'_>,capacity:usize)->Result<semio_os_store_operation_wire::ArtifactPreparedOperationProgress,ValueError>{
        let held=output.len();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:self.cursor.next_minimum_copy_bytes().max(held),maximum_capacity_bytes:capacity,maximum_release_bytes:0,maximum_depth:ARTIFACT_CANONICAL_JSON_DEPTH};
        let work=self.cursor.next_work_demand(source)?.max(OPERATION_IDENTITY_STEP_WORK);
        if work>OPERATION_IDENTITY_TURN_WORK{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"operation wire source step quotes more work than one store turn may spend"));}
        control.with_effect(grant,work,|_,effect|self.cursor.advance(source,output,effect))?.ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"operation wire source step was not admitted"))?.map_err(|error|error.reason)
    }
    pub fn encode_into(&mut self,source:ArtifactPreparedOperationSource<'_>,output:&mut Vec<u8>,control:&mut NativeEncodeControl<'_>)->Result<(),ValueError>{
        control.begin_stage(0)?;
        let mut span=[0;64];
        loop{
            control.checkpoint()?;
            let capacity=self.cursor.next_capacity_byte_demand()?;control.charge(capacity)?;
            let step=self.step(source,&mut span,control,capacity)?;
            control.advance(step.processed_items.checked_add(step.copied_bytes).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"operation wire source work overflow"))?)?;
            if output.capacity()-output.len()<step.written_bytes{
                let capacity=output.capacity().saturating_mul(2).max(output.len()+step.written_bytes).max(span.len());
                control.charge(capacity-output.capacity())?;output.try_reserve_exact(capacity-output.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"operation wire output allocation failed"))?;
            }
            control.append_bytes(output,&span[..step.written_bytes])?;
            if step.complete{return Ok(());}
            if step.processed_items==0&&step.written_bytes==0&&step.copied_bytes==0&&step.retained_capacity_bytes==0{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"operation wire source exhausted its declared progress"));}
        }
    }
    pub fn commit(&mut self,source:ArtifactPreparedOperationSource<'_>,stamp:(u64,u64,u64),control:&mut NativeEncodeControl<'_>)->Result<(String,[u8;32]),ValueError>{
        let mut identity=NativeIdentityPreimage::new("mutation",control)?;let mut payload=semio_framework_hash::Hasher::new();let mut output=[0;64];
        loop{
            control.checkpoint()?;
            let capacity=self.cursor.next_capacity_byte_demand()?;control.charge(capacity)?;
            let step=self.step(source,&mut output,control,capacity)?;
            control.advance(step.processed_items.checked_add(step.copied_bytes).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"operation identity source work overflow"))?)?;
            identity.write(&output[..step.written_bytes],control)?;control.advance(step.written_bytes)?;payload.update(&output[..step.written_bytes]);
            if step.complete{break;}
            if step.processed_items==0&&step.written_bytes==0&&step.copied_bytes==0&&step.retained_capacity_bytes==0{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"operation identity source exhausted its declared progress"));}
        }
        for part in[stamp.0,stamp.1,stamp.2]{identity.write(&part.to_le_bytes(),control)?;}
        let id=identity.finish(control)?;control.begin_stage(1)?;control.advance(1)?;Ok((id,*payload.finalize().as_bytes()))
    }
}

impl ErasedSnapshotRetirement for OperationIdentityCursor{
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.cursor.retirement_demands() }
    fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> { let step=self.cursor.close(effect).map_err(|error|error.reason)?;self.terminal=step.complete;let progress=RetainedCloneProgress{copied_items:step.processed_items,copied_bytes:step.copied_bytes,retained_capacity_bytes:step.retained_capacity_bytes,released_bytes:step.released_bytes};Ok(if step.complete{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})})(); semio_framework_value::RetirementPollExit::settle(effect, result) }
    fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
    fn next_capacity_byte_demand(&self,_copy:usize)->Result<usize,ValueError>{Ok(0)}
    fn next_release_byte_demand(&self)->Result<usize,ValueError>{self.cursor.next_close_byte_demand()}
    fn next_depth_demand(&self)->Result<usize,ValueError>{self.cursor.retirement_demands().map(|demand|demand.depth)}
    fn terminal_is_empty(&self)->bool{self.terminal}
}
