//! 🧳 Custody for one original TXT natural export request.
use super::{TxtEditor,natural_output::TxtNaturalOutput};
use semio_framework_job::{Generation,OperationId,OriginalTurnFailure,StepContext};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,retained_clone_grant_admits}};
use semio_plugin::{ArtifactMediaExportJobRequest,EditorApp};
use semio_plugin::app::media_contract::ArtifactMediaExportRequestRetirement;
use std::mem::size_of;

type Request=ArtifactMediaExportJobRequest<EditorApp<TxtEditor>>;
type Retirement=ArtifactMediaExportRequestRetirement<EditorApp<TxtEditor>>;
fn changed()->ValueError{ValueError::invariant("TXT natural export changed its original request or issuer")}

#[derive(Default)]
pub(super) struct TxtNaturalRequest{request:Option<Request>,retirement:Option<Retirement>,cursor:TxtNaturalOutput,issuer:Option<OriginalSourceTurnIssuerIdentity>,source:Option<(OperationId,Generation)>}
impl TxtNaturalRequest{
    pub(super) fn admit_quote()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Request>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+size_of::<Option<(OperationId,Generation)>>(),depth:1,..Default::default()}}
    pub(super) fn admit(&mut self,donor:&mut Option<Request>,cx:&StepContext<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if self.request.is_some()||self.retirement.is_some()||self.issuer.is_some()||self.source.is_some()||!self.cursor.terminal_is_empty(){return Err(changed())}
            let turn=effect.work_source_turn().ok_or_else(changed)?;
            if cx.original_source_turn_identity()!=Some(turn){return Err(changed())}
            let issuer=turn.issuer();let source=(cx.operation(),cx.generation());
            let request=donor.as_ref().ok_or_else(changed)?;
            if request.source_identity!=source||request.port!=semio_plugin::NATURAL_FILE_PORT||request.tool_id!="export-media:artifact:native"{return Err(changed())}
            let d=Self::admit_quote();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
            self.request=donor.take();self.issuer=Some(issuer);self.source=Some(source);
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn original(&self,effect:&RetainedAllocationEffect<'_>)->Result<&Request,ValueError>{
        if effect.work_source_turn().map(|turn|turn.issuer())!=self.issuer{return Err(changed())}
        let request=self.request.as_ref().ok_or_else(changed)?;if Some(request.source_identity)!=self.source{return Err(changed())}Ok(request)
    }
    fn context(&self,cx:&StepContext<'_>)->Result<&Request,OriginalTurnFailure>{
        if cx.original_source_turn_identity().map(|turn|turn.issuer())!=self.issuer||Some((cx.operation(),cx.generation()))!=self.source{return Err(changed().into())}
        Ok(self.request.as_ref().ok_or_else(changed)?)
    }
    pub(super) fn quote(&self,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{self.cursor.quote(&self.request.as_ref().ok_or_else(changed)?.snapshot,body,maximum)}
    pub(super) fn advance(&mut self,output:&mut [u8],body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(usize,RetainedCloneProgress)>>{
        let before=effect.performed_work();if let Err(error)=self.original(effect){return RetainedWorkOutcome{result:Err(error),work:0}}
        let request=self.request.as_ref().expect("checked original TXT request");let turn=self.cursor.advance(&request.snapshot,output,body,effect);
        RetainedWorkOutcome{result:turn.result,work:effect.performed_work()-before}
    }
    pub(super) fn page_quote(&self,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if body==0||maximum<3{return Ok((RetirementDemand::default(),0))}
        let(mut demand,work)=self.quote(body-1,(maximum-1).min(2))?;if work==0{return Ok((demand,0))}
        demand.copy_bytes=demand.copy_bytes.saturating_add(1);Ok((demand,work+1))
    }
    pub(super) fn advance_page(&mut self,page:&mut Vec<u8>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            self.original(effect)?;
            if page.len()==page.capacity()||body==0{return Ok(None)}
            let maximum=effect.remaining_work_units()?;if maximum<2{return Ok(None)}
            let (demand,work)=self.page_quote(body,maximum)?;
            if work==0||!retained_clone_grant_admits(effect.grant(),demand)||maximum<work||!effect.performed(1)?{return Ok(None)}
            let mut byte=[0u8;1];let step=self.advance(&mut byte,body-1,effect).result?;
            match step{Some((written,mut progress))=>{if written==1{page.push(byte[0]);progress.copied_bytes+=1}Ok(Some(progress))},None=>Ok(None)}
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    pub(super) fn advance_page_turn(&mut self,page:&mut Vec<u8>,body:usize,maximum:u64,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,OriginalTurnFailure>{
        let(demand,work)=self.page_quote(body,maximum)?;
        if work==0{return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
        semio_framework_job::close_original_source_effect_step(cx,demand,|effect|{
            let turn=self.advance_page(page,body,effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())),work:turn.work})
        })
    }
    pub(super) fn done(&self)->bool{self.cursor.done()}
    pub(super) fn push_page(&self,page:&mut Option<Vec<u8>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let request=self.context(cx)?;request.output_chunks.push_original(page,Some(&request.output_credit),cx)}
    pub(super) fn seal(&self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.done(){return Err(changed().into())}self.context(cx)?.output_chunks.seal_original(cx)}
    pub(super) fn request(&self)->Option<&Request>{self.request.as_ref()}
    pub(super) fn close_quote(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if !self.cursor.terminal_is_empty(){return Ok(self.cursor.close_quote())}
        if self.request.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Request>()+size_of::<Retirement>(),depth:1,..Default::default()})}
        if let Some(owner)=self.retirement.as_ref(){if !owner.terminal_is_empty(){return owner.retirement_demands(body)}return Ok(RetirementDemand{copy_bytes:size_of::<Option<Retirement>>(),depth:1,..Default::default()})}
        if self.issuer.is_some()||self.source.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+size_of::<Option<(OperationId,Generation)>>(),depth:1,..Default::default()})}
        Ok(RetirementDemand::default())
    }
    pub(super) fn close(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
        let before=effect.performed_work();
        if !self.terminal_is_empty()&&effect.work_source_turn().map(|turn|turn.issuer())!=self.issuer{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(changed().into()),work:0})}
        if self.cursor.terminal_is_empty(){if let Some(owner)=self.retirement.as_mut(){if !owner.terminal_is_empty(){
            return match owner.close_step(effect){RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work})}
        }}}
        let result=(||{
            if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
            if !self.cursor.terminal_is_empty(){return self.cursor.close(effect).result.map(|value|RetainedCloneStep::Progress(value.unwrap_or_default())).map_err(Into::into)}
            let d=self.close_quote(body)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if let Some(request)=self.request.take(){self.retirement=Some(Retirement::new(request))}else if self.retirement.is_some(){self.retirement=None}else{self.issuer=None;self.source=None}
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
        })();RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})
    }
    pub(super) fn terminal_is_empty(&self)->bool{self.request.is_none()&&self.retirement.is_none()&&self.cursor.terminal_is_empty()&&self.issuer.is_none()&&self.source.is_none()}
}
impl Drop for TxtNaturalRequest{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"TXT natural export retains its original request")}}
