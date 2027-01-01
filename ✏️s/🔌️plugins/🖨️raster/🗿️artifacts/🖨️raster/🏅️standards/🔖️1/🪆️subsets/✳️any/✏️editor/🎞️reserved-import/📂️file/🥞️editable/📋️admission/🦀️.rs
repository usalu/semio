//! 📋️ Drives exact Photoshop file admission on the editor's original operation.
use super::{source_authorized, source_error, PsdFileSource, PsdFileSourceStep};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{
    retained_clone::{retained_clone_grant_admits, RetainedCloneClose},
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep,
    RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind,
};
use semio_s_artifact_raster_raster_io_psd::{
    RasterPsdEditableAdmission, RasterPsdEditableDocument, RasterPsdEditableError,
    RasterPsdEditableLimits, RasterPsdSource, RasterPsdSourceError,
};
use std::mem::size_of;

const LIMITS: RasterPsdEditableLimits = RasterPsdEditableLimits {
    metadata_bytes: 16 * 1024 * 1024, decoded_bytes: 64 * 1024 * 1024, depth: 32, name_units: 4096,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PsdFileAdmissionStep {
    Bitmap,
    Pending,
    Editable,
}

/// 🧵️ Holds the chooser's original input until the complete editable source is admitted.
#[derive(Default)]
pub struct PsdFileAdmission {
    source: PsdFileSource,
    prepared: Option<RasterPsdSource>,
    admission: Option<RasterPsdEditableAdmission>,
    document: Option<RasterPsdEditableDocument>,
    retirement: RetainedCloneClose,
    transferred: bool,
    closing: bool,
}

impl PsdFileAdmission {
    /// 📐️ Reads validated dimensions once the editable document is ready for placement.
    pub fn extent(&self) -> Option<(u32, u32)> {
        self.document.as_ref()?.cursor.extent()
    }

    /// ⛽️ Quotes the next owned source, planner, or handoff turn to the host.
    pub fn next_demand(&self, input: Option<&[u8]>) -> RetirementDemand {
        let copy_bytes = if self.document.is_some() {
            2 * size_of::<Option<RasterPsdEditableDocument>>()
        } else if let Some(admission) = &self.admission {
            if !admission.progress().done {
                return admission.next_demand();
            }
            size_of::<RasterPsdEditableDocument>()
        } else if self.prepared.is_some() {
            RasterPsdEditableAdmission::construction_copy_bytes() + size_of::<Option<RasterPsdSource>>()
        } else {
            return self.source.next_demand(input);
        };
        RetirementDemand { copy_bytes, depth: 2, ..Default::default() }
    }

    /// ⏭️ Drives one paid source or semantic turn and leaves a complete result privately owned.
    pub fn advance(&mut self, input: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>)
        -> Result<PsdFileAdmissionStep, OriginalTurnFailure>
    {
        if self.closing || self.transferred {
            return Err(ValueError::invariant("Photoshop file admission is closed or transferred").into());
        }
        if cx.is_cancelled() || cx.should_yield() {
            return Ok(PsdFileAdmissionStep::Pending);
        }
        if self.document.is_some() {
            return Ok(PsdFileAdmissionStep::Editable);
        }
        if self.admission.is_some() {
            self.advance_admission(cx)?;
        } else if self.prepared.is_some() {
            self.begin_admission(cx)?;
        } else if self.source.editable.is_some() {
            self.source.transfer_editable(&mut self.prepared, cx)?;
        } else if matches!(self.source.advance(input, cx)?, PsdFileSourceStep::Bitmap) {
            return Ok(PsdFileAdmissionStep::Bitmap);
        }
        Ok(if self.document.is_some() { PsdFileAdmissionStep::Editable } else { PsdFileAdmissionStep::Pending })
    }

    fn begin_admission(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let copy_bytes = RasterPsdEditableAdmission::construction_copy_bytes() + size_of::<Option<RasterPsdSource>>();
        if !source_authorized(cx, copy_bytes)? {
            return Ok(());
        }
        if !matches!(self.prepared, Some(RasterPsdSource::Editable { .. })) {
            return Err(ValueError::invariant("Photoshop plan requires its admitted editable source").into());
        }
        let grant = cx.retained_grant();
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.performed(1)? {
                return Ok(false);
            }
            let Some(RasterPsdSource::Editable { source, records }) = self.prepared.take() else {
                return Err(ValueError::invariant("Photoshop source disappeared before planner admission"));
            };
            match RasterPsdEditableAdmission::new(source, records, LIMITS) {
                Ok(admission) => {
                    self.admission = Some(admission);
                    Ok(true)
                }
                Err((error, source)) => {
                    self.prepared = Some(RasterPsdSource::Editable { source, records });
                    Err(source_error(RasterPsdSourceError::Codec(error)))
                }
            }
        })? else {
            return Ok(());
        };
        cx.consume_work(performed);
        if performed != 0 {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
        }
        result?;
        Ok(())
    }

    fn advance_admission(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let demand = self.next_demand(None);
        let admission = self.admission.as_mut().expect("Photoshop semantic work is active");
        let done = admission.progress().done;
        let fuel = if done { 1 } else { admission.next_work_units() };
        let ceiling = cx.original_turn_ceiling().0;
        if ceiling.maximum_items == 0 || !retained_clone_grant_admits(ceiling, demand) {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Photoshop semantic work exceeds the original grant").into());
        }
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || cx.fuel_remaining() < fuel {
            return Ok(());
        }
        let Some(((result, capacity), performed)) = cx.with_original_source_effect(grant, |_, effect| {
            let result = if done {
                admission.take_result(effect).map(|result| {
                    result.map_or_else(RetainedCloneProgress::default, |(document, receipt)| {
                        self.document = Some(document);
                        receipt
                    })
                })
            } else {
                admission.advance(effect)
            };
            (result, effect.actual().unwrap_or(0))
        })? else {
            return Ok(());
        };
        cx.consume_work(performed);
        match result {
            Ok(receipt) => cx.consume_retained(receipt)?,
            Err(error) => {
                if performed != 0 || capacity != 0 {
                    cx.consume_retained(RetainedCloneProgress {
                        copied_items: usize::try_from(performed).unwrap_or(usize::MAX).min(grant.maximum_items),
                        copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default()
                    })?;
                }
                return Err(admission_error(error).into());
            }
        }
        Ok(())
    }

    /// 📦️ Delivers the validated document into the caller's paid private transaction owner.
    pub fn transfer_document(&mut self, next: &mut Option<RasterPsdEditableDocument>, cx: &mut StepContext<'_>)
        -> Result<bool, OriginalTurnFailure>
    {
        if self.closing || self.transferred || next.is_some() || self.document.is_none() {
            return Err(ValueError::invariant("admitted Photoshop document or its destination is unavailable").into());
        }
        let copy_bytes = 2 * size_of::<Option<RasterPsdEditableDocument>>();
        if cx.is_cancelled() || cx.should_yield() || !source_authorized(cx, copy_bytes)? {
            return Ok(false);
        }
        let grant = cx.retained_grant();
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.performed(1)? {
                return Ok(false);
            }
            *next = self.document.take();
            self.transferred = true;
            Ok::<_, ValueError>(true)
        })? else {
            return Ok(false);
        };
        cx.consume_work(performed);
        if result? {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
        }
        Ok(self.transferred)
    }

    pub fn cancel(&mut self) {
        self.closing = true;
        self.source.begin_close();
        if let Some(admission) = &mut self.admission {
            admission.cancel();
        }
    }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.retirement.is_empty() {
            return self.retirement.demands(body);
        }
        if self.document.is_some() {
            return self.retirement.next_owner_demands::<RasterPsdEditableDocument>(true, &None, body);
        }
        if self.admission.is_some() {
            return self.retirement.next_owner_demands::<RasterPsdEditableAdmission>(true, &None, body);
        }
        if self.prepared.is_some() {
            return self.retirement.next_owner_demands::<RasterPsdSource>(true, &None, body);
        }
        self.source.close_demands(body)
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.retirement.is_empty() {
            return self.retirement.step_granted(body, effect);
        }
        let step = if self.document.is_some() {
            self.retirement.begin_granted(&mut self.document, effect)
        } else if self.admission.is_some() {
            self.retirement.begin_granted(&mut self.admission, effect)
        } else if self.prepared.is_some() {
            self.retirement.begin_granted(&mut self.prepared, effect)
        } else {
            return self.source.close_step(body, effect);
        };
        RetirementPollExit::settle(effect, step.result.map(|value| value.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.document.is_none() && self.admission.is_none() && self.prepared.is_none()
            && self.retirement.is_empty() && self.source.terminal_is_empty()
    }
}

fn admission_error(error: RasterPsdEditableError) -> ValueError {
    match error {
        RasterPsdEditableError::Authority(error) => error,
        RasterPsdEditableError::Codec(error) => source_error(RasterPsdSourceError::Codec(error)),
        RasterPsdEditableError::Stopped => ValueError::invariant("Photoshop semantic admission was already closed"),
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
