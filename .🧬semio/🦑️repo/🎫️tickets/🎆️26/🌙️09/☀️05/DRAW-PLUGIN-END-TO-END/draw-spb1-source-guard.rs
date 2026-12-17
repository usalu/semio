//! 🔐️ Revalidates one mounted Source and its current dispatch before lending an effect.
use semio_framework_job::{OriginalCallerSourceLoan,OriginalSourceBinding,StepContext};
use semio_framework_value::{RetainedAllocationEffect,ValueError,ValueRefusalKind};
use semio_framework_value_control_contract::{OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,"blob page operation changed original Source")}
pub struct SourceGuard{binding:OriginalSourceBinding,issuer:OriginalSourceTurnIssuerIdentity,roots:usize}
pub struct VerifiedDispatch{turn:OriginalSourceTurnIdentity}
impl SourceGuard{
 pub fn capture(cx:&StepContext<'_>,loan:&OriginalCallerSourceLoan)->Result<Self,ValueError>{loan.validate_context(cx)?;let turn=cx.original_source_turn_identity().ok_or_else(invalid)?;Ok(Self{binding:OriginalSourceBinding::borrow(cx),issuer:turn.issuer(),roots:loan.source_identity()?})}
 pub fn capture_parent(cx:&StepContext<'_>)->Result<Self,ValueError>{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;let turn=cx.original_source_turn_identity().ok_or_else(invalid)?;Ok(Self{binding:OriginalSourceBinding::borrow(cx),issuer:turn.issuer(),roots:parent.source_identity()?})}
 pub fn verify_parent(&self,cx:&StepContext<'_>)->Result<VerifiedDispatch,ValueError>{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;let turn=cx.original_source_turn_identity().ok_or_else(invalid)?;if !self.binding.matches(cx)||turn.issuer()!=self.issuer||parent.source_identity()?!=self.roots{return Err(invalid())}Ok(VerifiedDispatch{turn})}
 pub fn verify(&self,cx:&StepContext<'_>,loan:&OriginalCallerSourceLoan)->Result<VerifiedDispatch,ValueError>{loan.validate_context(cx)?;let turn=cx.original_source_turn_identity().ok_or_else(invalid)?;if !self.binding.matches(cx)||turn.issuer()!=self.issuer||loan.source_identity()?!=self.roots{return Err(invalid())}Ok(VerifiedDispatch{turn})}
}
impl VerifiedDispatch{#[cfg(test)]pub fn test(turn:OriginalSourceTurnIdentity)->Self{Self{turn}}pub fn permits_source(&self,source:OriginalSourceTurnIdentity,effect:&RetainedAllocationEffect<'_>)->bool{self.turn.issuer()==source.issuer()&&effect.work_source_turn()==Some(self.turn)}pub fn permits(&self,effect:&RetainedAllocationEffect<'_>)->bool{effect.work_source_turn()==Some(self.turn)}pub fn identity(&self)->OriginalSourceTurnIdentity{self.turn}}
