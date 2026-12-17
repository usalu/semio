//! 📚 Resumable preparation of a certified range cache and its destination.

use super::{RangeCacheCertificate, RangeCacheStep, RangeCacheWork};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::{
    range_expression::RangeExpressionStatus, range_expression_work::RangeExpressionWork, NumericPreview,
};
use semio_s_artifact_stdio_xlsx_base_destination_work::{
    range_destination::{RangeDestination, RangeDestinationStep, RangePlacement, RangePlacementCapture},
    DestinationProof,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_worksheet_source::OriginalWorksheetRead;
use std::{mem::size_of, sync::Arc};

/// 🚦 Reports readiness or a formula that must use general recalculation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RangePreparationStep { Pending, GeneralRequired, Ready }

/// 📦 Owns the range parser, physical placement, and ordered cache through original Source turns.
#[derive(Default)]
pub struct RangeCachePreparation {
    range: Option<RangeExpressionWork>,
    destination: Option<RangeDestination>,
    capture: Option<RangePlacementCapture>,
    placement: Option<RangePlacement>,
    work: Option<RangeCacheWork>,
    certificate: Option<RangeCacheCertificate>,
}

impl RangeCachePreparation {
    /// 📏 Quotes the next parser, placement, cache, or receipt-return turn.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.certificate.is_some() {
            return self.work.as_ref().map_or_else(|| Ok(Default::default()), RangeCacheWork::close_demand);
        }
        if let Some(work) = &self.work {
            return if work.is_ready() { Ok(RangeCacheWork::finish_demand()) } else { work.demand() };
        }
        if self.placement.is_some() {
            return Ok(if self.capture.is_some() { RangePlacementCapture::close_demand() } else { RangeCacheWork::birth_demand() });
        }
        if let Some(capture) = &self.capture {
            return Ok(if capture.has_placement() { RangePlacementCapture::issue_demand() } else { RangePlacementCapture::placement_demand() });
        }
        if self.destination.is_some() {
            return Ok(RangePlacementCapture::birth_demand());
        }
        Ok(match self.range.as_ref() {
            None => RangeExpressionWork::receive_demand(),
            Some(range) if range.is_finished() => RangeDestination::birth_demand(),
            Some(_) => RangeExpressionWork::demand(),
        })
    }

    /// ⏭ Performs one paid original-source action without blocking the editor.
    pub fn advance(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, preview: &NumericPreview, cx: &mut StepContext<'_>) -> Result<RangePreparationStep, OriginalTurnFailure> {
        use RangePreparationStep as Step;
        if self.certificate.is_some() {
            if self.work.is_none() { return Ok(Step::Ready); }
            cx.with_original_retirement(|cx| RangeCacheWork::close(&mut self.work, read, cx))?;
        } else if let Some(work) = &mut self.work {
            let placement = self.placement.as_ref().ok_or_else(missing_placement)?;
            if work.is_ready() {
                work.finish(placement, read, generation, revision, owner, preview, &mut self.certificate, cx)?;
            } else if work.advance(placement, read, generation, revision, owner, preview, cx)? == RangeCacheStep::NeedGeneral {
                return Ok(Step::GeneralRequired);
            }
        } else if let Some(placement) = &self.placement {
            if self.capture.is_some() {
                cx.with_original_retirement(|cx| RangePlacementCapture::close(&mut self.capture, read, cx))?;
            } else {
                RangeCacheWork::receive(&mut self.range, &mut self.destination, placement, read, generation, revision, owner, preview, &mut self.work, cx)?;
            }
        } else if let Some(destination) = &self.destination {
            let range = self.range.as_ref().ok_or_else(|| ValueError::invariant("range cache expression missing"))?;
            match &mut self.capture {
                None => { RangePlacementCapture::receive(destination, range, read, generation, revision, owner, preview, &mut self.capture, cx)?; }
                Some(capture) if capture.has_placement() => { capture.issue(destination, range, read, generation, revision, owner, preview, &mut self.placement, cx)?; }
                Some(capture) => { capture.capture(destination, range, read, generation, revision, owner, preview, cx)?; }
            }
        } else {
            match &mut self.range {
                None => { RangeExpressionWork::receive(read, generation, revision, owner, preview, &mut self.range, cx)?; }
                Some(range) if !range.is_finished() => {
                    if range.advance(read, generation, revision, owner, preview, cx)? == RangeExpressionStatus::GeneralRequired {
                        return Ok(Step::GeneralRequired);
                    }
                }
                Some(range) => {
                    if matches!(RangeDestination::receive(range, read, generation, revision, owner, preview, &mut self.destination, cx)?, RangeDestinationStep::NeedGeneral | RangeDestinationStep::ShapeMismatch) {
                        return Ok(Step::GeneralRequired);
                    }
                }
            }
        }
        Ok(Step::Pending)
    }

    /// ✅ Reports when the certified destination can move into revision work.
    pub fn destination_ready(&self) -> bool {
        self.certificate.is_some() && self.placement.is_some() && self.work.is_none()
    }

    /// 🔐 Borrows the cache certificate while the controller owns the original preview.
    pub fn certificate(&self) -> Option<&RangeCacheCertificate> { self.certificate.as_ref() }

    /// 📤 Borrows the certificate to transfer its rows into the authenticated mutation.
    pub fn certificate_mut(&mut self) -> Option<&mut RangeCacheCertificate> { self.certificate.as_mut() }

    /// 📏 Quotes returning the exact certified destination to the parent revision work.
    pub fn destination_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<RangePlacement>>() + size_of::<Option<DestinationProof>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// 📍 Transfers the original range placement after its cache is certified.
    pub fn take_destination(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, preview: &NumericPreview, output: &mut Option<DestinationProof>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let placement = self.placement.as_ref().ok_or_else(missing_placement)?;
        let certificate = self.certificate.as_ref().ok_or_else(|| ValueError::invariant("range cache certificate missing"))?;
        if self.work.is_some() || output.is_some() || !certificate.matches(placement, read, generation, revision, owner, preview, cx)? {
            return Err(ValueError::invariant("range cache destination source changed").into());
        }
        let demand = Self::destination_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *output = self.placement.take().map(DestinationProof::Range);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_some())
    }

    /// 📉 Quotes the next original Source return.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(work) = &self.work { return work.close_demand(); }
        if let Some(certificate) = &self.certificate { return Ok(certificate.close_demand()); }
        if self.placement.is_some() { return Ok(RangePlacement::close_demand()); }
        if self.capture.is_some() { return Ok(RangePlacementCapture::close_demand()); }
        if self.destination.is_some() { return Ok(RangeDestination::close_demand()); }
        if self.range.is_some() { return Ok(RangeExpressionWork::close_demand()); }
        Ok(Default::default())
    }

    /// ♻️ Returns one owner under the original Source, including after cancellation.
    pub fn close(&mut self, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.work.is_some() { RangeCacheWork::close(&mut self.work, read, cx)?; }
        else if self.certificate.is_some() { RangeCacheCertificate::close(&mut self.certificate, read, cx)?; }
        else if self.placement.is_some() { RangePlacement::close(&mut self.placement, read, cx)?; }
        else if self.capture.is_some() { RangePlacementCapture::close(&mut self.capture, read, cx)?; }
        else if self.destination.is_some() { RangeDestination::close(&mut self.destination, read, cx)?; }
        else if self.range.is_some() { RangeExpressionWork::close(&mut self.range, read, cx)?; }
        Ok(self.is_empty())
    }

    /// ✅ Reports complete return of the preparation's owners.
    pub fn is_empty(&self) -> bool {
        self.work.is_none() && self.certificate.is_none() && self.placement.is_none()
            && self.capture.is_none() && self.destination.is_none() && self.range.is_none()
    }
}

fn missing_placement() -> ValueError { ValueError::invariant("range cache placement missing") }
