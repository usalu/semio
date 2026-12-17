//! 📨️ One source-bound BlobLoad, retained response, and authenticated page.
use super::{archive_blob_request::ArchiveBlobRequest,archive_blob_response::ArchiveBlobResponse};
use semio_os_kernel as protocol;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkPoll,ValueError,paged::PagedBytes,retirement::controlled::ControlledRetirement};
use crate::{Host,requests::ActivationLease};
use protocol::channel::archive_ingress::blob_page::{BlobPageLoan,session::VerifiedOwnedBlobPage};

/// 🔒️ Keeps the request and original response alive until verifier handoff and paid close.
pub struct ArchiveBlobPageRead {
    activation:ActivationLease,loan:BlobPageLoan,request:ArchiveBlobRequest,
    response:Option<ArchiveBlobResponse>,unverified:Option<ControlledRetirement<PagedBytes<{isize::MAX as usize}>>>,delivered:bool,
}
impl ArchiveBlobPageRead {
    /// 🌱️ Binds an already funded lowercase digest address to the current load turn.
    pub fn new(instance:u32,loan:BlobPageLoan,address:String,activation:ActivationLease,cx:&StepContext<'_>)->Result<Self,(ValueError,String)>{
        let request=ArchiveBlobRequest::new(instance,loan.digest,address,cx)?;
        Ok(Self{activation,loan,request,response:None,unverified:None,delivered:false})
    }
    /// ▶️ Advances one original request, response, verifier, or authenticated page handoff.
    pub fn step(&mut self,host:&Host,activation:&ActivationLease,cx:&mut StepContext<'_>)->Result<Option<VerifiedOwnedBlobPage>,OriginalTurnFailure>{
        if !self.activation.matches(activation)||self.delivered{return Err(ValueError::invariant("blob page activation or state mismatch").into())}
        if !self.request.send(host,cx)?||!self.request.receive(cx)?{return Ok(None)}
        if self.response.is_none(){self.response=ArchiveBlobResponse::admit(self.loan,activation,cx)?;return Ok(None)}
        let bytes=match self.request.response(){Some(Ok(bytes))=>bytes,Some(Err(fault))=>return Err(fault.clone().into()),None=>return Err(ValueError::invariant("blob page response missing").into())};
        let page=self.response.as_mut().expect("response admitted").step(activation,bytes,cx)?;
        if page.is_some(){self.delivered=true}Ok(page)
    }
    /// ♻️ Returns cancelled ingress backing and retires the original host request and response.
    /// 📏️ Quotes the next page, response, or request retirement action.
    pub fn close_demand(&self,host:&Host,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
        use semio_framework_value::RetirementDemand;let fixed=|copy_bytes|RetirementDemand{copy_bytes,depth:1,..Default::default()};
        if let Some(owner)=self.unverified.as_ref(){if owner.terminal_is_empty(){return Ok(fixed(std::mem::size_of_val(&self.unverified)))}return owner.selected_demand(body)}
        if let Some(response)=self.response.as_ref(){if !response.terminal_is_empty(){return Ok(response.cancel_demand())}return Ok(fixed(std::mem::size_of_val(&self.response)))}
        self.request.close_demand(host,body)
    }
    pub fn close(&mut self,host:&Host,activation:&ActivationLease,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.activation.same_owner(activation){return Err(ValueError::invariant("blob page retirement activation mismatch").into())}
        let grant=cx.retained_grant();
        if let Some(owner)=self.unverified.as_mut(){
            if owner.terminal_is_empty(){let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.unverified),..Default::default()};if cx.retirement_should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}self.unverified=None;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
            let Some((poll,work))=cx.with_original_effect(grant,|_,effect|owner.step(grant.maximum_copy_bytes,effect))?else{return Ok(false)};cx.consume_work(work);if let RetainedWorkPoll::Complete(turn)=poll{cx.consume_retained(turn.result?.progress())?}return Ok(false)
        }
        if let Some(response)=self.response.as_mut(){
            if !response.terminal_is_empty(){response.cancel_into(activation,&mut self.unverified,cx)?;return Ok(false)}
            let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.response),..Default::default()};if cx.retirement_should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}self.response=None;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)
        }
        self.request.close(host,cx)
    }
}
