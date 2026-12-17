    /// 📐️ Quotes movement of the input and optional unpublished output into retirement.
    pub fn retirement_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand {
            copy_bytes: std::mem::size_of::<Option<Self>>()
                + std::mem::size_of::<Option<SvgDocument>>()
                + std::mem::size_of::<SvgInputRetirement>()
                + std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<SvgInputRetirement>>>(),
            depth: 1,
            ..Default::default()
        }
    }
    /// 🧺️ Transfers the terminal original input and optional unpublished output into funded retirement.
    pub fn begin_retirement(
        input: &mut Option<Self>,
        output: &mut Option<SvgDocument>,
        retirement: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<SvgInputRetirement>>,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError,ValueRefusalKind};
        use semio_framework_value::retirement::RetireOwned;
        if retirement.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG input retirement slot occupied")); }
        let Some(owner)=input.as_ref() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG input owner is absent")); };
        if !owner.cancelled && owner.failure.is_none() && !(owner.taken && owner.binding.as_ref().is_none_or(SvgTreeBinding::output_taken)) {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG input is still active"));
        }
        if !SvgInputRetirement::controlled_retirement_supported() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SVG input retirement unsupported")); }
        let demand=Self::retirement_demand();let grant=effect.grant();
        if grant.maximum_items==0 || grant.maximum_copy_bytes<demand.copy_bytes || grant.maximum_depth<demand.depth || effect.remaining_work_units()? < demand.copy_bytes as u64 { return Ok(Default::default()); }
        if !effect.performed(demand.copy_bytes as u64)? { return Ok(Default::default()); }
        let SvgXmlInput{cursor,tag_capture,tag_accumulator,pending,binding,cancelled:_,taken:_,failure}=input.take().expect("checked SVG input remains owned");
        let value=SvgInputRetirement{cursor,tag_capture,tag_accumulator,pending,binding:binding.map(SvgTreeBinding::into_retirement),output:output.take(),failure};
        *retirement=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(value));
        Ok(semio_framework_value::RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
