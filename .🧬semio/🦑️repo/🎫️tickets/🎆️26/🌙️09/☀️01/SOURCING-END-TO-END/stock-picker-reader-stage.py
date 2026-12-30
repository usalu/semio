from pathlib import Path
import hashlib, sys
root = Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️retained-commands")
picker = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/📖️picker-read.rs")
target = root / "stock-picker-text.rs"
consumer = root / "stock-picker-consumer.rs"
code = r'''
//! 📚️ A paid UTF-8 collector borrowing the live original picker for each bounded turn.
use semio_plugin::original_media::{OriginalMediaLoan, PickerPagedRead, RawMediaInput, with_picker_original_effect};
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::__value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_plugin::__value::retained_clone::{RetainedCloneClose, retained_clone_grant_admits, allocation::backing::allocate_exact_string};
use std::mem::{ManuallyDrop, size_of};

const CHUNK: usize = 4096;
const LIMIT: usize = semio_s_artifact_sourcing_curation_transfer::IMPORT_MAXIMUM_BYTES;

pub(crate) struct StockPickerText {
    reader: Option<PickerPagedRead>,
    text: ManuallyDrop<Option<String>>,
    close: RetainedCloneClose,
    buffer: [u8; CHUNK + 4],
    buffered: usize,
    pending: bool,
    recorded: Option<usize>,
    eof: bool,
    complete: bool,
    closing: bool,
    handed: bool,
    extent: Option<usize>,
}
impl Default for StockPickerText {
    fn default() -> Self { Self { reader: None, text: ManuallyDrop::new(None), close: Default::default(), buffer: [0; CHUNK + 4], buffered: 0, pending: false, recorded: None, eof: false, complete: false, closing: false, handed: false, extent: None } }
}
impl StockPickerText {
    pub(crate) fn advance(&mut self, input: &mut RawMediaInput, loan: OriginalMediaLoan<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.handed { return Err(ValueError::invariant("stock picker text is closing").into()); }
        let Some(source) = input.current_input(loan, cx)? else { return Ok(false) };
        let length = source.bytes.original().ok_or_else(|| ValueError::invariant("stock picker source is closing"))?.len();
        if length == 0 || length > LIMIT || self.extent.is_some_and(|extent| extent != length) { return Err(ValueError::invariant("stock picker text extent is invalid").into()); }
        if self.reader.is_none() {
            if !PickerPagedRead::admit(input, loan, &mut self.reader, cx)? { return Ok(false); }
            self.extent = Some(length); return Ok(false);
        }
        if self.reader.as_ref().expect("admitted reader").demand(input, loan, 0, cx)?.is_none() { return Ok(false); }
        if self.text.is_none() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<String>>(), capacity_bytes: length, depth: 1, ..Default::default() };
            with_picker_original_effect(cx, |effect| {
                if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
                let text = allocate_exact_string(length)?;
                let capacity = text.capacity(); *self.text = Some(text);
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
            })?;
            return Ok(false);
        }
        if self.complete { return Ok(true); }
        if self.pending {
            let demand = RetirementDemand { copy_bytes: self.buffered + size_of::<usize>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() };
            with_picker_original_effect(cx, |effect| {
                if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(self.buffered as u64 + 4)? { return Ok(Default::default()); }
                let valid = match std::str::from_utf8(&self.buffer[..self.buffered]) {
                    Ok(_) => self.buffered,
                    Err(error) if error.error_len().is_none() && !self.eof => error.valid_up_to(),
                    Err(_) => return Err(ValueError::invariant("stock picker text is not UTF-8")),
                };
                let text = self.text.as_mut().ok_or_else(|| ValueError::invariant("stock picker text owner absent"))?;
                text.push_str(std::str::from_utf8(&self.buffer[..valid]).map_err(|_| ValueError::invariant("stock picker text prefix changed"))?);
                self.buffer.copy_within(valid..self.buffered, 0); self.buffered -= valid; self.pending = false;
                if self.eof { self.complete = true; }
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            })?;
            return Ok(self.complete);
        }
        if self.recorded.is_some() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<usize>>() + size_of::<usize>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() };
            with_picker_original_effect(cx, |effect| {
                if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
                let count = self.recorded.take().ok_or_else(|| ValueError::invariant("stock picker receipt absent"))?;
                self.buffered += count; self.eof = count == 0; self.pending = true;
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            })?;
            return Ok(false);
        }
        let reader = self.reader.as_mut().ok_or_else(|| ValueError::invariant("stock picker reader absent"))?;
        reader.advance_recorded(input, loan, &mut self.buffer[self.buffered..], &mut self.recorded, cx)?;
        Ok(false)
    }
    pub(crate) fn take_into(&mut self, input: &mut RawMediaInput, loan: OriginalMediaLoan<'_>, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.complete || self.closing || self.handed || output.is_some() { return Err(ValueError::invariant("stock picker text handoff is unavailable").into()); }
        if input.current_input(loan, cx)?.is_none() { return Ok(false); }
        if self.reader.as_ref().ok_or_else(|| ValueError::invariant("stock picker reader absent"))?.demand(input, loan, 0, cx)?.is_none() { return Ok(false); }
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<String>>(), depth: 1, ..Default::default() };
        with_picker_original_effect(cx, |effect| {
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
            *output = self.text.take(); self.handed = true;
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })?;
        Ok(output.is_some())
    }
    pub(crate) fn begin_close(&mut self) { self.closing = true; }
    pub(crate) fn terminal_is_empty(&self) -> bool { self.reader.is_none() && self.text.is_none() && self.recorded.is_none() && self.close.is_empty() }
    pub(crate) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("stock picker text close was not begun").into()); }
        if self.recorded.is_some() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<usize>>(), depth: 1, ..Default::default() };
            with_picker_original_effect(cx, |effect| {
                if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
                self.recorded.take(); Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            })?;
            return Ok(false);
        }
        if self.reader.is_some() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<PickerPagedRead>>(), depth: 1, ..Default::default() };
            with_picker_original_effect(cx, |effect| {
                if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
                self.reader.take(); Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            })?;
            return Ok(false);
        }
        if self.close.is_empty() && self.text.is_none() { return Ok(true); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = if self.close.is_empty() { self.close.next_owner_demands::<String>(true, &None, body)? } else { self.close.demands(body)? };
        let _ = semio_plugin::__job::close_original_effect_step(cx, demand, |effect| {
            if self.close.is_empty() {
                let turn = self.close.begin_granted(&mut self.text, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into), work: turn.work })
            } else { self.close.step_granted(body, effect) }
        })?;
        Ok(self.terminal_is_empty())
    }
}
'''
picker_port = r'''
    /// 📬️ Records the selected fragment length with the original cursor in the same paid turn.
    pub fn advance_recorded<T,const N:usize>(&mut self,input:&mut OriginalGuestMediaInput<T,N>,current:OriginalMediaLoan<'_>,output:&mut[u8],record:&mut Option<usize>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if record.is_some(){return Err(ValueError::invariant("picker read receipt is occupied").into())}
        let Some((mut demand,work))=self.demand(input,current,output.len(),cx)? else{return Ok(false)};
        if self.offset!=self.extent&&output.is_empty(){return Err(ValueError::invariant("picker read output is empty").into())}
        demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<usize>>()).ok_or_else(||ValueError::invariant("picker receipt demand overflow"))?;
        let work=work.checked_add(1).ok_or_else(||ValueError::invariant("picker receipt work overflow"))?;
        let source=input.input.bytes.original().ok_or_else(||ValueError::invariant("picker original source is closing"))?;
        Ok(run(cx,|effect|{if !paid(effect,demand,work)?{return Ok((false,Default::default()))}if input.cancelled||!input.input.admits_origin(current){self.failed=true;return Err(ValueError::invariant("picker original document revision changed").with_retained_progress(moved(demand)))}let first=source.retained_bytes().contiguous_at(0).map(|part|part.as_ptr() as usize);if first!=self.first{self.failed=true;return Err(ValueError::invariant("picker original backing changed").with_retained_progress(moved(demand)))}let count=if self.offset==self.extent{0}else{let leaf=source.retained_bytes().contiguous_at(self.offset).ok_or_else(||ValueError::invariant("picker original page is absent"))?;let count=leaf.len().min(output.len()).min(NATURAL_READ_CHUNK);if count==0{return Err(ValueError::invariant("picker original page is empty"))}output[..count].copy_from_slice(&leaf[..count]);self.offset+=count;count};*record=Some(count);Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?.unwrap_or(false))
    }
'''
picker_test = r'''
#[test]
fn recorded_picker_fragment_survives_denial_and_retires_original() {
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(804),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
 let revision=[4;32];let loan=OriginalMediaLoan{operation_id:804,generation:1,instance_id:4,document_id:"stock-fragment",base_revision:&revision};
 let bytes=PagedBytes::<8192>::try_from_slice(&[0xe2,0x82,0xac]).unwrap();let owner=ControlledRetirement::new(bytes).unwrap_or_else(|_|panic!("fixture original owner"));
 let binding=caller.turn(grant(),|cx|Ok(OriginalSourceBinding::borrow(cx))).unwrap();let format=OriginalMediaFormatInput::fixture(loan,0u8,owner).unwrap();let mut input=Box::new(OriginalGuestMediaInput{source:binding,input:format,cancelled:false});
 let mut reader=None;assert!(caller.turn(grant(),|cx|PickerPagedRead::admit(&mut input,loan,&mut reader,cx)).unwrap());let mut reader=reader.unwrap();
 let mut output=[0xa5;3];let mut receipt=None;let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};
 assert!(!caller.turn(denied,|cx|reader.advance_recorded(&mut input,loan,&mut output,&mut receipt,cx)).unwrap());assert_eq!(reader.position(),0);assert_eq!(receipt,None);assert_eq!(output,[0xa5;3]);
 assert!(caller.turn(grant(),|cx|reader.advance_recorded(&mut input,loan,&mut output,&mut receipt,cx)).unwrap());assert_eq!(reader.position(),3);assert_eq!(receipt,Some(3));assert_eq!(output,[0xe2,0x82,0xac]);
 assert!(caller.turn(grant(),|cx|reader.advance_recorded(&mut input,loan,&mut output,&mut receipt,cx)).is_err());assert_eq!(reader.position(),3);assert_eq!(receipt,Some(3));
 caller.cancel().cancel_now();for _ in 0..10000{if input.input.bytes.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|input.close(cx))).unwrap();}assert!(input.input.bytes.terminal_is_empty());drop(input);caller.retire(grant());
}
'''
test_source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/picker-read-test.rs")
if not test_source.exists() or hashlib.sha256(test_source.read_bytes()).hexdigest() != "2a341022cee5f675b14435ea881de42880e12f53a169a353f892efacc9846c10": raise SystemExit("picker test source changed; review")
if not picker.exists() or hashlib.sha256(picker.read_bytes()).hexdigest() != "27f546e4693043af318186d9e76241405635bb0c0bbfe195d56b14a83c280ecd": raise SystemExit("picker contract changed; review")
if target.exists(): raise SystemExit("candidate destination exists; review")
if sys.argv[1:] == ["--apply"]:
    if not consumer.exists() or "StockPickerText" not in consumer.read_text(): raise SystemExit("no mounted retained consumer: refusing dormant native insertion")
    raise SystemExit("native insertion needs reviewed consumer and exact close signatures; not enabled")
if sys.argv[1:]: raise SystemExit("unknown argument")
print("dry run: picker contract found, destination unused; no source files written")
