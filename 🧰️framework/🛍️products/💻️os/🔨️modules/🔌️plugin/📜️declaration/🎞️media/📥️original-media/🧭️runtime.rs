//! 🗂️ Raw picker command child held by one authenticated native app lifetime.

use semio_framework::kernel::{
    CommandPageCursor, FixedCommandPage, OriginalMediaControlEvent, OriginalMediaWireAck,
    OriginalMediaWireControl, OriginalMediaWireLoan, OriginalMediaWirePhase, OriginalMediaWireResult,
    ORIGINAL_MEDIA_COMMAND_KIND,
};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use crate::original_media::{
    Ack, Control, DecodedLoan, OriginalMediaLoan, Phase, ResultCode, Transport,
};

pub use crate::original_media::{RawMediaIntent, RawMediaPicker, RawMediaTarget, RAW_MEDIA_BYTES};

fn picker_receipt_matches(origin: semio_framework::kernel::MountedUiActionOrigin, receipt: &semio_framework::kernel::PickerCustodyIdentity) -> bool {
    receipt.activation_generation == origin.activation_generation && receipt.action_sequence == origin.action_sequence
}

pub type RawLiveDocument<'a> = (&'a str, [u8; 32]);

pub struct OriginalMediaAdmission {
    pub picker: RawMediaPicker,
    pending_receipt: Option<OriginalMediaWireLoan>,
    mounted_origin: Option<semio_framework::kernel::MountedUiActionOrigin>,
    mounted_page_acknowledged: bool,
}

impl OriginalMediaAdmission {
    pub fn empty() -> Self { Self { picker: RawMediaPicker::empty(), pending_receipt: None, mounted_origin:None, mounted_page_acknowledged:false } }

    /// 📮️ Admits the exact retained result produced by the mounted application.
    pub fn admit_issued(
        &mut self, offered: &mut Option<RawMediaIntent>, current: OriginalMediaLoan<'_>, origin:Option<semio_framework::kernel::MountedUiActionOrigin>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if offered.as_ref().is_some_and(|intent| intent.kind() != ORIGINAL_MEDIA_COMMAND_KIND) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Original media used an unregistered fixed-page kind").into());
        }
        let Some(origin)=origin else{return self.picker.admit_issued(offered,current,cx)};
        if self.mounted_origin.is_some(){return Err(ValueError::invariant("mounted picker origin already retained").into())}
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<semio_framework::kernel::MountedUiActionOrigin>>()+size_of::<bool>(),..Default::default()};
        let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||grant.maximum_depth==0||!progress.fits(grant){return Ok(false)}
        cx.retained_progress().checked_add(progress)?;
        let admitted=cx.with_retained_loan(semio_framework_value::RetainedCloneGrant{maximum_items:grant.maximum_items-progress.copied_items,maximum_copy_bytes:grant.maximum_copy_bytes-progress.copied_bytes,..grant},|cx|cx.with_original_work_loan(cx.fuel_remaining()-1,u64::MAX,|cx|self.picker.admit_issued(offered,current,cx)))?;
        if admitted{self.mounted_origin=Some(origin);self.mounted_page_acknowledged=false;cx.consume_retained(progress)?;cx.consume_fuel(1)}
        Ok(admitted)
    }

    fn mounted_picker_identity(&self)->Option<(semio_framework::kernel::MountedUiActionOrigin,OriginalMediaLoan<'_>)>{Some((self.mounted_origin?,self.picker.issued_loan()?))}

    /// 📄️ Borrows the exact issued picker and its mounted action until acknowledged.
    pub fn mounted_picker_page(&self)->Option<(semio_framework::kernel::MountedUiActionOrigin,OriginalMediaLoan<'_>)>{
        if self.mounted_page_acknowledged{return None}self.mounted_picker_identity()
    }

    /// ✅️ Acknowledges only the page currently owned by this issued picker.
    pub fn acknowledge_mounted_picker_page(&mut self,origin:semio_framework::kernel::MountedUiActionOrigin,loan:OriginalMediaLoan<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.mounted_picker_identity()!=Some((origin,loan)){return Err(ValueError::invariant("mounted picker page acknowledgement changed its owner").into())}
        if self.mounted_page_acknowledged{return Ok(true)}
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()};let grant=cx.retained_grant();
        if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||grant.maximum_depth==0||!progress.fits(grant){return Ok(false)}
        cx.retained_progress().checked_add(progress)?;self.mounted_page_acknowledged=true;cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(true)
    }

    pub fn terminal_is_empty(&self) -> bool { self.picker.terminal_is_empty() && self.pending_receipt.is_none() && self.mounted_origin.is_none() }

    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(loan) = self.pending_receipt.as_ref() {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<OriginalMediaWireLoan>>(),
                released_bytes: receipt_capacity(loan), ..Default::default() };
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || grant.maximum_depth == 0 || cx.fuel_remaining() == 0 || !progress.fits(grant) {
                return Ok(false);
            }
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            self.pending_receipt.take();
        }
        if !self.picker.close(cx)?{return Ok(false)}
        if self.mounted_origin.is_some(){
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<semio_framework::kernel::MountedUiActionOrigin>>()+size_of::<bool>(),..Default::default()};let grant=cx.retained_grant();
            if cx.retirement_should_yield()||cx.fuel_remaining()==0||grant.maximum_depth==0||!progress.fits(grant){return Ok(false)}
            cx.retained_progress().checked_add(progress)?;self.mounted_origin=None;self.mounted_page_acknowledged=false;cx.consume_retained(progress)?;cx.consume_fuel(1);
        }
        Ok(true)
    }

    pub fn control(
        &mut self, event: &OriginalMediaControlEvent, live: Option<&RawLiveDocument<'_>>, cx: &mut StepContext<'_>,
    ) -> Result<Option<OriginalMediaWireAck>, OriginalTurnFailure> {
        if matches!(&event.control,OriginalMediaWireControl::CustodyPage|OriginalMediaWireControl::CustodyAck(_)){return self.custody_control(event,live,cx)}
        let transport = Transport { owner: event.owner, seq: event.seq, kind: event.kind, extent: event.extent };
        let (command, phase) = match &event.control {
            OriginalMediaWireControl::Begin { name, media_type } => (Control::Begin { name, media_type }, Phase::Begin),
            OriginalMediaWireControl::Complete { preview } => (Control::Complete { preview: *preview }, Phase::Complete),
            OriginalMediaWireControl::Cancel => (Control::Cancel, Phase::Cancel),
            OriginalMediaWireControl::CustodyPage|OriginalMediaWireControl::CustodyAck(_)=>unreachable!("custody controls use their exact native owner"),
        };
        let decoded = decode_loan(&event.loan)?;
        let offered = decoded.as_loan();
        let Some(home) = receipt_home(offered, cx)? else { return Ok(None); };
        let ack = if event.kind != ORIGINAL_MEDIA_COMMAND_KIND || self.terminal_is_empty() {
            Ack { loan: offered, transport, phase, result: ResultCode::Stale, commit: None }
        } else {
            self.picker.control(offered, observe(offered, live), transport, command, cx)?
        };
        Ok(Some(receipt(home, ack)))
    }

    fn custody_control(&mut self,event:&OriginalMediaControlEvent,live:Option<&RawLiveDocument<'_>>,cx:&mut StepContext<'_>)->Result<Option<OriginalMediaWireAck>,OriginalTurnFailure>{
        let decoded=decode_loan(&event.loan)?;let offered=decoded.as_loan();
        let Some(home)=receipt_home(offered,cx)? else{return Ok(None)};
        let owner=if matches!(&event.control,OriginalMediaWireControl::CustodyPage){self.mounted_picker_page()}else{self.mounted_picker_identity()};
        let page=owner.and_then(|(origin,loan)|(loan==offered&&observe(offered,live)==offered&&event.kind==ORIGINAL_MEDIA_COMMAND_KIND).then_some(origin));
        let (phase,result,custody)=match (&event.control,page){
            (OriginalMediaWireControl::CustodyPage,Some(origin))=>(OriginalMediaWirePhase::CustodyPage,OriginalMediaWireResult::Accepted,Some(semio_framework::kernel::PickerCustodyIdentity{activation_generation:origin.activation_generation,action_sequence:origin.action_sequence})),
            (OriginalMediaWireControl::CustodyAck(request),Some(origin)) if picker_receipt_matches(origin, request)=>{let accepted=self.acknowledge_mounted_picker_page(origin,offered,cx)?;(OriginalMediaWirePhase::CustodyAck,if accepted{OriginalMediaWireResult::Accepted}else{OriginalMediaWireResult::Retry},None)},
            (OriginalMediaWireControl::CustodyPage,_)=>(OriginalMediaWirePhase::CustodyPage,OriginalMediaWireResult::Stale,None),
            (OriginalMediaWireControl::CustodyAck(_),_)=>(OriginalMediaWirePhase::CustodyAck,OriginalMediaWireResult::Stale,None),
            _=>unreachable!("custody control only"),
        };
        Ok(Some(OriginalMediaWireAck{loan:home,owner:event.owner,seq:event.seq,kind:event.kind,extent:event.extent,phase,page_index:None,commit:None,custody,preview:None,result}))
    }

    pub fn page(
        &mut self, live: Option<&RawLiveDocument<'_>>, page: &mut Option<(CommandPageCursor, FixedCommandPage)>, cx: &mut StepContext<'_>,
    ) -> Result<Option<OriginalMediaWireAck>, OriginalTurnFailure> {
        let Some(issued) = self.picker.issued_loan() else { return Ok(None); };
        if self.pending_receipt.is_none() { self.pending_receipt = receipt_home(issued, cx)?; }
        if self.pending_receipt.is_none() { return Ok(None); }
        let active = current_root(issued, live);
        let ack = self.picker.page(active.loan(), page, cx)?;
        Ok(ack.map(|ack| receipt(self.pending_receipt.take().expect("funded raw page receipt"), ack)))
    }

    pub fn poll(
        &mut self, live: Option<&RawLiveDocument<'_>>, format_closed: bool, cx: &mut StepContext<'_>,
    ) -> Result<Option<OriginalMediaWireAck>, OriginalTurnFailure> {
        let Some(issued) = self.picker.issued_loan() else { return Ok(None); };
        if !self.picker.receipt_due() { return Ok(None); }
        if self.pending_receipt.is_none() { self.pending_receipt = receipt_home(issued, cx)?; }
        if self.pending_receipt.is_none() { return Ok(None); }
        let active = current_root(issued, live);
        let ack = self.picker.poll(active.loan(), format_closed, cx)?;
        Ok(ack.map(|ack| receipt(self.pending_receipt.take().expect("funded raw continuation receipt"), ack)))
    }

    /// 🖼️ Emits a ready page only for the exact opted-in completion crossing.
    pub fn preview_control(&mut self, event: &OriginalMediaControlEvent, live: Option<&RawLiveDocument<'_>>, cx: &mut StepContext<'_>) -> Result<Option<OriginalMediaWireAck>, OriginalTurnFailure> {
        if !matches!(&event.control, OriginalMediaWireControl::Complete { preview: true }) || event.kind != ORIGINAL_MEDIA_COMMAND_KIND { return Ok(None); }
        let decoded = decode_loan(&event.loan)?;
        let offered = decoded.as_loan();
        let transport = Transport { owner: event.owner, seq: event.seq, kind: event.kind, extent: event.extent };
        if observe(offered, live) != offered || !self.picker.preview_matches(offered, transport) { return Ok(None); }
        if self.pending_receipt.is_none() { self.pending_receipt = receipt_home(offered, cx)?; }
        if self.pending_receipt.is_none() { return Ok(None); }
        if let Some((owner, preview)) = self.picker.take_preview(offered, cx)? {
            return Ok(Some(OriginalMediaWireAck { loan: self.pending_receipt.take().expect("funded raw preview receipt"),
                owner: owner.owner, seq: owner.seq, kind: owner.kind, extent: owner.extent,
                phase: OriginalMediaWirePhase::Complete, page_index: None, commit: None, custody: None,
                preview: Some(preview), result: OriginalMediaWireResult::Pending }));
        }
        Ok(None)
    }

}

fn decode_loan(value: &OriginalMediaWireLoan) -> Result<DecodedLoan<'_>, OriginalTurnFailure> {
    DecodedLoan::read(&value.operation_id, &value.generation, value.instance_id, &value.document_id, &value.base_revision)
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "Original media control loan is outside its wire bounds").into())
}

fn observe<'a>(issued: OriginalMediaLoan<'a>, live: Option<&'a RawLiveDocument<'a>>) -> OriginalMediaLoan<'a> {
    match live {
        Some((document, revision)) => OriginalMediaLoan { document_id: document, base_revision: revision, ..issued },
        None => OriginalMediaLoan { document_id: "", ..issued },
    }
}

struct LiveRoot<'a> {
    operation_id: u64,
    generation: u64,
    instance_id: u32,
    document: Option<&'a RawLiveDocument<'a>>,
}

impl LiveRoot<'_> {
    fn loan(&self) -> OriginalMediaLoan<'_> {
        let (document_id, base_revision) = self.document.map_or(("", &[0; 32]), |(id, revision)| (*id, revision));
        OriginalMediaLoan { operation_id: self.operation_id, generation: self.generation,
            instance_id: self.instance_id, document_id, base_revision }
    }
}

fn current_root<'a>(issued: OriginalMediaLoan<'_>, document: Option<&'a RawLiveDocument<'a>>) -> LiveRoot<'a> {
    LiveRoot { operation_id: issued.operation_id, generation: issued.generation, instance_id: issued.instance_id, document }
}

fn receipt_home(
    value: OriginalMediaLoan<'_>, cx: &mut StepContext<'_>,
) -> Result<Option<OriginalMediaWireLoan>, OriginalTurnFailure> {
    let bytes = 96 + value.document_id.len();
    let place = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes + size_of::<OriginalMediaWireAck>(),
        retained_capacity_bytes: bytes, ..Default::default() };
    let grant = cx.retained_grant();
    if cx.retirement_should_yield() || grant.maximum_depth == 0 || cx.fuel_remaining() == 0 || !place.fits(grant) {
        return Ok(None);
    }
    let revision: [u8; 64] = std::array::from_fn(|index| nibble(value.base_revision[index / 2] >> (4 * (1 - index % 2)) & 15));
    let operation: [u8; 16] = std::array::from_fn(|index| nibble((value.operation_id >> (4 * (15 - index))) as u8 & 15));
    let generation: [u8; 16] = std::array::from_fn(|index| nibble((value.generation >> (4 * (15 - index))) as u8 & 15));
    let loan = OriginalMediaWireLoan {
        operation_id: ascii(&operation)?, generation: ascii(&generation)?, instance_id: value.instance_id,
        document_id: copy_text(value.document_id)?, base_revision: ascii(&revision)?,
    };
    cx.consume_retained(RetainedCloneProgress { retained_capacity_bytes: receipt_capacity(&loan), ..place })?;
    cx.consume_fuel(1);
    Ok(Some(loan))
}

fn receipt_capacity(loan: &OriginalMediaWireLoan) -> usize {
    loan.operation_id.capacity() + loan.generation.capacity() + loan.base_revision.capacity() + loan.document_id.capacity()
}

fn nibble(n: u8) -> u8 { b"0123456789abcdef"[usize::from(n)] }

fn ascii(value: &[u8]) -> Result<String, OriginalTurnFailure> {
    copy_text(std::str::from_utf8(value).expect("hexadecimal receipt text"))
}

fn copy_text(value: &str) -> Result<String, OriginalTurnFailure> {
    let mut output = String::new();
    output.try_reserve_exact(value.len())
        .map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "Original media receipt allocation refused"))?;
    output.push_str(value);
    Ok(output)
}

fn receipt(loan: OriginalMediaWireLoan, ack: Ack<'_>) -> OriginalMediaWireAck {
    let (phase, page_index) = match ack.phase {
        Phase::Begin => (OriginalMediaWirePhase::Begin, None),
        Phase::Page(index) => (OriginalMediaWirePhase::Page, Some(index)),
        Phase::Complete => (OriginalMediaWirePhase::Complete, None),
        Phase::Cancel => (OriginalMediaWirePhase::Cancel, None),
    };
    let result = match ack.result {
        ResultCode::Retry => OriginalMediaWireResult::Retry,
        ResultCode::Pending => OriginalMediaWireResult::Pending,
        ResultCode::Accepted => OriginalMediaWireResult::Accepted,
        ResultCode::Stale => OriginalMediaWireResult::Stale,
        ResultCode::Refused => OriginalMediaWireResult::Refused,
    };
    let Transport { owner, seq, kind, extent } = ack.transport;
    OriginalMediaWireAck { loan, owner, seq, kind, extent, phase, result, page_index, commit: None, custody:None, preview:None }
}

#[cfg(test)]
mod picker_receipt_tests {
    use super::*;
    #[test]
    fn accepts_only_the_exact_retained_page_receipt() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("picker-receipt.json")).unwrap();
        let origin = semio_framework::kernel::MountedUiActionOrigin { activation_generation: fixture["pageGeneration"].as_u64().unwrap(), action_sequence: fixture["sequence"].as_u64().unwrap() };
        for row in fixture["cases"].as_array().unwrap() {
            let receipt = semio_framework::kernel::PickerCustodyIdentity { activation_generation: row["generation"].as_u64().unwrap(), action_sequence: row["sequence"].as_u64().unwrap() };
            assert_eq!(picker_receipt_matches(origin, &receipt), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
}
