//! 📦️ A retained, bounded native Pack read of one original CAD-owned BRep child.

#[path = "📦️carrier.rs"]
pub mod carrier;
#[path = "📤️download.rs"]
pub mod download;
pub use semio_s_artifact_cad_cad_io::brep_selection as selection;
#[path = "🔗️selected-source.rs"]
pub mod selected_source;
#[path = "📦️staging.rs"]
pub mod staging;
#[path = "🧵️job.rs"]
pub mod job;

use semio_framework_job::{close_original_retained_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_os_kernel::os_store::serialization::{ArtifactStoreSnapshot, OriginalSnapshotPackExport, OriginalSnapshotPackOutput};
use semio_plugin::{ChildContentView, Fault};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;

/// 🧵️ Keeps only the paid Pack writer and original child identity between turns.
#[derive(Default)]
pub struct CadBrepPackWork {
    writer: Option<Box<OriginalSnapshotPackExport>>,
    identity: Option<(usize, usize, usize, usize, [u8; 32], usize)>,
    scan: usize,
    found: bool,
    scanned: bool,
    transferred: bool,
}

impl CadBrepPackWork {
    /// 📏️ Quotes the next real writer action for the caller's retained grant.
    pub fn advance_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.identity.is_none() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<(usize, usize, usize, usize, [u8; 32], usize)>>(), depth: 1, ..Default::default() }); }
        if !self.scanned { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<usize>() + 2 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() }); }
        match self.writer.as_ref() {
            None => Ok(OriginalSnapshotPackExport::capture_demands()),
            Some(writer) if writer.ready() => Ok(OriginalSnapshotPackExport::take_demands()),
            Some(writer) => writer.advance_demands(),
        }
    }

    /// 📸️ Reborrows the exact captured child and advances its canonical native Pack writer.
    pub fn advance(&mut self, snapshot: &CadSnapshot, children: &ChildContentView, child_id: &str, maximum_bytes: usize, cx: &mut StepContext<'_>, output: &mut Option<OriginalSnapshotPackOutput>) -> Result<bool, OriginalTurnFailure> {
        if self.transferred || output.is_some() { return Err(Fault::from("cad.export.brep-pack-repeated").into()); }
        if maximum_bytes == 0 || maximum_bytes > semio_s_artifact_stdio_semio_brep_schema::carrier::MAX_SOURCE_PACK_BYTES {
            return Err(Fault::from("cad.export.brep-pack-capacity").into());
        }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if child_id.len() > semio_s_artifact_stdio_semio_brep_schema::carrier::MAX_SOURCE_ID_BYTES || child_id.chars().count() > semio_s_artifact_stdio_semio_brep_schema::carrier::MAX_SOURCE_ID_CHARACTERS || child_id.trim().is_empty() || snapshot.breps.len() > 1024 { return Err(Fault::from("cad.export.brep-child-not-owned").into()); }
        let revision = children.revision("breps", child_id).map_err(OriginalTurnFailure::from)?;
        let root = children.root.as_ref().map_or(0, |root| std::sync::Arc::as_ptr(root) as usize);
        let identity = (snapshot as *const CadSnapshot as usize, root, child_id.as_ptr() as usize, child_id.len(), revision, maximum_bytes);
        if self.identity.is_some_and(|captured| captured != identity) { return Err(Fault::from("cad.export.brep-child-changed").into()); }
        if self.identity.is_none() {
            let demand = self.advance_demand()?;
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
            self.identity = Some(identity);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(false);
        }
        if !self.scanned {
            let demand = self.advance_demand()?;
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
            let start = self.scan;
            let end = self.scan.saturating_add(cx.fuel_remaining().min(64) as usize).min(snapshot.breps.len());
            let mut duplicate = false;
            while self.scan < end {
                if snapshot.breps[self.scan].child_id == child_id {
                    duplicate |= self.found;
                    self.found = true;
                }
                self.scan += 1;
            }
            self.scanned = self.scan == snapshot.breps.len();
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            let receipt = cx.consume_retained(progress);
            cx.consume_fuel((end.saturating_sub(start) as u64).max(1));
            if duplicate || (self.scanned && !self.found) {
                return Err(OriginalTurnFailure { effects: progress, primary: Fault::from("cad.export.brep-child-not-owned").into(), receipt_refusal: receipt.err(), context_refusal: None, work_refusal: None });
            }
            receipt?;
            return Ok(false);
        }
        let child = children.typed_read::<SemioBrepSnapshot>("breps", child_id).map_err(OriginalTurnFailure::from)?;
        let view = child.native_pack_source().ok_or_else(|| Fault::from("cad.export.brep-pack-unavailable"))?;
        let epoch = u64::from_be_bytes(revision[..8].try_into().expect("revision width"));
        if self.writer.is_none() {
            OriginalSnapshotPackExport::admit(view, epoch, maximum_bytes, cx, &mut self.writer)?;
            return Ok(false);
        }
        let writer = self.writer.as_mut().expect("writer checked");
        if writer.ready() {
            if writer.take(cx, output)? { self.transferred = true; return Ok(true); }
            return Ok(false);
        }
        writer.advance(view, epoch, cx)?;
        Ok(false)
    }

    /// 📏️ Quotes a cancellation or successful-transfer close action.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        match self.writer.as_ref() {
            None => Ok(RetirementDemand::default()),
            Some(writer) if writer.terminal_is_empty() => Ok(OriginalSnapshotPackExport::boxed_release_demands()),
            Some(writer) => writer.close_demands(),
        }
    }

    /// ♻️ Returns the writer and its pages on cancellation or after output transfer.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let Some(writer) = self.writer.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() }); };
        if !writer.terminal_is_empty() {
            let before = cx.retained_progress();
            writer.close(cx)?;
            let after = cx.retained_progress();
            let invalid = || semio_framework_value::ValueError::invariant("cad BRep close progress moved backwards");
            let progress = RetainedCloneProgress {
                copied_items: after.copied_items.checked_sub(before.copied_items).ok_or_else(invalid)?,
                copied_bytes: after.copied_bytes.checked_sub(before.copied_bytes).ok_or_else(invalid)?,
                retained_capacity_bytes: after.retained_capacity_bytes.checked_sub(before.retained_capacity_bytes).ok_or_else(invalid)?,
                released_bytes: after.released_bytes.checked_sub(before.released_bytes).ok_or_else(invalid)?,
            };
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let demand = OriginalSnapshotPackExport::boxed_release_demands();
        close_original_retained_step(cx, demand, |_| {
            self.writer = None;
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })), work: 1 }
        })
    }

    /// 📭️ Reports that no writer or output page remains owned by this work.
    pub fn terminal_is_empty(&self) -> bool { self.writer.is_none() }
}
