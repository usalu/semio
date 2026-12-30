//! 📚️ Original-funded source and owned-geometry admission for the staged beam form.
use super::beam_resize::{BeamResizeAdmission, BeamResizePlan};
use super::beam_resize_stage_input::BeamResizeStageInput;
use crate::details::source_loan::SourceLoan;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::action_staging::StagedFormRequest;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
use semio_ui_locale::Locale;
use std::{mem::size_of, sync::Arc};

#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct BeamResizeStageOwner {
    request: Option<StagedFormRequest>,
    loan: SourceLoan,
    scan: Option<BeamResizePlan>,
    geometry: Option<BeamResizeAdmission>,
    instance: Option<u32>,
}

impl BeamResizeStageOwner {
    pub(super) fn receive(
        &mut self,
        donor: &mut Option<StagedFormRequest>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        check_cancel(cx)?;
        if self.request.is_some() || donor.is_none() {
            return Err(invalid("beam.stage-request").into());
        }
        let bytes = 2 * size_of::<StagedFormRequest>();
        if !charge(cx, bytes)? { return Ok(false); }
        self.request = donor.take();
        Ok(true)
    }

    pub(super) fn demands(&self) -> Result<RetirementDemand, ValueError> {
        let mut demand = self.loan.demands()?;
        demand.copy_bytes = demand.copy_bytes.max(scan_bytes());
        demand.depth = demand.depth.max(1);
        Ok(demand)
    }

    pub(super) fn advance(
        &mut self,
        shared: &Arc<IfcSnapshot>,
        snapshot: &IfcSnapshot,
        revision: [u8; 32],
        instance: u32,
        window: Option<&str>,
        locale: Locale,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        check_cancel(cx)?;
        if !self.loan.advance(shared, snapshot, revision, cx)? { return Ok(false); }
        let request = self.request.as_ref().ok_or_else(|| invalid("beam.stage-request"))?;
        if !request.context_matches(window, locale) || self.instance.is_some_and(|expected| expected != instance) {
            return Err(invalid("beam.stage-context").into());
        }
        if self.geometry.is_some() { return Ok(true); }
        if !charge(cx, scan_bytes())? { return Ok(false); }

        let source = self.loan.source().ok_or_else(|| invalid("beam.stage-source"))?.try_authority()?.get()?;
        let Some(scan) = &mut self.scan else {
            let input = BeamResizeStageInput::from_request(request, revision, instance, window, locale)?;
            self.scan = Some(BeamResizePlan::new(source, input.query).map_err(invalid)?);
            self.instance = Some(instance);
            return Ok(false);
        };
        self.geometry = scan.step(source, revision, instance, false).map_err(invalid)?;
        Ok(self.geometry.is_some())
    }

    pub(super) fn geometry(&self) -> Option<BeamResizeAdmission> { self.geometry }

    pub(super) fn request(&self) -> Option<&StagedFormRequest> { self.request.as_ref() }

    pub(super) fn close_work(&self, body: usize) -> Result<u64, ValueError> { self.loan.close_work(body) }
}

fn scan_bytes() -> usize { size_of::<BeamResizePlan>() + size_of::<BeamResizeAdmission>() }

fn check_cancel(cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    if cx.is_cancelled() {
        return Err(ValueError::literal(ValueRefusalKind::Canceled, "beam.stage-cancelled").into());
    }
    Ok(())
}

fn charge(cx: &mut StepContext<'_>, bytes: usize) -> Result<bool, OriginalTurnFailure> {
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    if cx.should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) {
        return Ok(false);
    }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(true)
}

fn invalid(code: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, code) }
