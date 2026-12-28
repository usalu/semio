//! 📦️ A neutral carrier prefix over the retained original Pack pages.

use semio_framework_job::{close_original_source_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{ByteReadSource, RetirementDemand, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_os_kernel::os_store::serialization::OriginalSnapshotPackOutput;
use semio_s_artifact_stdio_semio_brep_schema::carrier::{self, Frame, Refusal, Unit};

/// 🏷️ Builds the carrier claim for the Pack retained by the caller; its allocation and retirement belong to that caller.
pub fn prefix(child_id: &str, pack: &OriginalSnapshotPackOutput) -> Result<Vec<u8>, Refusal> {
    carrier::encode_source_prefix(child_id, Unit::Metre, Frame::ZUp, pack.bytes().len())
}

/// 🪟️ Borrows a validated prefix and the exact paged Pack without assembling a second copy.
pub struct CadBrepCarrierView<'a> {
    prefix: &'a [u8],
    pack: &'a dyn ByteReadSource,
    length: usize,
}

impl<'a> CadBrepCarrierView<'a> {
    /// 🧬️ Verifies the neutral header, claim and exact Pack extent before exposing any bytes.
    pub fn new(prefix: &'a [u8], pack: &'a dyn ByteReadSource) -> Result<Self, Refusal> {
        let length = prefix.len().checked_add(pack.byte_len()).ok_or(Refusal::Encoding)?;
        let header = carrier::parse_source_header(prefix, length)?;
        if header.pack_offset() != prefix.len() { return Err(Refusal::Encoding); }
        header.claim(prefix)?;
        Ok(Self { prefix, pack, length })
    }
}

impl ByteReadSource for CadBrepCarrierView<'_> {
    fn byte_len(&self) -> usize { self.length }
    fn byte_at(&self, index: usize) -> Option<u8> {
        if index < self.prefix.len() { self.prefix.get(index).copied() } else { self.pack.byte_at(index - self.prefix.len()) }
    }
    fn contiguous_fragment(&self, offset: usize) -> Option<&[u8]> {
        if offset < self.prefix.len() { Some(&self.prefix[offset..]) } else { self.pack.contiguous_fragment(offset - self.prefix.len()) }
    }
    fn read_bytes(&self, offset: usize, output: &mut [u8]) -> usize {
        if offset >= self.length || output.is_empty() { return 0; }
        let head = if offset < self.prefix.len() {
            let count = (self.prefix.len() - offset).min(output.len());
            output[..count].copy_from_slice(&self.prefix[offset..offset + count]);
            count
        } else { 0 };
        if head == output.len() { return head; }
        let pack_offset = offset.saturating_sub(self.prefix.len());
        head + self.pack.read_bytes(pack_offset, &mut output[head..])
    }
}

/// ♻️ Keeps the verified prefix and original Pack until both retire under the captured Source.
pub struct CadBrepCarrierRetirement {
    prefix: ControlledRetirement<Vec<u8>>,
    pack: ControlledRetirement<OriginalSnapshotPackOutput>,
    source: OriginalSourceBinding,
    closing: bool,
}

impl CadBrepCarrierRetirement {
    /// 🫴️ Receives the exact transferred Pack and prefix after the caller has paid the structural move.
    pub fn new(child_id: &str, prefix: Vec<u8>, pack: OriginalSnapshotPackOutput, cx: &StepContext<'_>) -> Result<Self, (Refusal, Vec<u8>, OriginalSnapshotPackOutput)> {
        if let Err(error) = CadBrepCarrierView::new(&prefix, pack.bytes()) { return Err((error, prefix, pack)); }
        let header = match carrier::parse_source_header(&prefix, prefix.len() + pack.bytes().len()) {
            Ok(header) => header,
            Err(error) => return Err((error, prefix, pack)),
        };
        if header.unit != Unit::Metre { return Err((Refusal::Unit, prefix, pack)); }
        if header.frame != Frame::ZUp { return Err((Refusal::Frame, prefix, pack)); }
        if header.claim(&prefix) != Ok(child_id) { return Err((Refusal::SourceId, prefix, pack)); }
        Ok(Self { prefix: ControlledRetirement::retain(prefix), pack: ControlledRetirement::retain(pack), source: OriginalSourceBinding::borrow(cx), closing: false })
    }
    /// 👁️ Reborrows the original bytes only before retirement and from the same Source.
    pub fn view(&self, cx: &StepContext<'_>) -> Result<Option<CadBrepCarrierView<'_>>, Refusal> {
        if !self.source.matches(cx) { return Err(Refusal::Encoding); }
        if self.closing { return Ok(None); }
        let prefix = self.prefix.original().ok_or(Refusal::Encoding)?;
        let pack = self.pack.original().ok_or(Refusal::Encoding)?;
        CadBrepCarrierView::new(prefix, pack.bytes()).map(Some)
    }
    /// 📏️ Quotes the next real prefix or Pack page close action.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.prefix.terminal_is_empty() { return self.prefix.next_demand(body); }
        if !self.pack.terminal_is_empty() { return self.pack.next_demand(body); }
        Ok(RetirementDemand::default())
    }
    /// ♻️ Advances one original-Source retirement action without dropping backing early.
    pub fn close(&mut self, body: usize, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(semio_plugin::Fault::from("cad.export.brep-carrier-source-changed").into()); }
        self.closing = true;
        if !self.prefix.terminal_is_empty() {
            let demand = self.prefix.next_demand(body)?;
            return close_original_source_effect_step(cx, demand, |effect| self.prefix.step(body, effect));
        }
        if !self.pack.terminal_is_empty() {
            let demand = self.pack.next_demand(body)?;
            return close_original_source_effect_step(cx, demand, |effect| self.pack.step(body, effect));
        }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }
    /// 📭️ Reports that the prefix and all Pack backing have retired.
    pub fn terminal_is_empty(&self) -> bool { self.prefix.terminal_is_empty() && self.pack.terminal_is_empty() }
}
