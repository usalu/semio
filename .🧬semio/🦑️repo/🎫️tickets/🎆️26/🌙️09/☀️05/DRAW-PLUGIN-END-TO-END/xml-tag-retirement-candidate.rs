/// 🧺️ Owns a cancelled tag capture and all of its partial allocations.
#[derive(semio_framework_value::RetireOwned)]
pub struct XmlTagRetirement { capture: Option<XmlTagCapture>, accumulator: Option<XmlTagAccumulator> }

impl XmlTagRetirement {
    /// 📐️ Quotes moving the original tag owners into controlled retirement.
    pub fn demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand {
            copy_bytes: std::mem::size_of::<Option<XmlTagCapture>>() + std::mem::size_of::<Option<XmlTagAccumulator>>() + std::mem::size_of::<Self>() + std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Self>>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// 🎟️ Moves the cancelled owners only after original transfer authority is admitted.
    pub fn begin(capture: &mut Option<XmlTagCapture>, accumulator: &mut Option<XmlTagAccumulator>, output: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<Self>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        use semio_framework_value::retirement::RetireOwned;
        if output.is_some() || accumulator.is_none() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag retirement owner or output invalid")); }
        if !Self::controlled_retirement_supported() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "XML tag retirement unsupported")); }
        let demand = Self::demand();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < demand.copy_bytes as u64 { return Ok(Default::default()); }
        if !effect.performed(demand.copy_bytes as u64)? { return Ok(Default::default()); }
        *output = Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(Self { capture: capture.take(), accumulator: accumulator.take() }));
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}
