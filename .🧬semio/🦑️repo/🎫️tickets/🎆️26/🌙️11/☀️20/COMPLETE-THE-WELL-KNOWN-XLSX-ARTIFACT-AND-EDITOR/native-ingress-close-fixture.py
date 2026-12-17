from pathlib import Path
import shutil
import subprocess

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-ingress-recovery"
s=(g/"paste-ingress-owner"/"fixture.rs").read_text()
s=s.replace("#[derive(Default)] pub struct OriginalConstructionAdmission;","""#[derive(Default)] pub struct OriginalConstructionAdmission;
impl OriginalConstructionAdmission {
    fn terminal_is_empty(&self)->bool { true }
    fn retire_step(&mut self,_:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,ValueError>{Ok(InteractiveJobCloseStep::Complete)}
}""")
s=s.replace("pub refused:bool","pub refused:Option<FailureProof>")
s=s.replace("refused:false","refused:None")
s=s.replace("self.refused=true;","self.refused=Some(FailureProof(Some(action_packet::ActionPacketFailure)));")
s=s.replace("pub fn refused(&self)->Option<&()>{self.refused.then_some(&())}", """pub fn refused(&self)->Option<&FailureProof>{self.refused.as_ref()}
        pub fn native_failure_demand(&self)->Result<Option<RetirementDemand>,ValueError>{Ok(None)}
        pub fn return_native_failure(&mut self,_:&AdvanceContext<'_,A>,_:&mut Option<native_decoding::NativeReceivingEffectOutcome<ValueError>>,_:&mut StepContext<'_>)->Result<bool,ValueError>{unreachable!()}
        pub fn receive_is_pending(&self)->bool{false}
        pub fn recover(&mut self,_:&mut AdvanceContext<'_,A>,_:&mut StepContext<'_>)->Result<(),ValueError>{unreachable!()}
        pub fn close_accepted(&mut self,_:&AdvanceContext<'_,A>,_:&mut StepContext<'_>)->Result<bool,ValueError>{self.accepted=None;Ok(true)}
        pub fn close_failure(&mut self,_:&AdvanceContext<'_,A>,_:&mut StepContext<'_>)->Result<bool,ValueError>{self.refused=None;Ok(true)}
        pub fn return_failure(&mut self,_:&AdvanceContext<'_,A>,out:&mut Option<action_packet::ActionPacketFailure>,_:&mut StepContext<'_>)->Result<bool,ValueError>{*out=self.refused.as_mut().unwrap().0.take();Ok(true)}
        pub fn terminal_is_empty(&self)->bool{self.authority.is_none()&&self.accepted.is_none()&&self.refused.is_none()&&!self.settling}""")
s=s.replace("pub mod round {\n    use super::*;", """pub mod round {
    use super::*;
    pub struct FailureProof(Option<action_packet::ActionPacketFailure>);
    impl FailureProof {pub fn failure(&self)->Option<&action_packet::ActionPacketFailure>{self.0.as_ref()}}""",1)
s=s.replace("pub fn receiving_body(self:Pin<&Self>)->Result<usize,ValueError>{Ok(12)}", """pub fn receive_is_pending(self:Pin<&Self>)->bool{false}
        pub fn recover(self:Pin<&mut Self>,_:&mut BirthContext<'_,A>,_:&mut StepContext<'_>)->Result<(),ValueError>{unreachable!()}
        pub fn cancel_unstarted(self:Pin<&mut Self>,_:&BirthContext<'_,A>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
            let turn=move_phase(self,6,e);
            RetainedWorkOutcome{result:turn.result.map(|_|Some(Default::default())),work:turn.work}
        }
        pub fn receiving_body(self:Pin<&Self>)->Result<usize,ValueError>{Ok(12)}""")
s+="\n"+(t/"native-ingress-close-tests.inc").read_text()
f=o/"owner-fixture.rs"
f.write_text(s)
r=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([r,"--edition=2024","--test",str(f),"-o",str(o/"owner-fixture")],check=True)
subprocess.run([str(o/"owner-fixture")],check=True)
