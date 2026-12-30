//! 🛠️ Retained producer for the ordinary native IFC staged beam editor.
use super::beam_resize_body::BeamResizeBodySource;
use super::beam_resize_stage_build::{build, construction_demand};
use super::beam_resize_stage_input::BeamResizeStageInput;
use super::beam_resize_stage_owner::BeamResizeStageOwner;
use super::beam_resize_preview::BeamResizePreview;
use semio_framework_job::{OriginalConstructionAdmission, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::action_staging::StagedFormRequest;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
use semio_ui_locale::Locale;
use std::sync::Arc;

#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct BeamResizeStageProducer {
    owner: BeamResizeStageOwner,
    body: Option<BeamResizeBodySource>,
    construction: OriginalConstructionAdmission,
    preview: BeamResizePreview,
}

impl BeamResizeStageProducer {
    pub(super) fn receive(
        &mut self,
        request: &mut Option<StagedFormRequest>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.owner.receive(request, cx)
    }

    pub(super) fn received(&self) -> bool { self.owner.request().is_some() }

    pub(super) fn body(&self) -> Option<&BeamResizeBodySource> { self.body.as_ref() }

    pub(super) fn context_matches(&self, window: Option<&str>, locale: Locale) -> Result<bool, ValueError> {
        Ok(self.owner.request().ok_or_else(invalid)?.context_matches(window, locale))
    }

    pub(super) fn demands(&self) -> Result<RetirementDemand, ValueError> {
        let mut demand = self.owner.demands()?;
        if self.owner.geometry().is_some() && self.body.is_none() {
            let preview = self.preview.demands();
            demand.copy_bytes = demand.copy_bytes.max(preview.copy_bytes);
            demand.depth = demand.depth.max(preview.depth);
            let quote = construction_demand(&self.owner.request().ok_or_else(invalid)?.token);
            demand.copy_bytes = demand.copy_bytes.max(quote.copy_bytes);
            demand.capacity_bytes = demand.capacity_bytes.max(quote.capacity_bytes);
            demand.depth = demand.depth.max(quote.depth);
        }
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
        let had_geometry = self.owner.geometry().is_some();
        if !self.owner.advance(shared, snapshot, revision, instance, window, locale, cx)? {
            return Ok(false);
        }
        if self.body.is_some() { return Ok(true); }
        if !had_geometry { return Ok(false); }
        let request = self.owner.request().ok_or_else(invalid)?;
        let input = BeamResizeStageInput::from_request(request, revision, instance, window, locale)?;
        let geometry = self.owner.geometry().ok_or_else(invalid)?;
        if !self.preview.advance(snapshot, &input, geometry, locale, cx)? { return Ok(false); }
        let preview = self.preview.outcome().ok_or_else(invalid)?;
        build(request, &input, geometry, preview, &mut self.construction, &mut self.body, cx)
    }

    pub(super) fn close_work(&self, body: usize) -> Result<u64, ValueError> { self.owner.close_work(body) }
}

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "beam.stage-producer") }
