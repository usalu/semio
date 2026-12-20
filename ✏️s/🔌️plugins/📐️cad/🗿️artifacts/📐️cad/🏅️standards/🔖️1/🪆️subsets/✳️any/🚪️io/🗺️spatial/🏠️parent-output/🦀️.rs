//! 🏠️ Paid parent Pack and canonical document history for one retained spatial archive.
use super::{document_spr::SpatialDocumentSprPreparation, member_entry::{close_pages, retire}, member_pack::SpatialMemberPackPreparation, pages_copy::SpatialPagedVecPreparation};
use semio_framework_artifact_reference::ArtifactRef;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::NativeAllocationIdentity, retirement::controlled::ControlledRetirement};
use semio_os_kernel::{DocumentGenesisSprSource, OwnerRef, os_spr::DocumentArchivePack, os_store::{owned_schema_decode::OwnedSchemaDecodePages, serialization::OriginalSnapshotPackOutput}};
use semio_s_artifact_cad_cad_model::snapshot::{CadSnapshot, CAD_DOCUMENT_SCHEMA};

static ROOT_SCHEMA: &str = CAD_DOCUMENT_SCHEMA;
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn pay(cx: &mut StepContext<'_>, bytes: usize, closing: bool) -> Result<bool, OriginalTurnFailure> {
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
    if (if closing { cx.retirement_should_yield() } else { cx.should_yield() }) || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
    cx.consume_retained(progress)?; cx.consume_fuel(1); Ok(true)
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Pack, PackCopy, PackAssign, Spr, SprCopy, SprAssign, Cleanup }

/// 🧳️ Holds both exact parent outputs and all partial source-backed owners until paid closure.
pub struct SpatialParentOutputPreparation {
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    snapshot: usize,
    source: [(usize, usize); 13],
    maximum_pack_bytes: usize,
    address: Option<usize>,
    archive: Option<usize>,
    pack_identity: Option<(usize, usize)>,
    spr_identity: Option<(usize, usize)>,
    phase: Phase,
    pack: Option<SpatialMemberPackPreparation>,
    pack_output: Option<OriginalSnapshotPackOutput>,
    spr: Option<SpatialDocumentSprPreparation>,
    spr_pages: Option<OwnedSchemaDecodePages>,
    copy: Option<SpatialPagedVecPreparation>,
    flat: Option<Vec<u8>>,
    retiring_pack: Option<ControlledRetirement<OriginalSnapshotPackOutput>>,
    retiring_flat: Option<ControlledRetirement<Vec<u8>>>,
    closing: bool,
}

impl SpatialParentOutputPreparation {
    /// 🌱️ Binds the exact parent snapshot, document identity and optional live owner.
    pub fn new(snapshot: &CadSnapshot, parent: &ArtifactRef, owner: Option<&OwnerRef>, maximum_pack_bytes: usize, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        let decoder = cx.native_receiving_identity().ok_or_else(|| invalid("spatial parent output requires its original decoder"))?;
        let source = DocumentGenesisSprSource { schema: ROOT_SCHEMA, expected: parent, owner };
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), decoder, snapshot: std::ptr::from_ref(snapshot) as usize, source: source.seal(), maximum_pack_bytes, address: None, archive: None, pack_identity: None, spr_identity: None, phase: Phase::Pack, pack: None, pack_output: None, spr: None, spr_pages: None, copy: None, flat: None, retiring_pack: None, retiring_flat: None, closing: false })
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) || self.address.is_some_and(|address| address != std::ptr::from_ref(self) as usize) { return Err(invalid("spatial parent output changed its original source, decoder or owner address").into()); } Ok(())
    }

    /// ⏯️ Prepares both exact parent fields and closes all intermediate owners before success.
    pub fn advance(&mut self, snapshot: &CadSnapshot, parent: &ArtifactRef, owner: Option<&OwnerRef>, archive: &mut DocumentArchivePack, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        let source = DocumentGenesisSprSource { schema: ROOT_SCHEMA, expected: parent, owner };
        if self.snapshot != std::ptr::from_ref(snapshot) as usize || self.source != source.seal() { return Err(invalid("spatial parent output changed its snapshot or live identity").into()); }
        if self.archive.is_some() && (self.archive != Some(std::ptr::from_ref(&*archive) as usize) || self.pack_identity.is_some_and(|id| id != (archive.parent_pack.as_ptr() as usize, archive.parent_pack.len())) || self.spr_identity.is_some_and(|id| id != (archive.parent_spr.as_ptr() as usize, archive.parent_spr.len()))) { return Err(invalid("spatial parent archive or completed output changed").into()); }
        if self.phase == Phase::Cleanup { return cx.with_original_retirement(|cx| self.close_step(cx)); }
        if self.closing { return Err(invalid("closing spatial parent output cannot resume").into()); }
        if self.address.is_none() {
            if !archive.parent_pack.is_empty() || archive.parent_pack.capacity() != 0 || !archive.parent_spr.is_empty() || archive.parent_spr.capacity() != 0 { return Err(invalid("spatial parent archive fields must be vacant").into()); }
            if !pay(cx, 2 * std::mem::size_of::<Option<usize>>(), false)? { return Ok(false); }
            self.address = Some(std::ptr::from_ref(self) as usize); self.archive = Some(std::ptr::from_ref(&*archive) as usize); return Ok(false);
        }
        match self.phase {
            Phase::Pack => {
                if self.pack.is_none() && self.pack_output.is_none() {
                    if !pay(cx, std::mem::size_of::<Option<SpatialMemberPackPreparation>>(), false)? { return Ok(false); }
                    self.pack = Some(SpatialMemberPackPreparation::new(snapshot, cx.generation().0, self.maximum_pack_bytes)); return Ok(false);
                }
                if self.pack_output.is_none() { self.pack.as_mut().expect("spatial parent Pack admitted").advance(snapshot, &mut self.pack_output, cx)?; return Ok(false); }
                if let Some(stage) = self.pack.as_mut() { if !cx.with_original_retirement(|cx| stage.close_step(cx))? { return Ok(false); } }
                if !pay(cx, std::mem::size_of::<Option<SpatialMemberPackPreparation>>() + std::mem::size_of::<Phase>(), false)? { return Ok(false); }
                self.pack = None; self.phase = Phase::PackCopy; Ok(false)
            }
            Phase::PackCopy => {
                let bytes = self.pack_output.as_ref().expect("spatial parent Pack retained").bytes();
                if self.copy.is_none() {
                    if !pay(cx, std::mem::size_of::<Option<SpatialPagedVecPreparation>>(), false)? { return Ok(false); }
                    self.copy = Some(SpatialPagedVecPreparation::new(bytes, cx)?); return Ok(false);
                }
                let stage = self.copy.as_mut().expect("spatial parent Pack copy admitted");
                if !stage.advance(bytes, &mut self.flat, cx)? { return Ok(false); }
                if !cx.with_original_retirement(|cx| stage.close_step(cx))? { return Ok(false); }
                if !pay(cx, std::mem::size_of::<Option<SpatialPagedVecPreparation>>() + std::mem::size_of::<Phase>(), false)? { return Ok(false); }
                self.copy = None; self.phase = Phase::PackAssign; Ok(false)
            }
            Phase::PackAssign => {
                if !archive.parent_pack.is_empty() || archive.parent_pack.capacity() != 0 { return Err(invalid("spatial parent Pack destination changed").into()); }
                let bytes = self.flat.as_ref().ok_or_else(|| invalid("spatial parent Pack copy is absent"))?;
                if !pay(cx, std::mem::size_of::<Vec<u8>>() + std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<Option<(usize, usize)>>() + std::mem::size_of::<Phase>(), false)? { return Ok(false); }
                self.pack_identity = Some((bytes.as_ptr() as usize, bytes.len())); archive.parent_pack = self.flat.take().expect("spatial parent Pack checked"); self.phase = Phase::Spr; Ok(false)
            }
            Phase::Spr => {
                if self.spr.is_none() && self.spr_pages.is_none() {
                    if !pay(cx, std::mem::size_of::<Option<SpatialDocumentSprPreparation>>(), false)? { return Ok(false); }
                    self.spr = Some(SpatialDocumentSprPreparation::new(source, cx)?); return Ok(false);
                }
                if self.spr_pages.is_none() { self.spr.as_mut().expect("spatial document history admitted").advance(source, &mut self.spr_pages, cx)?; return Ok(false); }
                if let Some(stage) = self.spr.as_mut() { if !cx.with_original_retirement(|cx| stage.close_step(cx))? { return Ok(false); } }
                if !pay(cx, std::mem::size_of::<Option<SpatialDocumentSprPreparation>>() + std::mem::size_of::<Phase>(), false)? { return Ok(false); }
                self.spr = None; self.phase = Phase::SprCopy; Ok(false)
            }
            Phase::SprCopy => {
                let pages = self.spr_pages.as_ref().expect("spatial document history pages retained");
                if self.copy.is_none() {
                    if !pay(cx, std::mem::size_of::<Option<SpatialPagedVecPreparation>>(), false)? { return Ok(false); }
                    self.copy = Some(SpatialPagedVecPreparation::new(pages, cx)?); return Ok(false);
                }
                let stage = self.copy.as_mut().expect("spatial document history copy admitted");
                if !stage.advance(pages, &mut self.flat, cx)? { return Ok(false); }
                if !cx.with_original_retirement(|cx| stage.close_step(cx))? { return Ok(false); }
                if !pay(cx, std::mem::size_of::<Option<SpatialPagedVecPreparation>>() + std::mem::size_of::<Phase>(), false)? { return Ok(false); }
                self.copy = None; self.phase = Phase::SprAssign; Ok(false)
            }
            Phase::SprAssign => {
                if !archive.parent_spr.is_empty() || archive.parent_spr.capacity() != 0 { return Err(invalid("spatial document history destination changed").into()); }
                let bytes = self.flat.as_ref().ok_or_else(|| invalid("spatial document history copy is absent"))?;
                if !pay(cx, std::mem::size_of::<Vec<u8>>() + std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<Option<(usize, usize)>>() + std::mem::size_of::<Phase>(), false)? { return Ok(false); }
                self.spr_identity = Some((bytes.as_ptr() as usize, bytes.len())); archive.parent_spr = self.flat.take().expect("spatial document history checked"); self.phase = Phase::Cleanup; Ok(false)
            }
            Phase::Cleanup => unreachable!("spatial parent cleanup is handled before active phases"),
        }
    }

    /// 📏️ Quotes the selected parent encoder and same-turn slot removal.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        use super::member_entry::{fixed, page_demands, retire_demands};
        if !self.closing { return Ok(fixed(1)); }
        if let Some(stage) = self.copy.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialPagedVecPreparation>>())) } else { Ok(stage.close_demands()) }; }
        if let Some(stage) = self.spr.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialDocumentSprPreparation>>())) } else { stage.close_demands(body) }; }
        if self.spr_pages.is_some() { return Ok(page_demands(&self.spr_pages)); }
        if let Some(stage) = self.pack.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialMemberPackPreparation>>())) } else { stage.close_demands(body) }; }
        if self.flat.is_some() || self.retiring_flat.is_some() { return retire_demands(&self.flat, &self.retiring_flat, body); }
        retire_demands(&self.pack_output, &self.retiring_pack, body)
    }

    /// ♻️ Returns every partial output, page and encoder before the parent source can retire.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.closing { if !pay(cx, 1, true)? { return Ok(false); } self.closing = true; return Ok(false); }
        if let Some(stage) = self.copy.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialPagedVecPreparation>>(), true)? { return Ok(false); } self.copy = None; return Ok(false);
        }
        if let Some(stage) = self.spr.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialDocumentSprPreparation>>(), true)? { return Ok(false); } self.spr = None; return Ok(false);
        }
        if !close_pages(&mut self.spr_pages, cx)? { return Ok(false); }
        if let Some(stage) = self.pack.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialMemberPackPreparation>>(), true)? { return Ok(false); } self.pack = None; return Ok(false);
        }
        if !retire(&mut self.flat, &mut self.retiring_flat, cx)? { return Ok(false); }
        if !retire(&mut self.pack_output, &mut self.retiring_pack, cx)? { return Ok(false); }
        Ok(true)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.pack.is_none() && self.pack_output.is_none() && self.spr.is_none() && self.spr_pages.is_none() && self.copy.is_none() && self.flat.is_none() && self.retiring_pack.is_none() && self.retiring_flat.is_none()
    }
}

impl Drop for SpatialParentOutputPreparation {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "spatial parent output requires funded close"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
