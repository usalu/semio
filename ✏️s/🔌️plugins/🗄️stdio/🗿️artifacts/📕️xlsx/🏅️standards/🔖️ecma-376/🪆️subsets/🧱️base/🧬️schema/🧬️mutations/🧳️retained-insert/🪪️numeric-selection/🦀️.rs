//! 🪪️ Same-original numeric insertion selection independent of its mutation enum.

use super::{ScalarAddressBinding, ScalarNumericDecision, ScalarNumericStage, ScalarVacancyProof, xlsx_inferences::cell_address::XlsxCellVacancyAddress, xlsx_model::snapshot::XlsxCellValue};
use semio_framework_value::{RetainedCloneProgress, ValueError, retained_clone::RetainedCloneRef};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🧵️ Supplies the exact authored fields only for a numeric insertion without an exact node.
/// Implementations must inspect a fixed variant and return borrowed fields in constant work.
pub trait ScalarNumericMutationSource {
    fn scalar_numeric_fields(&self) -> Option<(&XlsxCellVacancyAddress, &XlsxCellValue, &Option<XmlNode>)>;
}

/// 🪪️ Original mutation and its three exact issued projections for an authored numeric insert.
#[derive(Clone, Copy)]
pub struct ScalarInsertSelection {
    mutation: (u64, usize, usize, usize),
    address: (u64, usize, usize, usize),
    value: (u64, usize, usize, usize),
    node: (u64, usize, usize, usize),
}

impl ScalarInsertSelection {
    /// 📏️ Quotes the fixed authored-variant and original projection identity checks.
    pub fn receive_demand() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>() + 2 * (std::mem::size_of::<RetainedCloneRef<'_, XlsxCellVacancyAddress>>() + std::mem::size_of::<RetainedCloneRef<'_, XlsxCellValue>>() + std::mem::size_of::<RetainedCloneRef<'_, Option<XmlNode>>>()), depth: 1, ..Default::default() } }
    /// 🪪️ Binds only `InsertCell` with `node: None` and the original numeric value.
    pub fn receive<M: ScalarNumericMutationSource>(source: RetainedCloneRef<'_, M>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, retained_clone::retained_clone_grant_admits};
        if output.is_some() { return Err(ValueError::invariant("scalar insertion selection slot is occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 32 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(32)? { return Err(ValueError::invariant("scalar insertion selection exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if source.get().scalar_numeric_fields().is_none() { return Err(ValueError::invariant("scalar insertion is not an authored numeric value").with_retained_progress(receipt)); }
        let address = source.project(0, |mutation| mutation.scalar_numeric_fields().expect("checked insertion").0);
        let value = source.project(1, |mutation| mutation.scalar_numeric_fields().expect("checked insertion").1);
        let node = source.project(2, |mutation| mutation.scalar_numeric_fields().expect("checked insertion").2);
        *output = Some(Self { mutation: source.reference_identity(), address: address.reference_identity(), value: value.reference_identity(), node: node.reference_identity() });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    /// 📏️ Quotes the fixed authorized field-reference handoff.
    pub fn sources_demand() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<ScalarOriginalInputs<'_>>(), depth: 1, ..Default::default() } }

    /// 📤️ Reborrows only the three fields bound to this exact original numeric insertion.
    pub fn sources<'a, M: ScalarNumericMutationSource>(&self, source: RetainedCloneRef<'a, M>, address: RetainedCloneRef<'a, XlsxCellVacancyAddress>, value: RetainedCloneRef<'a, XlsxCellValue>, node: RetainedCloneRef<'a, Option<XmlNode>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<ScalarOriginalInputs<'a>>, ValueError> {
        use semio_framework_value::{RetainedCloneProgress, retained_clone::retained_clone_grant_admits};
        let demand = Self::sources_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 8 { return Ok(None); }
        if !effect.performed(8)? { return Err(ValueError::invariant("scalar original source handoff exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if !self.matches(source, address, value, node) { return Err(ValueError::invariant("scalar original source projection changed").with_retained_progress(receipt)); }
        Ok(Some(ScalarOriginalInputs { address, value, node, receipt }))
    }

    /// 📏️ Quotes the original-selection gate and numeric decision custody transfer.
    pub fn decision_demand() -> semio_framework_value::RetirementDemand {
        let mut demand = super::ScalarNumericDecision::receive_demand();
        demand.copy_bytes += 4 * std::mem::size_of::<(u64, usize, usize, usize)>(); demand
    }

    /// 📥️ Starts the ordered numeric decision only for the exact originally selected mutation fields.
    pub fn start_decision<'a, M: ScalarNumericMutationSource>(&self, source: RetainedCloneRef<'a, M>, inputs: &ScalarOriginalInputs<'a>, proof: &super::ScalarVacancyProof, binding: super::ScalarAddressBinding, root: RetainedCloneRef<'a, XmlNode>, stage: &mut Option<super::ScalarNumericStage>, path: &mut Option<String>, output: &mut Option<super::ScalarNumericDecision>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, retained_clone::retained_clone_grant_admits};
        let demand = Self::decision_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 16 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(8)? { return Err(ValueError::invariant("numeric selection gate exceeded Work")); }
        let copied = 4 * std::mem::size_of::<(u64, usize, usize, usize)>();
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() };
        if !self.matches(source, inputs.address, inputs.value, inputs.node) { return Err(ValueError::invariant("numeric decision mutation source changed").with_retained_progress(receipt)); }
        let step = super::ScalarNumericDecision::receive(proof, binding, root, inputs.address, inputs.value, stage, path, output, effect).map_err(|error| { let mut progress = error.retained_progress(); progress.copied_bytes = progress.copied_bytes.saturating_add(copied); error.with_retained_progress(progress) })?;
        let mut progress = step.progress(); progress.copied_bytes += copied;
        Ok(if matches!(step, RetainedCloneStep::Complete(_)) { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }

    /// 📏️ Quotes the fixed original-field projection and authorized handoff.
    pub fn project_sources_demand() -> semio_framework_value::RetirementDemand {
        let mut demand = Self::sources_demand();
        demand.copy_bytes += 2 * (std::mem::size_of::<RetainedCloneRef<'_, XlsxCellVacancyAddress>>() + std::mem::size_of::<RetainedCloneRef<'_, XlsxCellValue>>() + std::mem::size_of::<RetainedCloneRef<'_, Option<XmlNode>>>()); demand
    }

    /// 📤️ Reprojects the exact selected mutation fields under one paid, allocation-free turn.
    pub fn project_sources<'a, M: ScalarNumericMutationSource>(&self, source: RetainedCloneRef<'a, M>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<ScalarOriginalInputs<'a>>, ValueError> {
        use semio_framework_value::{RetainedCloneProgress, retained_clone::retained_clone_grant_admits};
        let demand = Self::project_sources_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 32 { return Ok(None); }
        if !effect.performed(32)? { return Err(ValueError::invariant("scalar original reprojection exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if self.mutation != source.reference_identity() || source.get().scalar_numeric_fields().is_none() { return Err(ValueError::invariant("scalar original mutation source changed").with_retained_progress(receipt)); }
        let address = source.project(0, |mutation| mutation.scalar_numeric_fields().expect("checked insertion").0);
        let value = source.project(1, |mutation| mutation.scalar_numeric_fields().expect("checked insertion").1);
        let node = source.project(2, |mutation| mutation.scalar_numeric_fields().expect("checked insertion").2);
        if !self.matches(source, address, value, node) { return Err(ValueError::invariant("scalar original field projection changed").with_retained_progress(receipt)); }
        Ok(Some(ScalarOriginalInputs { address, value, node, receipt }))
    }

    /// 🔐️ Checks the original mutation and all three exact field projections without inspecting payload bytes.
    pub fn matches<M: ScalarNumericMutationSource>(&self, source: RetainedCloneRef<'_, M>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>, node: RetainedCloneRef<'_, Option<XmlNode>>) -> bool {
        self.mutation == source.reference_identity() && self.address == address.reference_identity() && self.value == value.reference_identity() && self.node == node.reference_identity()
    }
}

/// 🧵️ Same-original field references and the paid metadata receipt for their handoff.
pub struct ScalarOriginalInputs<'a> {
    pub address: RetainedCloneRef<'a, XlsxCellVacancyAddress>,
    pub value: RetainedCloneRef<'a, XlsxCellValue>,
    pub node: RetainedCloneRef<'a, Option<XmlNode>>,
    pub receipt: RetainedCloneProgress,
}
