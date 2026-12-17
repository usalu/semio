//! 🔐️ Original-owned bounded verification of one blob response.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,ValueError,paged::PagedBytes};
use semio_plugin_decl_app::ActivationLease;
use protocol::channel::archive_ingress::blob_page::{BlobPageLoan,session::{BlobPageIngress,VerifiedOwnedBlobPage}};

/// 📄️ Verifies one host response under its exact mounted activation and original worker.
pub struct ArchiveBlobResponse {
    activation: ActivationLease,
    source: OriginalSourceBinding,
    ingress: BlobPageIngress,
    expected: usize,
    cancelled: bool,
    terminal: bool,
}
impl ArchiveBlobResponse {
    /// 🌱️ Admits a caller-owned verified-page builder under the original worker grant.
    pub fn admit(loan: BlobPageLoan, activation: &ActivationLease, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if !activation.matches(activation) { return Err(ValueError::invariant("blob response activation is not live").into()); }
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()};
        if cx.should_yield()||cx.fuel_remaining()==0||!progress.fits(cx.retained_grant()){return Ok(None)}
        let ingress=BlobPageIngress::new(loan)?;
        let expected=56+(loan.size-u64::from(loan.index)*65480).min(65480) as usize;
        let owner=Self{activation:activation.clone(),source:OriginalSourceBinding::borrow(cx),ingress,expected,cancelled:false,terminal:false};
        cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(Some(owner))
    }
    fn validate(&self, activation:&ActivationLease,cx:&StepContext<'_>)->Result<(),ValueError>{
        cx.original_source_parent()?;
        if !self.activation.matches(activation)||!self.source.matches(cx){return Err(ValueError::invariant("blob response source or activation mismatch"))}Ok(())
    }
    /// ▶️ Copies or verifies a bounded slice, or hands off the authenticated page.
    pub fn step(&mut self,activation:&ActivationLease,input:&[u8],cx:&mut StepContext<'_>)->Result<Option<VerifiedOwnedBlobPage>,OriginalTurnFailure>{
        self.validate(activation,cx)?;
        if self.cancelled||self.terminal||input.len()!=self.expected{return Err(ValueError::invariant("blob response size or state mismatch").into())}
        if cx.should_yield(){return Ok(None)}
        let offset=self.ingress.accepted();let grant=cx.retained_grant();
        if offset<input.len(){let end=(offset+4096).min(input.len());let Some((answer,work))=cx.with_original_effect(grant,|_,effect|self.ingress.push(offset,&input[offset..end],effect))?else{return Ok(None)};cx.consume_work(work);cx.consume_retained(answer?)?;return Ok(None)}
        if !self.ingress.ready(){let Some((answer,work))=cx.with_original_effect(grant,|_,effect|self.ingress.verify(effect))?else{return Ok(None)};cx.consume_work(work);cx.consume_retained(answer?)?;return Ok(None)}
        let Some((answer,work))=cx.with_original_effect(grant,|_,effect|self.ingress.take(effect))?else{return Ok(None)};cx.consume_work(work);if let Some((page,progress))=answer?{cx.consume_retained(progress)?;self.terminal=true;return Ok(Some(page))}Ok(None)
    }
    /// 🪹️ The ingress has transferred its entire page backing.
    pub fn terminal_is_empty(&self)->bool { self.terminal }
    /// 🛑️ Cancels and transfers unverified page backing to its original retirement owner.
    pub fn cancel(&mut self,activation:&ActivationLease,cx:&mut StepContext<'_>)->Result<Option<PagedBytes<{isize::MAX as usize}>>,OriginalTurnFailure>{
        cx.original_source_parent()?;
        if !self.activation.same_owner(activation)||!self.source.matches(cx){return Err(ValueError::invariant("blob response retirement source or owner mismatch").into())}
        if self.terminal{return Ok(None)}
        if !self.cancelled{let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||!p.fits(cx.retained_grant()){return Ok(None)}self.ingress.cancel();self.cancelled=true;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(None)}
        let grant=cx.retained_grant();let Some((answer,work))=cx.with_original_effect(grant,|_,effect|self.ingress.take_unverified(effect))?else{return Ok(None)};cx.consume_work(work);if let Some((bytes,progress))=answer?{cx.consume_retained(progress)?;self.terminal=true;return Ok(Some(bytes))}Ok(None)
    }
}
