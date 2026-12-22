//! 🔺️ Admitted batched transforms retain their original mutation and snapshot bindings.
use crate::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations_fields::batch_output;
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneRef,RetainedCloneStep,retained_clone_grant_admits}};
use super::batch_plan::FrameSelectionPlan;
use std::{mem::size_of,ops::{Deref,DerefMut}};
fn fault()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"batch sparse output original custody is invalid")}
fn input(m:&mut LayoutMutation)->Result<(&mut String,&mut Vec<String>),ValueError>{match m{LayoutMutation::DragFrames(p)=>Ok((&mut p.page_id,&mut p.targets)),LayoutMutation::RotateFrames(p)=>Ok((&mut p.page_id,&mut p.targets)),LayoutMutation::ScaleFrames(p)=>Ok((&mut p.page_id,&mut p.targets)),_=>Err(fault())}}
/// 🧳 The concrete mutation adapter verifies original authority before every output turn.
#[derive(Default)]
pub struct BatchOutput(batch_output::BatchOutput);
impl Deref for BatchOutput{type Target=batch_output::BatchOutput;fn deref(&self)->&Self::Target{&self.0}}
impl DerefMut for BatchOutput{fn deref_mut(&mut self)->&mut Self::Target{&mut self.0}}
impl BatchOutput{
 pub fn demand(&self,plan:&FrameSelectionPlan,m:RetainedCloneRef<'_,LayoutMutation>,b:RetainedCloneRef<'_,LayoutSnapshot>)->Result<RetirementDemand,ValueError>{plan.verify(m,b)?;self.0.demand(plan,size_of::<LayoutMutation>())}
 pub fn advance(&mut self,source:&mut Vec<LayoutMutation>,plan:&FrameSelectionPlan,m:RetainedCloneRef<'_,LayoutMutation>,b:RetainedCloneRef<'_,LayoutSnapshot>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let g=effect.grant();let d=self.demand(plan,m,b)?;if !retained_clone_grant_admits(g,d)||effect.remaining_work_units()?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}if !effect.performed(1)?{return Err(fault())}let payload=source.last_mut().ok_or_else(fault)?;let address=payload as *mut LayoutMutation as usize;let kind=matches!(payload,LayoutMutation::RotateFrames(_));let scale=matches!(payload,LayoutMutation::ScaleFrames(_));let(page,targets)=input(payload)?;self.0.advance_admitted(plan,address,kind,scale,page,targets,d,effect)}
}
