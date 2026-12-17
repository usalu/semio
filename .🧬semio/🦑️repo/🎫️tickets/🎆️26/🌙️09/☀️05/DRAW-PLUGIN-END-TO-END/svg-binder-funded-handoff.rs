    /// 📐️ Quotes the inline owner movement for one binder retirement handoff.
    pub fn binding_retirement_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand {
            copy_bytes: std::mem::size_of::<Option<SvgTreeBinding>>()
                + std::mem::size_of::<SvgBindingRetirement>()
                + std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<SvgBindingRetirement>>>(),
            depth: 1,
            ..Default::default()
        }
    }
    /// 🧺️ Transfers the terminal binder to caller-owned funded retirement.
    pub fn begin_binding_retirement(
        &mut self,
        output: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<SvgBindingRetirement>>,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError,ValueRefusalKind};
        use semio_framework_value::retirement::RetireOwned;
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG binder retirement slot occupied")); }
        let Some(binding)=self.binding.as_ref() else { return Ok(Default::default()); };
        if !self.cancelled && self.failure.is_none() && !binding.output_taken() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG binder is still active")); }
        if !SvgBindingRetirement::controlled_retirement_supported() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SVG binder retirement unsupported")); }
        let demand=Self::binding_retirement_demand();let grant=effect.grant();
        if grant.maximum_items==0 || grant.maximum_copy_bytes<demand.copy_bytes || grant.maximum_depth<demand.depth || effect.maximum_work_units()==0 { return Ok(Default::default()); }
        if !effect.performed(1)? { return Ok(Default::default()); }
        let binder=self.binding.take().expect("checked binder remains owned");
        *output=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(binder.into_retirement()));
        Ok(semio_framework_value::RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
