//! 🥞️ Holds the chooser's decoded bytes while selecting the editable Photoshop route.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{
    retained_clone::RetainedCloneClose, OriginalRetirementPoll, RetainedAllocationEffect,
    RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit,
    ValueError, ValueRefusalKind,
};
use semio_s_artifact_raster_raster_io_psd::{RasterPsdSource, RasterPsdSourceError, RasterPsdSourceWork};
use std::mem::size_of;

/// 🧮️ Reserves two image assets and one layer per admitted record, plus the first canvas.
pub const PSD_FILE_MAXIMUM_MUTATIONS: usize = 3 * semio_s_artifact_raster_raster_io_psd::RASTER_PSD_MAXIMUM_EDITABLE_RECORDS + 1;

/// 🔍️ Selects the layered reservation for Photoshop bytes before the paid full decode.
pub fn is_psd_base64(encoded: &str) -> bool {
    matches!(encoded.as_bytes().get(..6), Some([b'O', b'E', b'J', b'Q', b'U', b'w'..=b'z']))
}

pub(crate) enum PsdFileSourceStep {
    Bitmap,
    Pending,
    Editable,
}

#[derive(Default)]
pub(crate) struct PsdFileSource {
    work: Option<RasterPsdSourceWork>,
    editable: Option<RasterPsdSource>,
    retirement: RetainedCloneClose,
    bitmap: bool,
    transferred: bool,
}

impl PsdFileSource {
    fn next_demand(&self, input: Option<&[u8]>) -> RetirementDemand {
        let copy_bytes = if self.editable.is_some() {
            2 * size_of::<Option<RasterPsdSource>>()
        } else if let Some(work) = &self.work {
            work.next_copy_bytes()
        } else if !self.bitmap && !self.transferred && input.is_some_and(|bytes| bytes.starts_with(b"8BPS")) {
            size_of::<Option<Vec<u8>>>() + size_of::<RasterPsdSourceWork>()
        } else {
            return RetirementDemand { depth: 1, ..Default::default() };
        };
        RetirementDemand { copy_bytes, depth: 2, ..Default::default() }
    }

    /// ⏭️ Inspects owned PSD/PSB input and returns composite bytes to the bitmap path under the original grant.
    pub(crate) fn advance(
        &mut self,
        input: &mut Option<Vec<u8>>,
        cx: &mut StepContext<'_>,
    ) -> Result<PsdFileSourceStep, OriginalTurnFailure> {
        if self.bitmap {
            return Ok(PsdFileSourceStep::Bitmap);
        }
        if self.transferred {
            return Err(ValueError::invariant("editable Photoshop input has already moved").into());
        }
        if self.editable.is_some() {
            return Ok(PsdFileSourceStep::Editable);
        }
        if cx.is_cancelled() || cx.should_yield() {
            return Ok(PsdFileSourceStep::Pending);
        }
        if self.work.is_none() {
            let Some(bytes) = input.as_ref() else { return Ok(PsdFileSourceStep::Pending) };
            if !bytes.starts_with(b"8BPS") {
                self.bitmap = true;
                return Ok(PsdFileSourceStep::Bitmap);
            }
            let copy_bytes = size_of::<Option<Vec<u8>>>() + size_of::<RasterPsdSourceWork>();
            let grant = cx.retained_grant();
            if !source_authorized(cx, copy_bytes)? {
                return Ok(PsdFileSourceStep::Pending);
            }
            let Some((admitted, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                if !effect.performed(1)? {
                    return Ok(false);
                }
                let bytes = input.take().ok_or_else(|| ValueError::invariant("Photoshop allocation disappeared before admission"))?;
                self.work = Some(RasterPsdSourceWork::new(bytes, semio_s_artifact_raster_raster_import_ingress::MAXIMUM_ENCODED_BYTES));
                Ok::<_, ValueError>(true)
            })? else {
                return Ok(PsdFileSourceStep::Pending);
            };
            cx.consume_work(performed);
            if admitted? {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
            }
            return Ok(PsdFileSourceStep::Pending);
        }
        if input.is_some() {
            return Err(ValueError::invariant("Photoshop admission cannot replace a second original source").into());
        }
        let work = self.work.as_mut().expect("Photoshop source stage is occupied");
        let grant = cx.retained_grant();
        let copy_bytes = work.next_copy_bytes();
        if !source_authorized(cx, copy_bytes)? {
            return Ok(PsdFileSourceStep::Pending);
        }
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if work.layer_count().is_some() {
                work.take(effect).map(|result| result.map_or((None, RetainedCloneProgress::default()), |(source, receipt)| (Some(source), receipt)))
            } else {
                work.advance(effect).map(|receipt| (None, receipt))
            }
        })? else {
            return Ok(PsdFileSourceStep::Pending);
        };
        cx.consume_work(performed);
        let (source, receipt) = match result {
            Ok(result) => result,
            Err(error) => {
                if performed != 0 {
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
                }
                return Err(source_error(error).into());
            }
        };
        let stage = match source {
            Some(RasterPsdSource::Composite(bytes)) => {
                *input = Some(bytes);
                self.bitmap = true;
                PsdFileSourceStep::Bitmap
            }
            Some(source @ RasterPsdSource::Editable { .. }) => {
                self.editable = Some(source);
                PsdFileSourceStep::Editable
            }
            None => PsdFileSourceStep::Pending,
        };
        cx.consume_retained(receipt)?;
        Ok(stage)
    }

    /// 📦️ Moves the admitted editable source to the next owned stage without touching its bytes.
    pub(crate) fn transfer_editable(
        &mut self,
        next: &mut Option<RasterPsdSource>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if next.is_some() || self.editable.is_none() || self.transferred {
            return Err(ValueError::invariant("editable Photoshop source or destination is not ready").into());
        }
        let copy_bytes = 2 * size_of::<Option<RasterPsdSource>>();
        let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || !source_authorized(cx, copy_bytes)? {
            return Ok(false);
        }
        let Some((moved, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.performed(1)? {
                return Ok(false);
            }
            *next = self.editable.take();
            self.transferred = true;
            Ok::<_, ValueError>(true)
        })? else {
            return Ok(false);
        };
        cx.consume_work(performed);
        if moved? {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
        }
        Ok(self.transferred)
    }

    pub(crate) fn begin_close(&mut self) {
        if let Some(work) = &mut self.work {
            work.cancel();
        }
    }

    pub(crate) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.retirement.is_empty() {
            return self.retirement.demands(body);
        }
        if self.editable.is_some() {
            return self.retirement.next_owner_demands::<RasterPsdSource>(true, &None, body);
        }
        self.retirement.next_owner_demands::<RasterPsdSourceWork>(self.work.is_some(), &None, body)
    }

    pub(crate) fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.retirement.is_empty() {
            return self.retirement.step_granted(body, effect);
        }
        if self.work.is_none() && self.editable.is_none() {
            return RetirementPollExit::settle(effect, Ok(RetainedCloneStep::Complete(Default::default())));
        }
        let result = if self.editable.is_some() {
            self.retirement.begin_granted(&mut self.editable, effect).result
        } else {
            self.retirement.begin_granted(&mut self.work, effect).result
        }.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into);
        RetirementPollExit::settle(effect, result)
    }

    pub(crate) fn terminal_is_empty(&self) -> bool {
        self.work.is_none() && self.editable.is_none() && self.retirement.is_empty()
    }
}

fn source_authorized(cx: &StepContext<'_>, copy_bytes: usize) -> Result<bool, ValueError> {
    let ceiling = cx.original_turn_ceiling().0;
    if copy_bytes > ceiling.maximum_copy_bytes || ceiling.maximum_depth < 2 || ceiling.maximum_items == 0 {
        return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Photoshop source admission exceeds the original grant"));
    }
    let grant = cx.retained_grant();
    Ok(grant.maximum_items != 0 && grant.maximum_copy_bytes >= copy_bytes && grant.maximum_depth >= 2 && cx.fuel_remaining() != 0)
}

fn source_error(error: RasterPsdSourceError) -> ValueError {
    match error {
        RasterPsdSourceError::Authority(error) => error,
        RasterPsdSourceError::Codec(error) if error.code() == "psd.limit" =>
            ValueError::literal(ValueRefusalKind::OwnershipLimit, "PSD exceeds its import limit"),
        RasterPsdSourceError::Codec(error) if error.code().starts_with("psd.unsupported.") =>
            ValueError::literal(ValueRefusalKind::InvalidValue, "PSD format is unsupported"),
        RasterPsdSourceError::Codec(_) =>
            ValueError::literal(ValueRefusalKind::InvalidValue, "PSD data is malformed or truncated"),
        _ => ValueError::invariant("Raster Photoshop source is not ready to transfer"),
    }
}

#[path = "📋️admission/🦀️.rs"]
mod admission;
pub use admission::{PsdFileAdmission, PsdFileAdmissionStep};

#[path = "🪪️identity/🦀️.rs"]
mod identity;
pub use identity::{PsdFileIdentity, PsdFileIdentityWork};

#[path = "🧾️transaction/🦀️.rs"]
mod transaction;
pub use transaction::{PsdFileTransaction, PsdFileTransactionPhase, PsdFileTransactionStep};

#[path = "📁️snapshot/🦀️.rs"]
mod snapshot;
pub use snapshot::PsdFileSnapshotWork;

#[path = "📂️open/🦀️.rs"]
mod open;
pub use open::PsdNaturalFileWork;

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
