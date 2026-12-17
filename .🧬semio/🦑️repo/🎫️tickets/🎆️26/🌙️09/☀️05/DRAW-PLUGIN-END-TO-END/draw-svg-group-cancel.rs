    /// ♻️ Moves the cancelled index stack into controlled retirement after admission.
    pub fn begin_group_retirement(&mut self, output: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<DrawGroupStack>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        if !self.cancelled || output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG group retirement requires cancelled owner and vacant slot")); }
        if self.groups.is_empty() && self.groups.capacity() == 0 { return Ok(Default::default()); }
        let copy = std::mem::size_of::<DrawGroupStack>() * 2 + std::mem::size_of::<Option<ControlledRetirement<DrawGroupStack>>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        let stack = std::mem::replace(&mut self.groups, DrawGroupStack(Vec::new()));
        *output = Some(ControlledRetirement::retain(stack));
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }
