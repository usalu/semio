//! 📤️ Keeps one generation-fenced export roster in its original command.
use super::{archive_export_roster::ArchiveExportRosterWriter, archive_root_visit::{ArchiveRootFrontier, ArchiveRootObservation, ArchiveRootVisit}};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::{size_of, size_of_val};

#[derive(semio_framework_value::RetireOwned)]
pub struct ArchiveExportOwner {
    frontier: Option<ArchiveRootFrontier>,
    visit: Option<ArchiveRootVisit>,
    writer: Option<ArchiveExportRosterWriter>,
    body: Option<Vec<u8>>,
}

impl ArchiveExportOwner {
    pub const fn empty() -> Self {
        Self { frontier: None, visit: None, writer: None, body: None }
    }

    /// 🧭️ Walks the exact source while each step has remaining original work.
    pub fn advance(&mut self, current: ArchiveRootFrontier, cx: &mut StepContext<'_>,
        mut observe: impl FnMut(&mut [usize; 5]) -> Result<ArchiveRootObservation, ValueError>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.frontier.is_some_and(|frontier| frontier != current) {
            return Err(ValueError::invariant("document archive export generation changed").into());
        }
        for _ in 0..64 {
            if self.body.is_some() { return Ok(true); }
            if cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
            let fuel = cx.fuel_remaining();
            let grant = cx.retained_grant();
            let Some((result,work)) = cx.with_original_source_effect(grant, |_, effect| self.step(current, effect, &mut observe))?
                else { return Ok(false) };
            cx.consume_work(work);
            let progress = result.map_err(|error| OriginalTurnFailure::debit_original(error,cx))?;
            cx.consume_retained(progress)?;
            if fuel == cx.fuel_remaining() && progress == RetainedCloneProgress::default() { return Ok(false); }
        }
        Ok(self.body.is_some())
    }

    fn step(&mut self,current: ArchiveRootFrontier,effect: &mut RetainedAllocationEffect<'_>,
        observe: impl FnOnce(&mut [usize; 5]) -> Result<ArchiveRootObservation, ValueError>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let grant = effect.grant();
        if self.visit.is_none() {
            let bytes=size_of_val(&self.visit)+size_of_val(&self.frontier);
            if grant.maximum_items==0 || grant.maximum_copy_bytes<bytes || grant.maximum_depth==0 || !effect.performed(1)? { return Ok(Default::default()); }
            let source=effect.work_source_turn().ok_or_else(||ValueError::invariant("archive export original Source is absent"))?;
            self.visit=Some(ArchiveRootVisit::new(current,source)?);
            self.frontier=Some(current);
            return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()});
        }
        let visit=self.visit.as_mut().expect("checked original export visit");
        if visit.sealed_roots(current)?.is_none() {
            return visit.step(current,512,effect,observe);
        }
        if let Some(writer)=self.writer.as_mut() {
            if writer.is_ready(){return writer.take(&mut self.body,current,false,effect);}
            return writer.advance(visit,current,effect);
        }
        let bytes=size_of::<Option<ArchiveExportRosterWriter>>();
        if grant.maximum_items==0 || grant.maximum_copy_bytes<bytes || grant.maximum_depth==0 || !effect.performed(1)? { return Ok(Default::default()); }
        let source=effect.work_source_turn().ok_or_else(||ValueError::invariant("archive export original Source is absent"))?;
        self.writer=Some(ArchiveExportRosterWriter::new(visit,current,source)?);
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})
    }

    /// 🧾️ Moves the completed receipt after the matching archive bytes have been captured.
    pub fn take(&mut self, current: ArchiveRootFrontier) -> Result<Vec<u8>, ValueError> {
        if self.frontier != Some(current) {
            return Err(ValueError::invariant("document archive export generation changed"));
        }
        self.body.take().ok_or_else(||ValueError::invariant("document archive export roster is incomplete"))
    }
}
