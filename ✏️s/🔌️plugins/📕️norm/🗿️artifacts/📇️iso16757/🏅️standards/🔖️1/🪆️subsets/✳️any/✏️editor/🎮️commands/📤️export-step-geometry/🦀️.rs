//! 📤️ Explicit ISO selected-geometry STEP command.
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;

/// 🎯️ The explicitly selected geometry object in the authoritative snapshot.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-step-geometry")]
#[value(rename_all = "camelCase")]
pub struct ExportStepGeometry { pub geometry_id: String }

/// 🔐 Verifies the exact snapshot read and operation authority for a STEP export.
pub(crate) fn validate_input_authority(input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<crate::Iso16757PlayApp>>, cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_value::ValueError> {
    crate::static_box::authority(input, cx, [
        "STEP geometry requires the original snapshot read",
        "STEP geometry source binding changed",
        "STEP geometry snapshot read is borrowed",
        "STEP geometry snapshot read is missing",
        "STEP geometry snapshot authority changed",
    ])
}

/// 🧭️ Visits at most one original snapshot geometry per paid selection turn.
#[derive(Default)]
pub(crate) struct StepBoxSelection {
    binding: Option<semio_framework_job::OriginalSourceBinding>,
    position: usize,
    xyz: Option<[f64; 3]>,
}

impl StepBoxSelection {
    pub(crate) fn topology_admission_demand() -> semio_framework_value::RetirementDemand {
        use semio_s_spatial_kernel_semio_session::BoxSessionTopology as T;
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<T>() + std::mem::size_of::<Option<T>>(), depth: 1, ..Default::default() }
    }
    pub(crate) fn publication_admission_demand() -> semio_framework_value::RetirementDemand {
        use semio_s_spatial_kernel_semio_session::{BoxSessionPublication as P, BoxSessionSource as S, SessionCapture as C, SolidPublication as T};
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<P>() + std::mem::size_of::<Option<P>>() + std::mem::size_of::<Option<C>>() + std::mem::size_of::<Option<T>>() + std::mem::size_of::<Option<S>>(), depth: 1, ..Default::default() }
    }
    pub(crate) fn writer_admission_demand() -> semio_framework_value::RetirementDemand {
        use semio_s_artifact_stdio_step_geometry::geometry::StepSessionDelivery as W;
        use semio_s_spatial_kernel_semio_session::{BoxSessionSource as S, SessionCapture as C};
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<W>() + std::mem::size_of::<Option<W>>() + std::mem::size_of::<Option<C>>() + std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<S>>(), depth: 1, ..Default::default() }
    }
    pub(crate) fn certified_close_admission_demand() -> semio_framework_value::RetirementDemand {
        use semio_s_spatial_kernel_semio_session::{BoxSessionPublication as P, BoxSessionSource as S, SessionCapture as C};
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<P>() + std::mem::size_of::<Option<P>>() + std::mem::size_of::<Option<C>>() + std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<S>>(), depth: 1, ..Default::default() }
    }
    fn match_box(target: &str, id: &str, object: &semio_s_artifact_norm_iso16757_model::part_2::GeometryObject) -> Result<Option<[f64; 3]>, crate::static_box::BoxFault> {
        if target != id { return Ok(None); }
        crate::static_box::xyz(object).map(Some)
    }

    /// 📏️ Quotes the actual cursor, Source binding and selected dimensions.
    pub(crate) fn demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<usize>() + std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>() + std::mem::size_of::<Option<[f64; 3]>>(), depth: 1, ..Default::default() }
    }

    /// ⏭️ Revalidates the original snapshot and advances one entry without allocating.
    pub(crate) fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<crate::Iso16757PlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        cx.original_source_parent()?;
        if self.binding.as_ref().is_some_and(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("STEP selection Source changed").into()); }
        validate_input_authority(input, cx)?;
        let crate::Iso16757Command::ExportStepGeometry(command) = input.command else { return Err(ValueError::invariant("STEP geometry command changed").into()); };
        if command.geometry_id.is_empty() || command.geometry_id.len() > 1024 || command.geometry_id.chars().count() > 256 { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "STEP geometry identifier is outside its schema bounds").into()); }
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "STEP geometry selection cancelled").into()); }
        if self.xyz.is_some() { return Ok(true); }
        let Some((id, object)) = input.snapshot.geometry.objects.get_index(self.position) else { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "selected STEP geometry does not exist").into()); };
        let demand = Self::demand();
        if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
        let selected = Self::match_box(&command.geometry_id, id, object).map_err(|fault| ValueError::literal(ValueRefusalKind::InvalidValue, fault.step_message()))?;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        if self.binding.is_none() { self.binding = Some(semio_framework_job::OriginalSourceBinding::borrow(cx)); }
        if let Some(xyz) = selected { self.xyz = Some(xyz); Ok(true) } else { self.position += 1; Ok(false) }
    }

    /// 🧱️ Admits the selected box into the original paid B-rep session constructor.
    pub(crate) fn admit_topology(&self, output: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionTopology>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        if output.is_some() { return Err(ValueError::invariant("STEP topology recipient is occupied").into()); }
        let Some(xyz) = self.xyz(cx)? else { return Ok(false); };
        if cx.is_cancelled() { return Ok(false); }
        let copy = std::mem::size_of::<semio_s_spatial_kernel_semio_session::BoxSessionTopology>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionTopology>>();
        let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
        if cx.retained_grant().maximum_items < 2 || !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 2 { return Ok(false); }
        let Some(topology) = semio_s_spatial_kernel_semio_session::BoxSessionTopology::admit(&(), xyz, cx)? else { return Ok(false); };
        *output = Some(topology);
        if !cx.charge_work_unit() { return Err(ValueError::invariant("STEP topology placement lost its original work").into()); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionTopology>>(), ..Default::default() })?;
        Ok(true)
    }

    /// 🪪️ Admits the completed original topology for publication or cancelled rollback.
    pub(crate) fn admit_publication(
        &self,
        capture: &mut Option<semio_s_spatial_kernel_semio_session::SessionCapture>,
        solid: &mut Option<semio_s_spatial_kernel_semio_session::SolidPublication>,
        source: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionSource>,
        output: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionPublication>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.admit_publication_inner(capture, solid, source, output, cx, false)
    }

    pub(crate) fn admit_unpublished_close(
        &self,
        capture: &mut Option<semio_s_spatial_kernel_semio_session::SessionCapture>,
        solid: &mut Option<semio_s_spatial_kernel_semio_session::SolidPublication>,
        source: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionSource>,
        output: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionPublication>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.admit_publication_inner(capture, solid, source, output, cx, true)
    }

    fn admit_publication_inner(
        &self,
        capture: &mut Option<semio_s_spatial_kernel_semio_session::SessionCapture>,
        solid: &mut Option<semio_s_spatial_kernel_semio_session::SolidPublication>,
        source: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionSource>,
        output: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionPublication>,
        cx: &mut semio_framework_job::StepContext<'_>,
        force_close: bool,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        if output.is_some() { return Err(ValueError::invariant("STEP publication recipient is occupied").into()); }
        if self.xyz(cx)?.is_none() { return Err(ValueError::invariant("STEP geometry selection is incomplete").into()); }
        let copy = std::mem::size_of::<semio_s_spatial_kernel_semio_session::BoxSessionPublication>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionPublication>>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::SessionCapture>>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::SolidPublication>>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionSource>>();
        let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
        if cx.retained_grant().maximum_items < 2 || !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 2 { return Ok(false); }
        let publication = if force_close || cx.is_cancelled() {
            semio_s_spatial_kernel_semio_session::BoxSessionPublication::admit_close(capture, solid, source, cx)?
        } else {
            semio_s_spatial_kernel_semio_session::BoxSessionPublication::admit(capture, solid, source, cx)?
        };
        let Some(publication) = publication else { return Ok(false); };
        *output = Some(publication);
        if !cx.charge_work_unit() { return Err(ValueError::invariant("STEP publication placement lost its original work").into()); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionPublication>>(), ..Default::default() })?;
        Ok(true)
    }

    /// ✍️ Admits the exact published session and key into its bounded STEP writer.
    pub(crate) fn admit_writer(
        &self,
        capture: &mut Option<semio_s_spatial_kernel_semio_session::SessionCapture>,
        key: &mut Option<String>,
        source: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionSource>,
        output: &mut Option<semio_s_artifact_stdio_step_geometry::geometry::StepSessionDelivery>,
        release_limit: usize,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        if output.is_some() { return Err(ValueError::invariant("STEP writer recipient is occupied").into()); }
        if self.xyz(cx)?.is_none() { return Err(ValueError::invariant("STEP geometry selection is incomplete").into()); }
        if cx.is_cancelled() { return Ok(false); }
        let copy = std::mem::size_of::<semio_s_artifact_stdio_step_geometry::geometry::StepSessionDelivery>() + std::mem::size_of::<Option<semio_s_artifact_stdio_step_geometry::geometry::StepSessionDelivery>>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::SessionCapture>>() + std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionSource>>();
        let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
        if cx.retained_grant().maximum_items < 2 || !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 2 { return Ok(false); }
        let Some(writer) = semio_s_artifact_stdio_step_geometry::geometry::StepSessionDelivery::admit(capture, key, source, release_limit, cx)? else { return Ok(false); };
        *output = Some(writer);
        if !cx.charge_work_unit() { return Err(ValueError::invariant("STEP writer placement lost its original work").into()); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<semio_s_artifact_stdio_step_geometry::geometry::StepSessionDelivery>>(), ..Default::default() })?;
        Ok(true)
    }

    /// 🛑 Admits an already-published session for paid cancellation before writer ownership.
    pub(crate) fn admit_certified_close(
        &self,
        capture: &mut Option<semio_s_spatial_kernel_semio_session::SessionCapture>,
        key: &mut Option<String>,
        source: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionSource>,
        output: &mut Option<semio_s_spatial_kernel_semio_session::BoxSessionPublication>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        if output.is_some() { return Err(ValueError::invariant("STEP rollback recipient is occupied").into()); }
        if self.xyz(cx)?.is_none() { return Err(ValueError::invariant("STEP geometry selection is incomplete").into()); }
        let copy = std::mem::size_of::<semio_s_spatial_kernel_semio_session::BoxSessionPublication>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionPublication>>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::SessionCapture>>() + std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionSource>>();
        let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
        if cx.retained_grant().maximum_items < 2 || !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 2 { return Ok(false); }
        let Some(publication) = semio_s_spatial_kernel_semio_session::BoxSessionPublication::admit_published_close(capture, key, source, cx)? else { return Ok(false); };
        *output = Some(publication);
        if !cx.charge_work_unit() { return Err(ValueError::invariant("STEP rollback placement lost its original work").into()); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<semio_s_spatial_kernel_semio_session::BoxSessionPublication>>(), ..Default::default() })?;
        Ok(true)
    }

    /// 📐️ Borrows the selected unbound static box only on its original Source.
    pub(crate) fn xyz(&self, cx: &semio_framework_job::StepContext<'_>) -> Result<Option<[f64; 3]>, semio_framework_value::ValueError> {
        if self.binding.as_ref().is_some_and(|binding| !binding.matches(cx)) { return Err(semio_framework_value::ValueError::invariant("STEP selection Source changed")); }
        Ok(self.xyz)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🛑 Requires the retained STEP geometry job and its original download owner.
pub fn handle(_: &ExportStepGeometry, _: &ArtifactView<'_, Iso16757Snapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<Iso16757Mutation, NoConfigMutation>, Fault> {
    Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.iso16757.step-original-required"), "STEP geometry export requires the original retained geometry job"))
}
