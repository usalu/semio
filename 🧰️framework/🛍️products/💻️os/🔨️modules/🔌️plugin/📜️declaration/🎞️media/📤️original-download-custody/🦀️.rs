//! 🧺 Original download and its live Source loan remain one owned custody.
use semio_framework_job::{OriginalCallerSourceLoan, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use crate::ArtifactDownloadOutput;
type NativeCloseFailure = semio_framework_value_native_owned::native_decoding::NativeReceivingEffectFailure<semio_framework_value::OriginalRetirementFailure>;

/// 🧺 Retains the exact download beside the Source loan until paid original close.
struct OriginalDownloadPhysical { download: Option<ControlledRetirement<ArtifactDownloadOutput>>, page: Option<Vec<u8>>, page_retirement: Option<ControlledRetirement<Vec<u8>>>, page_offset: u64, page_index: usize, page_ack: Option<(u64,usize)>, last_page_ack: Option<(u64,usize)>, page_eof: bool, payload: Option<semio_framework_job_payload::RetainedPayloadBuilder>, payload_cursor: usize, payload_registry: Option<usize>, payload_registry_source: Option<usize>, native_close: semio_framework_value_native_owned::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>, native_failure: Option<NativeCloseFailure>, native_failure_retirement: Option<ControlledRetirement<NativeCloseFailure>>, native_failed: bool, native_scope: Option<u64>, native_binding: Option<semio_framework_job::OriginalSourceBinding> }
pub struct OriginalDownloadCustody { binding: semio_framework_job::OriginalSourceBinding, source: Option<OriginalCallerSourceLoan>, physical: OriginalDownloadPhysical, claim: Option<semio_framework_job::original_return_source::OriginalSourceStockSlot>, claim_release: usize, scope_claim_returned: bool, scope_claim_serial: Option<u64>, native_physical: Option<semio_framework_job::OriginalNativeLease<OriginalDownloadPhysical>>, native_identity: Option<semio_framework_job::OriginalNativeRecipientIdentity>, closing: bool }
impl OriginalDownloadPhysical {
    fn reserved_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if self.page_ack.is_some()&&self.page.is_none()&&self.page_retirement.is_none()&&self.native_close.has_no_retained_custody(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<(u64,usize)>>(),depth:1,..Default::default()})}
        if self.last_page_ack.is_some()&&self.native_close.has_no_retained_custody(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<(u64,usize)>>(),depth:1,..Default::default()})}
        if self.native_failure.is_some() && self.native_failure_retirement.is_none(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<NativeCloseFailure>>()+std::mem::size_of::<Option<ControlledRetirement<NativeCloseFailure>>>(),depth:1,..Default::default()})}
        if let Some(owner)=self.native_failure_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<ControlledRetirement<NativeCloseFailure>>>(),depth:1,..Default::default()})}else{owner.next_demand(body)}}
        if self.native_failed{return Ok(RetirementDemand::default())}
        if let Some((demand,_))=self.native_close.pending_request(){return Ok(demand)}
        if let Some(owner)=self.payload.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_framework_job_payload::RetainedPayloadBuilder>>(),depth:1,..Default::default()})}else{owner.retirement_demands()}}
        if self.page.is_some() && self.page_retirement.is_none(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<Vec<u8>>>()+std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>(),depth:1,..Default::default()})}
        if let Some(owner)=self.page_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>(),depth:1,..Default::default()})}else{owner.next_demand(body)}}
        let Some(owner)=self.download.as_ref() else{return Ok(if self.native_scope.is_some(){RetirementDemand{copy_bytes:std::mem::size_of::<Option<u64>>()+std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>(),depth:1,..Default::default()}}else{semio_framework_job::original_return_source::original_scope_return_finish_demand()})};
        if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<ControlledRetirement<ArtifactDownloadOutput>>>(),depth:1,..Default::default()})}else{owner.next_demand(body)}
    }

    fn empty()->Self{Self{download:None,page:None,page_retirement:None,page_offset:0,page_index:0,page_ack:None,last_page_ack:None,page_eof:false,payload:None,payload_cursor:0,payload_registry:None,payload_registry_source:None,native_close:Default::default(),native_failure:None,native_failure_retirement:None,native_failed:false,native_scope:None,native_binding:None}}
    fn terminal_is_empty(&self)->bool{self.download.is_none()&&self.page.is_none()&&self.page_retirement.is_none()&&self.page_ack.is_none()&&self.last_page_ack.is_none()&&self.payload.is_none()&&self.payload_registry.is_none()&&self.payload_registry_source.is_none()&&self.native_close.has_no_retained_custody()&&self.native_failure.is_none()&&self.native_failure_retirement.is_none()&&!self.native_failed&&self.native_scope.is_none()&&self.native_binding.is_none()}

    fn acknowledge_page_step(&mut self,offset:u64,length:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.last_page_ack==Some((offset,length))&&length!=0 {
            if self.page.is_some()||self.page_retirement.is_some()||cx.is_cancelled()||cx.should_yield(){return Ok(false)}
            return Ok(cx.charge_work_unit())
        }
        if self.page.is_some()||self.page_retirement.is_some()||self.page_ack!=Some((offset,length))||offset!=self.page_offset||length==0{return Err(ValueError::invariant("claimed page acknowledgement changed its offered range or retained output").into())}
        let next=offset.checked_add(u64::try_from(length).map_err(|_|ValueError::invariant("claimed page length exceeds u64"))?).ok_or_else(||ValueError::invariant("claimed page offset overflow"))?;
        let index=self.page_index.checked_add(1).ok_or_else(||ValueError::invariant("claimed page index overflow"))?;
        let bytes=2*std::mem::size_of::<Option<(u64,usize)>>()+std::mem::size_of::<u64>()+std::mem::size_of::<usize>();let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
        if !cx.retained_work_can_enter(demand)||!cx.charge_work_unit(){return Ok(false)}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;self.page_offset=next;self.page_index=index;self.page_ack=None;self.last_page_ack=Some((offset,length));Ok(true)
    }

    fn close_reserved(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll};
        use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll;
        if self.page_ack.is_some()&&self.page.is_none()&&self.page_retirement.is_none()&&self.native_close.has_no_retained_custody(){
            let bytes=std::mem::size_of::<Option<(u64,usize)>>();let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(demand)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}self.page_ack=None;return Ok(false)
        }
        if self.last_page_ack.is_some()&&self.native_close.has_no_retained_custody(){
            let bytes=std::mem::size_of::<Option<(u64,usize)>>();let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(demand)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}self.last_page_ack=None;return Ok(false)
        }
        if self.native_failure.is_some()||self.native_failure_retirement.is_some(){self.retire_native_failure(cx)?;return Ok(false)}
        if self.native_failed{return Err(ValueError::invariant("reserved download retirement failed").into())}
        if self.payload.as_ref().is_some_and(|owner|owner.terminal_is_empty())&&self.native_close.has_no_retained_custody(){
            let bytes=std::mem::size_of::<Option<semio_framework_job_payload::RetainedPayloadBuilder>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(d)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}self.payload.take();self.payload_cursor=0;return Ok(false)
        }
        if self.payload.is_none()&&self.page.is_some()&&self.page_retirement.is_none(){
            let bytes=std::mem::size_of::<Option<Vec<u8>>>()+std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(d)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}
            let page=self.page.take().unwrap();self.page_retirement=Some(match ControlledRetirement::new(page){Ok(owner)=>owner,Err((error,page))=>{self.page=Some(page);return Err(error.into())}});return Ok(false)
        }
        if self.page_retirement.as_ref().is_some_and(|owner|owner.terminal_is_empty())&&self.native_close.has_no_retained_custody(){
            let bytes=std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(d)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}self.page_retirement.take();return Ok(false)
        }
        let payload=self.payload.is_some();let page=self.page_retirement.is_some();
        if !payload&&!page&&self.download.is_none()&&self.native_close.has_no_retained_custody(){return Ok(true)}
        if !payload&&!page&&self.download.as_ref().is_some_and(|owner|owner.terminal_is_empty())&&self.native_close.has_no_retained_custody(){
            let bytes=std::mem::size_of::<Option<ControlledRetirement<ArtifactDownloadOutput>>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(d)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}
            self.download.take();return Ok(true)
        }
        let body=cx.retained_grant().maximum_copy_bytes;
        let (demand,work)=match self.native_close.pending_request(){Some(request)=>request,None=>if let Some(owner)=self.payload.as_ref(){(owner.retirement_demands()?,owner.retirement_work()?.max(1))}else if let Some(owner)=self.page_retirement.as_ref(){(owner.next_demand(body)?,owner.next_computational_work(body)?.max(1))}else{let owner=self.download.as_ref().ok_or_else(||ValueError::invariant("reserved download owner is missing"))?;(owner.next_demand(body)?,owner.next_computational_work(body)?.max(1))}};
        let mut scope=None;let mut failed=None;
        let run=cx.with_original_retirement(|cx|cx.with_native_retirement_receiving(&mut scope,StepContext::native_retirement_quote(demand,work),|native,_,_|{
            match native.receive_effect(demand,work,&mut self.native_close,|_,effect|{
                if payload{
                    let turn=self.payload.as_mut().unwrap().close_step(effect);
                    RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work}
                }else{
                    let poll=if page{self.page_retirement.as_mut().unwrap().step(effect.grant().maximum_copy_bytes,effect)}else{self.download.as_mut().unwrap().step(effect.grant().maximum_copy_bytes,effect)};
                    match poll{
                        RetainedWorkPoll::Complete(turn)=>turn,
                        RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},
                    }
                }
            })?{
                NativeReceivingEffectPoll::Pending{..}=>Ok(()),
                NativeReceivingEffectPoll::Complete(turn)=>{if let Err(error)=turn.result{failed=Some(error)}Ok(())},
            }
        }));
        if let Some(error)=failed{self.native_failure=Some(error);self.native_failed=true;}
        let ran=run?;
        if self.native_failure.is_some(){return Err(ValueError::invariant("reserved download retirement retained its original failure").into())}
        if !ran{return Ok(false)}
        scope.ok_or_else(||ValueError::invariant("reserved download Source outcome is missing"))?.into_result()?;
        Ok(false)
    }
    fn retire_native_failure(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.native_close.has_no_retained_custody(){return Ok(false)}
        if self.native_failure_retirement.is_none(){
            if self.native_failure.is_none(){return Ok(true)}
            let bytes=std::mem::size_of::<Option<NativeCloseFailure>>()+std::mem::size_of::<Option<ControlledRetirement<NativeCloseFailure>>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(false)}
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
            let original=self.native_failure.take().unwrap();
            self.native_failure_retirement=Some(match ControlledRetirement::new(original){Ok(owner)=>owner,Err((error,original))=>{self.native_failure=Some(original);return Err(error.into())}});return Ok(false)
        }
        let owner=self.native_failure_retirement.as_mut().unwrap();
        if !owner.terminal_is_empty(){let demand=owner.next_demand(cx.retained_grant().maximum_copy_bytes)?;cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(effect.grant().maximum_copy_bytes,effect)))?;return Ok(false)}
        let bytes=std::mem::size_of::<Option<ControlledRetirement<NativeCloseFailure>>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
        if !cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(false)}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;self.native_failure_retirement.take();Ok(true)
    }
}
impl semio_framework_job::OriginalNativeRetirement for OriginalDownloadPhysical {
    fn close_on_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(serial)=self.native_scope else{return Ok(false)};
        if !self.native_binding.is_some_and(|binding|binding.matches(cx))||cx.original_receiving_scope_serial()!=Some(serial){return Err(ValueError::invariant("native download retirement changed its original scope").into())}
        if self.payload_registry.is_some()||self.payload_registry_source.is_some(){return Ok(false)}
        if self.download.is_some()||self.payload.is_some()||self.page.is_some()||self.page_retirement.is_some()||self.page_ack.is_some()||self.last_page_ack.is_some()||!self.native_close.has_no_retained_custody()||self.native_failure.is_some()||self.native_failure_retirement.is_some()||self.native_failed{
            self.close_reserved(cx)?;return Ok(false)
        }
        let bytes=std::mem::size_of::<Option<u64>>()+std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
        if !cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(false)}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
        self.native_scope=None;self.native_binding=None;Ok(true)
    }
    fn terminal_is_empty(&self)->bool{self.terminal_is_empty()}
    fn close_requires_execution(&self)->bool{true}
}
impl OriginalDownloadCustody {
    /// 📥 Admits the actual download and same-Source loan together without taking either on denial.
    pub fn admit(download: &mut Option<ArtifactDownloadOutput>, source: &mut Option<OriginalCallerSourceLoan>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::admit_inner(download, source, output, false, cx)
    }
    /// 🛑 Admits original owners solely for paid rollback, including after cancellation.
    pub fn admit_close(download: &mut Option<ArtifactDownloadOutput>, source: &mut Option<OriginalCallerSourceLoan>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::admit_inner(download, source, output, true, cx)
    }
    fn admit_inner(download: &mut Option<ArtifactDownloadOutput>, source: &mut Option<OriginalCallerSourceLoan>, output: &mut Option<Self>, closing: bool, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(owner) = output.as_ref() {
            let loan = owner.source.as_ref().ok_or_else(|| ValueError::invariant("original download Source is missing"))?;
            if closing { loan.validate_retirement_context(cx)?; } else { loan.validate_context(cx)?; }
            return if download.is_none() && source.is_none() && owner.closing == closing { Ok(true) } else { Err(ValueError::invariant("original download custody receiver is occupied").into()) };
        }
        let loan = source.as_ref().ok_or_else(|| ValueError::invariant("original download Source loan is missing"))?;
        if closing { loan.validate_retirement_context(cx)?; } else { loan.validate_context(cx)?; }
        let original = download.as_ref().ok_or_else(|| ValueError::invariant("original download owner is missing"))?;
        if !original.chunks.is_sealed() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "original download custody requires its sealed original output").into()); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<ArtifactDownloadOutput>>() + std::mem::size_of::<Option<OriginalCallerSourceLoan>>(), depth: 1, ..Default::default() };
        if cx.is_cancelled() && !closing || !cx.retained_work_can_enter(demand) { return Ok(false); }
        if closing {
            if !cx.charge_retirement_retained_item(demand.copy_bytes, 0, 0)? { return Ok(false); }
        } else {
            if !cx.charge_work_unit() { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        }
        let original = download.take().unwrap();
        let owner = match ControlledRetirement::new(original) { Ok(owner) => owner, Err((error, original)) => { *download = Some(original); return Err(error.into()); } };
        *output = Some(Self { binding: semio_framework_job::OriginalSourceBinding::borrow(cx), source: source.take(), physical: OriginalDownloadPhysical { download: Some(owner), page: None, page_retirement: None, page_offset: 0, page_index: 0, page_ack: None, last_page_ack: None, page_eof: false, payload: None, payload_cursor: 0, payload_registry: None, payload_registry_source: None, native_close: Default::default(), native_failure: None, native_failure_retirement: None, native_failed: false, native_scope: None, native_binding: None }, claim: None, claim_release: 0, scope_claim_returned: false, scope_claim_serial: None, native_physical: None, native_identity: None, closing });
        Ok(true)
    }
    /// 📦 Moves the same download and Source loan together into an empty paid recipient.
    pub fn transfer(source: &mut Option<Self>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("download custody recipient is occupied").into()); }
        let owner = source.as_ref().ok_or_else(|| ValueError::invariant("download custody source is missing"))?;
        if !owner.binding.matches(cx) { return Err(ValueError::invariant("download custody transfer requires its original source").into()); }
        let loan = owner.source.as_ref().ok_or_else(|| ValueError::invariant("download custody Source loan is missing"))?;
        if owner.closing { loan.validate_retirement_context(cx)?; } else { loan.validate_context(cx)?; }
        if cx.is_cancelled() && !owner.closing { return Ok(false); }
        if !owner.closing {
            if let Some(claim) = owner.claim.as_ref() {
                let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| {
                    let budget = cx.original_return_budget().ok_or_else(|| ValueError::invariant("download claim requires its original budget"))?;
                    claim.qualifies_release(budget.get(), effect, owner.claim_release)
                })? else { return Ok(false); };
                cx.consume_work(work); if !result? { return Ok(false); }
            }
        }
        let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        if owner.closing {
            if !cx.charge_retirement_retained_item(demand.copy_bytes, 0, 0)? { return Ok(false); }
        } else {
            if !cx.charge_work_unit() { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        }
        *output = source.take();
        Ok(true)
    }
    /// 🪙️ Moves a loaded same-Source stock slot beside the exact download on a paid turn.
    pub fn attach_claim(&mut self, input: &mut Option<semio_framework_job::original_return_source::OriginalSourceStockSlot>, minimum_release: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("download claim requires its original Source").into()); }
        if self.scope_claim_returned { return Err(ValueError::invariant("download claim already returned to its Source").into()); }
        let source = self.source.as_ref().ok_or_else(|| ValueError::invariant("download Source is missing"))?;
        if self.closing { source.validate_retirement_context(cx)?; } else { source.validate_context(cx)?; }
        if cx.is_cancelled() && !self.closing { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| {
            let budget = cx.original_return_budget().ok_or_else(|| ValueError::invariant("download claim requires its original budget"))?;
            let claim = input.as_ref().ok_or_else(|| ValueError::invariant("download claim is missing"))?;
            if !claim.qualifies_release(budget.get(), effect, minimum_release)? { return Ok(None); }
            semio_framework_job::original_return_source::OriginalSourceStockSlot::transfer_owner(input, &mut self.claim, budget.get(), effect)
        })? else { return Ok(false); };
        cx.consume_work(work); let Some(progress) = result? else { return Ok(false); }; self.claim_release = minimum_release; cx.consume_retained(progress)?; Ok(true)
    }
    /// 📤️ Returns the same loaded stock slot for settlement before final download retirement.
    pub fn detach_claim(&mut self, output: &mut Option<semio_framework_job::original_return_source::OriginalSourceStockSlot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("download claim requires its original Source").into()); }
        let source = self.source.as_ref().ok_or_else(|| ValueError::invariant("download Source is missing"))?;
        source.validate_retirement_context(cx)?;
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| {
            let budget = cx.original_return_budget().ok_or_else(|| ValueError::invariant("download claim requires its original budget"))?;
            semio_framework_job::original_return_source::OriginalSourceStockSlot::transfer_owner(&mut self.claim, output, budget.get(), effect)
        })? else { return Ok(false); };
        cx.consume_work(work); let Some(progress) = result? else { return Ok(false); }; self.claim_release = 0; cx.consume_retained(progress)?; Ok(true)
    }
    /// 📏️ Quotes the next claim reentry, slot close or reserved physical retirement turn.
    pub fn claim_return_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
        let Some(slot)=self.claim.as_ref() else{return if self.scope_claim_returned { self.reserved_download_demand(body) } else { Ok(RetirementDemand::default()) }};
        Ok(if slot.has_resident_claim(){slot.return_scope_demand()}else if !slot.terminal_is_empty(){slot.close_demand()}else{RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_framework_job::original_return_source::OriginalSourceStockSlot>>(),depth:1,..Default::default()}})
    }
    /// 🏠️ Returns the held claim to the original decoder scope and retires its now-empty slot.
    pub fn return_claim_to_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate_source(cx)?;
        if !self.closing { return Err(ValueError::invariant("download claim reentry requires rollback custody").into()); }
        if self.claim.is_none(){return Ok(self.scope_claim_returned)}
        let Some(pending)=self.with_physical(cx,|physical,_|Ok(physical.payload_registry.is_some()))? else{return Ok(false)};
        if pending{return Ok(false)}
        let Some(slot)=self.claim.as_mut() else { return Ok(self.scope_claim_returned); };
        if slot.has_resident_claim(){
            let result=cx.with_original_retirement(|cx|cx.return_stock_to_original_scope(slot));
            if !slot.has_resident_claim(){self.scope_claim_returned=true;self.scope_claim_serial=cx.original_receiving_scope_serial();}
            result?;return Ok(false)
        }
        if !slot.terminal_is_empty(){
            let demand=slot.close_demand();
            if !cx.retained_work_can_enter(demand){return Ok(false)}
            let Some((result,work))=cx.with_original_retirement(|cx|Ok(cx.with_original_source_effect(cx.retained_grant(),|_,effect|slot.close(effect))?))? else{return Ok(false)};
            cx.consume_work(work);cx.consume_retained(result?.progress())?;return Ok(false)
        }
        let bytes=std::mem::size_of::<Option<semio_framework_job::original_return_source::OriginalSourceStockSlot>>();
        let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
        if !cx.retained_work_can_enter(demand)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}
        self.claim.take();self.claim_release=0;Ok(true)
    }
    /// 📏️ Quotes one original download retirement effect under the restored Source scope.
    pub fn reserved_download_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if self.native_physical.is_some()||self.native_identity.is_some(){return Ok(self.native_physical_retirement_demand(body)?.unwrap_or(RetirementDemand{depth:1,..Default::default()}))}
        self.physical.reserved_demand(body)
    }
    /// 📏️ Projects the exact original lease, inbox, physical recipient or root cleanup phase.
    pub fn native_physical_retirement_demand(&self,body:usize)->Result<Option<RetirementDemand>,ValueError>{
        if let Some(lease)=self.native_physical.as_ref(){
            return lease.inspect_native(|physical|if physical.native_scope.is_none(){RetirementDemand{copy_bytes:std::mem::size_of::<Option<u64>>(),depth:1,..Default::default()}}else{RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_framework_job::OriginalNativeLease<OriginalDownloadPhysical>>>(),depth:1,..Default::default()}});
        }
        let Some(identity)=self.native_identity else{return Ok(None)};
        let source=self.source.as_ref().ok_or_else(||ValueError::invariant("native close quote lost its original Source"))?;
        let Some((mut demand,closed))=source.native_recipient_retirement_demand::<OriginalDownloadPhysical>(identity,|physical|physical.reserved_demand(body))? else{return Ok(None)};
        if closed{demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<semio_framework_job::OriginalNativeRecipientIdentity>>()).ok_or_else(||ValueError::invariant("native closure quote overflow"))?;}
        Ok(Some(demand))
    }
    /// ♻️ Runs one measured original download retirement effect against the restored Source scope.
    pub fn retire_reserved_download(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate_source(cx)?;
        if !self.closing||!self.scope_claim_returned||self.claim.is_some(){return Err(ValueError::invariant("reserved download retirement requires its returned original claim").into())}
        let serial=self.scope_claim_serial.ok_or_else(||ValueError::invariant("reserved download claim serial is missing"))?;
        if let Some(lease)=self.native_physical.as_mut(){
            let binding=self.binding;let mut armed=false;let mut newly_armed=false;
            let entered=lease.with_native(cx,|physical,cx|{
                if !physical.native_binding.is_some_and(|original|original.matches(cx))||!binding.matches(cx){return Err(ValueError::invariant("native download Source changed").into())}
                if let Some(current)=physical.native_scope{if current!=serial{return Err(ValueError::invariant("native download claim serial changed").into())}armed=true;return Ok(())}
                let bytes=std::mem::size_of::<Option<u64>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
                if !cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(())}
                cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
                physical.native_scope=Some(serial);armed=true;newly_armed=true;Ok(())
            })?;
            if !entered||!armed||newly_armed{return Ok(false)}
            semio_framework_job::OriginalNativeLease::return_slot_step(&mut self.native_physical,cx)?;return Ok(false)
        }
        if let Some(identity)=self.native_identity{
            cx.close_original_native_recipient_step(identity)?;
            let Some(closed)=cx.original_native_recipient_closed(identity)? else{return Ok(false)};
            if !closed.proves(identity,cx){return Err(ValueError::invariant("native download closure witness changed").into())}
            let bytes=std::mem::size_of::<Option<semio_framework_job::OriginalNativeRecipientIdentity>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(false)}
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
            self.native_identity=None;return Ok(false)
        }
        if !self.physical.close_reserved(cx)?{return Ok(false)}
        let demand=semio_framework_job::original_return_source::original_scope_return_finish_demand();let grant=cx.retained_grant();
        if grant.maximum_items==0||grant.maximum_depth<demand.depth||grant.maximum_copy_bytes<demand.copy_bytes{return Ok(false)}
        if cx.with_original_retirement(|cx|cx.refund_original_receiving_scope(serial))?{self.scope_claim_returned=false;self.scope_claim_serial=None;return Ok(true)}
        Ok(false)
    }
    /// 🧹️ Retires the exact retained native receiving failure under its original Source.
    pub fn retire_native_failure(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate_source(cx)?;
        self.physical.retire_native_failure(cx)
    }
    /// 🪙️ Reports whether a live claim must be settled before final retirement.
    pub fn has_claim(&self) -> bool { self.claim.is_some() || self.scope_claim_returned }
    /// 🏠️ Reports whether the original claim has returned and its slot has retired.
    pub fn claim_returned_to_scope(&self) -> bool { self.scope_claim_returned && self.claim.is_none() }
    /// 🧭️ Qualifies this custody against its original Source, including during close.
    pub fn validate_source(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if self.binding.matches(cx){Ok(())}else{Err(ValueError::invariant("download custody requires its original Source"))}}
    /// 🪪️ Returns the identity of the still-owned original Source.
    pub fn source_identity(&self) -> Result<usize, ValueError> { self.source.as_ref().ok_or_else(|| ValueError::invariant("download Source is missing"))?.source_identity() }
    /// 🏷️ Borrows the retained original filename, including during close.
    pub fn original_filename(&self) -> Option<&str> { Some(&self.physical.download.as_ref()?.original()?.filename) }
    /// 🏷️ Borrows the exact original filename while its inline or native owner is held.
    pub fn with_original_filename<R>(&mut self,cx:&mut StepContext<'_>,read:impl FnOnce(&str)->R)->Result<Option<R>,OriginalTurnFailure>{
        self.validate_source(cx)?;
        self.source.as_ref().ok_or_else(||ValueError::invariant("download filename lost its original Source"))?.validate_retirement_context(cx)?;
        Ok(self.with_physical(cx,|physical,_|Ok(physical.download.as_ref().and_then(ControlledRetirement::original).map(|download|read(&download.filename))))?.flatten())
    }
    /// 🏷️ Borrows the claimed source metadata and exact admitted queue bound.
    pub fn with_claimed_metadata<R>(&mut self,cx:&mut StepContext<'_>,read:impl FnOnce(&str,&str,usize)->R)->Result<Option<R>,OriginalTurnFailure>{
        if self.closing||self.claim.is_none(){return Err(ValueError::invariant("claimed metadata requires live original custody").into())}
        self.validate_source(cx)?;self.source.as_ref().ok_or_else(||ValueError::invariant("claimed metadata Source is missing"))?.validate_context(cx)?;
        Ok(self.with_physical(cx,|physical,_|Ok(physical.download.as_ref().and_then(ControlledRetirement::original).map(|download|read(&download.filename,&download.mime_type,download.chunks.maximum()))))?.flatten())
    }
    /// 🏷️ Runs a paid metadata consumer while borrowing the sealed original download.
    pub fn with_claimed_metadata_context<R>(&mut self,cx:&mut StepContext<'_>,read:impl FnOnce(&str,&str,Option<&str>,usize,&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<Option<R>,OriginalTurnFailure>{
        if self.closing||self.claim.is_none(){return Err(ValueError::invariant("claimed metadata requires live original custody").into())}
        self.validate_source(cx)?;self.source.as_ref().ok_or_else(||ValueError::invariant("claimed metadata Source is missing"))?.validate_context(cx)?;
        Ok(self.with_physical(cx,|physical,cx|{let download=physical.download.as_ref().and_then(ControlledRetirement::original).ok_or_else(||ValueError::invariant("claimed metadata lost download"))?;if !download.chunks.is_sealed(){return Err(ValueError::invariant("claimed metadata requires sealed output").into())}read(&download.filename,&download.mime_type,download.encoding.as_deref(),download.chunks.bytes(),cx)})?)
    }
    /// 🛑 Distinguishes rollback custody from a publishable download.
    pub fn is_closing(&self) -> bool { self.closing }
    /// 🏷️ Borrows the filename without exposing the queue owner.
    pub fn filename(&self) -> Option<&str> { if self.closing { None } else { Some(&self.physical.download.as_ref()?.original()?.filename) } }
    /// 📤 Transfers one original page only under the retained Source.
    pub fn take_chunk(&self, output: &mut Option<Vec<u8>>, terminal: &mut bool, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.has_claim() { return Err(ValueError::invariant("claimed download pages require original resident custody").into()); }
        self.source.as_ref().ok_or_else(|| ValueError::invariant("original download Source is missing"))?.validate_context(cx)?;
        let owner = self.physical.download.as_ref().and_then(ControlledRetirement::original).ok_or_else(|| ValueError::invariant("original download owner is missing"))?;
        owner.chunks.take_chunk_original(output, terminal, cx)
    }
    fn with_physical<R>(&mut self,cx:&mut StepContext<'_>,run:impl FnOnce(&mut OriginalDownloadPhysical,&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<Option<R>,OriginalTurnFailure>{
        if let Some(lease)=self.native_physical.as_mut(){
            let mut answer=None;let mut run=Some(run);
            let entered=lease.with_native(cx,|physical,cx|{answer=Some(run.take().unwrap()(physical,cx)?);Ok(())})?;
            return if entered{Ok(answer)}else{Ok(None)}
        }
        if self.native_identity.is_some(){return Err(ValueError::invariant("native download recipient is closing").into())}
        run(&mut self.physical,cx).map(Some)
    }
    /// 🏠️ Admits the actual physical download owner to its live original Source before publication.
    pub fn admit_native_physical(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate_source(cx)?;
        if self.closing||self.claim.is_none(){return Err(ValueError::invariant("native download admission requires live claimed custody").into())}
        self.source.as_ref().ok_or_else(||ValueError::invariant("native download admission lost its original Source"))?.validate_context(cx)?;
        if let Some(lease)=self.native_physical.as_ref(){return if self.native_identity==Some(lease.recipient_identity()){Ok(true)}else{Err(ValueError::invariant("native download recipient identity changed").into())}}
        if self.native_identity.is_some(){return Err(ValueError::invariant("native download lease is missing").into())}
        let bytes=2*std::mem::size_of::<OriginalDownloadPhysical>()+std::mem::size_of::<Option<OriginalDownloadPhysical>>()+std::mem::size_of::<Option<semio_framework_job::OriginalNativeRecipientIdentity>>();
        let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
        if cx.is_cancelled()||!cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(false)}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
        let mut original=std::mem::replace(&mut self.physical,OriginalDownloadPhysical::empty());
        original.native_binding=Some(self.binding);let mut input=Some(original);
        let admitted=cx.admit_original_native(&mut input,&mut self.native_physical);
        if let Some(lease)=self.native_physical.as_ref(){self.native_identity=Some(lease.recipient_identity());}
        else if let Some(mut original)=input.take(){original.native_binding=None;self.physical=original;}
        else{return Err(ValueError::invariant("native download admission lost its original owner").into())}
        admitted
    }
    /// 📥️ Moves one claimed page into this original resident custody, without giving it away.
    pub fn prepare_claimed_page(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.closing||!self.has_claim(){return Err(ValueError::invariant("claimed page requires live claimed custody").into())}
        self.validate_source(cx)?;self.source.as_ref().ok_or_else(||ValueError::invariant("claimed page Source is missing"))?.validate_context(cx)?;
        if let Some(lease)=self.native_physical.as_mut(){
            let mut answer=None;
            let entered=lease.with_native(cx,|physical,cx|{
                if physical.page_ack.is_some(){answer=Some(false);return Ok(())}
                if physical.page.is_some()||physical.page_eof{answer=Some(true);return Ok(())}
                if physical.page_retirement.is_some(){return Err(ValueError::invariant("claimed page retirement is still resident").into())}
                let owner=physical.download.as_ref().and_then(ControlledRetirement::original).ok_or_else(||ValueError::invariant("claimed page download is missing"))?;
                answer=Some(owner.chunks.take_chunk_original(&mut physical.page,&mut physical.page_eof,cx)?);Ok(())
            })?;
            return Ok(entered&&answer.unwrap_or(false))
        }
        if self.physical.page_ack.is_some(){return Ok(false)}
        if self.physical.page.is_some()||self.physical.page_eof{return Ok(true)}
        if self.physical.page_retirement.is_some(){return Err(ValueError::invariant("claimed page retirement is still resident").into())}
        let owner=self.physical.download.as_ref().and_then(ControlledRetirement::original).ok_or_else(||ValueError::invariant("claimed page download is missing"))?;
        owner.chunks.take_chunk_original(&mut self.physical.page,&mut self.physical.page_eof,cx)
    }
    /// 📖️ Borrows the resident page under its original Source without transferring its allocation.
    pub fn with_claimed_page<R>(&mut self,cx:&mut StepContext<'_>,read:impl FnOnce(&[u8])->R)->Result<Option<R>,OriginalTurnFailure>{
        self.validate_source(cx)?;if self.closing{return Err(ValueError::invariant("claimed page custody is closing").into())}self.source.as_ref().ok_or_else(||ValueError::invariant("claimed page Source is missing"))?.validate_context(cx)?;
        Ok(self.with_physical(cx,|physical,_|Ok(physical.page.as_deref().map(read)))?.flatten())
    }
    /// 🏁️ Reports that the original queue has reached its terminal page.
    pub fn claimed_page_eof(&mut self,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{
        self.validate_source(cx)?;self.source.as_ref().ok_or_else(||ValueError::invariant("claimed page Source is missing"))?.validate_context(cx)?;
        self.with_physical(cx,|physical,_|{let download=physical.download.as_ref().and_then(ControlledRetirement::original).ok_or_else(||ValueError::invariant("claimed page download is missing"))?;Ok(physical.page_ack.is_none()&&physical.page_index==download.chunks.chunks_remaining()&&physical.page_offset==u64::try_from(download.chunks.bytes()).map_err(|_|ValueError::invariant("claimed download extent exceeds u64"))?)})
    }
    /// 🛌️ Advances only the exact offered page while keeping its original allocation and claim held.
    pub fn acknowledge_claimed_page(&mut self,offset:u64,length:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.closing||self.claim.is_none(){return Err(ValueError::invariant("claimed page acknowledgement requires live original custody").into())}
        self.validate_source(cx)?;self.source.as_ref().ok_or_else(||ValueError::invariant("claimed page Source is missing"))?.validate_context(cx)?;
        Ok(self.with_physical(cx,|physical,cx|physical.acknowledge_page_step(offset,length,cx))?.unwrap_or(false))
    }
    /// 🧭️ Checks the exact next page offset before advancing its original queue.
    pub fn claimed_page_position(&mut self,offset:u64,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.closing||self.claim.is_none(){return Err(ValueError::invariant("claimed page position requires live original custody").into())}
        self.validate_source(cx)?;self.source.as_ref().ok_or_else(||ValueError::invariant("claimed page Source is missing"))?.validate_context(cx)?;
        let position=self.with_physical(cx,|physical,_|Ok(physical.page_offset==offset))?;
        match position{Some(true)=>Ok(true),Some(false)=>Err(ValueError::invariant("claimed page position changed offset").into()),None=>Ok(false)}
    }
    /// 📖️ Copies one resident page under its original Source and paid return grant.
    pub fn read_claimed_page(&mut self,offset:u64,cx:&mut StepContext<'_>)->Result<Option<(u64,Option<Vec<u8>>,bool)>,OriginalTurnFailure>{
        if self.closing||self.claim.is_none(){return Err(ValueError::invariant("claimed page read requires live original custody").into())}
        self.validate_source(cx)?;self.source.as_ref().ok_or_else(||ValueError::invariant("claimed page Source is missing"))?.validate_context(cx)?;
        Ok(self.with_physical(cx,|physical,cx|{
            if physical.page_offset!=offset{return Err(ValueError::invariant("claimed page read changed offset").into())}
            let OriginalDownloadPhysical{download,page_index,page_ack,page:copy,..}=physical;
            if copy.is_some(){return Err(ValueError::invariant("claimed page retains an unsettled return copy").into())}
            let owner=download.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(||ValueError::invariant("claimed page download is missing"))?;
            Ok(owner.chunks.with_original_page_at(*page_index,cx,|page,total,cx|{
                let Some(page)=page else{if page_ack.is_some()||offset!=u64::try_from(total).map_err(|_|ValueError::invariant("claimed download extent exceeds u64"))?{return Err(ValueError::invariant("claimed download EOF changed extent").into())}return Ok(Some((offset,None,true)))};
                let len=page.len();if len==0||len>4096||page_ack.is_some_and(|offered|offered!=(offset,len)){return Err(ValueError::invariant("claimed page differs from its outstanding offer").into())}
                let header=if page_ack.is_none(){std::mem::size_of::<Option<(u64,usize)>>() }else{0};let metadata=2*std::mem::size_of::<Option<Vec<u8>>>();let items=1+usize::from(header!=0);let grant=cx.retained_grant();
                if cx.is_cancelled()||cx.should_yield()||grant.maximum_items<items||grant.maximum_depth==0||grant.maximum_copy_bytes<len+header+metadata||grant.maximum_capacity_bytes<len||!cx.charge_work_unit(){return Ok(None)}
                let mut output=Vec::new();output.try_reserve_exact(len).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed,"claimed output page allocation refused"))?;let capacity=output.capacity();output.extend_from_slice(page);
                *copy=Some(output);*page_ack=Some((offset,len));
                cx.consume_retained(RetainedCloneProgress{copied_items:items,copied_bytes:len+header+metadata,retained_capacity_bytes:capacity,..Default::default()})?;
                Ok(Some((offset,copy.take(),false)))
            })?.flatten())
        })?.flatten())
    }
    /// 📦️ Copies the resident original page into a same-Source operation-ledger payload under a held release claim.
    pub fn advance_claimed_payload(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        use semio_framework_job_payload::{RetainedPayloadBuilder,JobPayloadStream,JOB_PAYLOAD_PAGE_BYTES};
        if self.closing||self.claim.is_none(){return Err(ValueError::invariant("payload production requires a live original claim").into())}
        self.validate_source(cx)?;
        self.source.as_ref().ok_or_else(||ValueError::invariant("payload production lost its original Source"))?.validate_context(cx)?;
        let Some(length)=self.with_physical(cx,|physical,_|Ok(physical.page.as_ref().ok_or_else(||ValueError::invariant("payload production requires its resident original page"))?.len()))? else{return Ok(false)};
        if length==0||length>JOB_PAYLOAD_PAGE_BYTES{return Err(ValueError::invariant("payload production page exceeds its bounded original extent").into())}
        let release=self.claim_release.checked_add(length).and_then(|n|n.checked_add(JOB_PAYLOAD_PAGE_BYTES)).ok_or_else(||ValueError::invariant("payload release bound overflow"))?;
        let Some((qualified,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|{
            let budget=cx.original_return_budget().ok_or_else(||ValueError::invariant("payload production requires its original budget"))?;
            self.claim.as_ref().unwrap().qualifies_release(budget.get(),effect,release)
        })? else{return Ok(false)};
        cx.consume_work(work);if !qualified?||cx.is_cancelled(){return Ok(false)}
        let answer=self.with_physical(cx,|physical,cx|{
            let page=physical.page.as_ref().ok_or_else(||ValueError::invariant("payload production lost its original page"))?;
            if page.len()!=length{return Err(ValueError::invariant("payload production changed its original page").into())}
            if physical.payload.is_none(){
                let bytes=std::mem::size_of::<Option<RetainedPayloadBuilder>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
                if !cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(false)}
                cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
                physical.payload=Some(RetainedPayloadBuilder::new(JobPayloadStream::CommitOutput));return Ok(false)
            }
            let builder=physical.payload.as_mut().unwrap();
            if builder.published().is_some(){return Ok(true)}
            let turn=if !builder.is_initialized(){builder.advance_initialization(cx)}else if physical.payload_cursor<page.len(){builder.append_original(cx,page,&mut physical.payload_cursor)}else{builder.seal(cx)};
            semio_framework_job::receive_original_retained_work(cx,turn)?;
            Ok(builder.published().is_some())
        })?;
        Ok(answer.unwrap_or(false))
    }
    /// 📮️ Supplies one sealed original payload page into a pre-reserved same-Source return carrier.
    pub fn supply_claimed_payload<const N:usize>(&mut self,registry:&'static semio_framework_job::OriginalJobPageReturnRegistry<N>,reservation:&mut semio_framework_job::OriginalJobPageReservation<N>,output:&mut Option<semio_framework_job::OriginalSuppliedJobPage>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.closing||self.claim.is_none(){return Err(ValueError::invariant("payload supply requires a live original claim").into())}
        self.validate_source(cx)?;
        self.source.as_ref().ok_or_else(||ValueError::invariant("payload supply lost its original Source"))?.validate_context(cx)?;
        if !reservation.belongs_to(registry){return Err(ValueError::invariant("payload reservation changed its return registry").into())}
        let source=cx.original_source_parent()?.source_identity()?;let identity=registry as *const _ as usize;
        let answer=self.with_physical(cx,|physical,cx|{
            if physical.payload_registry.is_none(){
                if physical.payload_registry_source.is_some(){return Err(ValueError::invariant("payload registry lost its identity").into())}
                let bytes=2*std::mem::size_of::<Option<usize>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
                if cx.is_cancelled()||!cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(false)}
                cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
                physical.payload_registry=Some(identity);physical.payload_registry_source=Some(source);return Ok(false)
            }
            if physical.payload_registry!=Some(identity)||physical.payload_registry_source!=Some(source){return Err(ValueError::invariant("payload return registry or original Source changed").into())}
            let builder=physical.payload.as_mut().ok_or_else(||ValueError::invariant("payload supply requires its original builder"))?;
            let payload=builder.sealed_original_mut().ok_or_else(||ValueError::invariant("payload supply requires its sealed original page"))?;
            if output.is_none()&&payload.page_count()!=1{return Err(ValueError::invariant("payload supply requires exactly one original page").into())}
            reservation.publish_last(payload,output,cx)
        })?;
        Ok(answer.unwrap_or(false))
    }
    /// ♻️ Waits for the issued carrier and physically retires its exact original registry return.
    pub fn settle_claimed_payload_return<const N:usize>(&mut self,registry:&'static semio_framework_job::OriginalJobPageReturnRegistry<N>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate_source(cx)?;
        self.source.as_ref().ok_or_else(||ValueError::invariant("payload return lost its original Source"))?.validate_retirement_context(cx)?;
        let source=cx.original_source_parent()?.source_identity()?;
        let Some(matches)=self.with_physical(cx,|physical,_|Ok(physical.payload_registry==Some(registry as *const _ as usize)&&physical.payload_registry_source==Some(source)))? else{return Ok(false)};
        if !matches{return Err(ValueError::invariant("payload return registry or original Source changed").into())}
        if registry.retains_source(source){registry.close_returned_step(cx)?;return Ok(false)}
        let answer=self.with_physical(cx,|physical,cx|{
            let bytes=2*std::mem::size_of::<Option<usize>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
            if !cx.retained_work_can_enter(d)||!cx.charge_work_unit(){return Ok(false)}
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
            physical.payload_registry=None;physical.payload_registry_source=None;Ok(true)
        })?;
        Ok(answer.unwrap_or(false))
    }
    /// 🛑 Begins original download retirement before the Source loan is returned.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 📏 Quotes the next download or Source-loan retirement unit.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = self.physical.download.as_ref() {
            if !owner.terminal_is_empty() { return owner.next_demand(body); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<ControlledRetirement<ArtifactDownloadOutput>>>(), depth: 1, ..Default::default() });
        }
        if let Some(source) = self.source.as_ref() {
            if !source.terminal_is_empty() { return Ok(source.retirement_demands()); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<OriginalCallerSourceLoan>>(), depth: 1, ..Default::default() });
        }
        Ok(Default::default())
    }
    /// 🧹 Advances one same-Source close unit, retaining every owner on refusal.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(true); }
        if !self.binding.matches(cx) { return Err(ValueError::invariant("original download custody requires its original source").into()); }
        let source = self.source.as_ref().ok_or_else(|| ValueError::invariant("original download Source loan disappeared"))?;
        if !source.terminal_is_empty() { source.validate_retirement_context(cx)?; }
        if !self.closing { return Ok(false); }
        if self.claim.is_some() || self.scope_claim_returned { return Err(ValueError::invariant("download stock claim requires reserved physical retirement").into()); }
        let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        if self.physical.download.as_ref().is_some_and(|owner| !owner.terminal_is_empty()) {
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.physical.download.as_mut().unwrap().step(effect.grant().maximum_copy_bytes, effect))?;
            return Ok(false);
        }
        if self.physical.download.is_some() {
            if !cx.charge_work_unit() { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.physical.download.take(); return Ok(false);
        }
        if self.source.as_ref().is_some_and(|source| !source.terminal_is_empty()) {
            self.source.as_mut().unwrap().close_step(cx.original_source_parent()?, cx)?; return Ok(false);
        }
        if !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.source.take(); Ok(true)
    }
    /// ✅ Reports when the download and its Source loan are both terminal.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.physical.download.is_none() && self.physical.page.is_none() && self.physical.page_retirement.is_none() && self.physical.page_ack.is_none() && self.physical.last_page_ack.is_none() && self.physical.payload.is_none() && self.physical.payload_registry.is_none() && self.physical.payload_registry_source.is_none() && self.native_physical.is_none() && self.native_identity.is_none() && self.source.is_none() && self.claim.is_none() && !self.scope_claim_returned && self.scope_claim_serial.is_none() && self.physical.native_close.has_no_retained_custody() && self.physical.native_failure.is_none() && self.physical.native_failure_retirement.is_none() && !self.physical.native_failed }
}
impl Drop for OriginalDownloadCustody { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "original download custody requires original retirement"); } }


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
