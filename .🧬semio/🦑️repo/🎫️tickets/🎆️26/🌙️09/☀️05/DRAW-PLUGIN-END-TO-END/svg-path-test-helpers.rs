#[cfg(test)]
impl SvgDocument {
    pub fn test_reserve_path_attr(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let Some(SvgNode::Element { attrs, .. }) = self.root.as_mut() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test root absent")); };
        let capacity = std::mem::size_of::<SvgAttr>();
        let copy = std::mem::size_of::<Vec<SvgAttr>>();
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < capacity || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        attrs.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test attr reserve"))?;
        let actual = attrs.capacity() * std::mem::size_of::<SvgAttr>();
        *effect.actual() = Some(actual);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, ..Default::default() };
        if actual > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test attr capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_add_path_attr(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let Some(SvgNode::Element { attrs, .. }) = self.root.as_mut() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test root absent")); };
        if attrs.len() == attrs.capacity() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test attr slot")); }
        let copy = std::mem::size_of::<SvgAttr>() + 1;
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < 1 || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        let mut name = String::new();
        name.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test attr name"))?;
        let capacity = name.capacity();
        *effect.actual() = Some(capacity);
        name.push('d');
        attrs.push(SvgAttr { name, value: SvgAttributeValue::PathData(Vec::new()) });
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() };
        if capacity > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test attr name capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_reserve_commands(&mut self, count: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let Some(SvgNode::Element { attrs, .. }) = self.root.as_mut() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test root absent")); };
        let Some(SvgAttr { value: SvgAttributeValue::PathData(commands), .. }) = attrs.first_mut() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test path absent")); };
        let capacity = count.checked_mul(std::mem::size_of::<PathCommand>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "test path extent"))?;
        let copy = std::mem::size_of::<Vec<PathCommand>>();
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < capacity || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        commands.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test path reserve"))?;
        let actual = commands.capacity() * std::mem::size_of::<PathCommand>();
        *effect.actual() = Some(actual);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, ..Default::default() };
        if actual > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test path capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_push_commands(&mut self, count: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let Some(SvgNode::Element { attrs, .. }) = self.root.as_mut() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test root absent")); };
        let Some(SvgAttr { value: SvgAttributeValue::PathData(commands), .. }) = attrs.first_mut() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test path absent")); };
        if commands.capacity().saturating_sub(commands.len()) < count { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test path capacity absent")); }
        let copy = count.checked_mul(std::mem::size_of::<PathCommand>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "test path copy"))?;
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        for _ in 0..count { commands.push(PathCommand::MoveTo { x: 0.0, y: 0.0 }); }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }

    pub fn test_plain_path_ready(&self) -> bool {
        let Some(SvgNode::Element { attrs, .. }) = self.root.as_ref() else { return false; };
        let Some(SvgAttr { value: SvgAttributeValue::PathData(commands), .. }) = attrs.first() else { return false; };
        semio_framework_value::retirement::RetireOwned::retirement_ready(commands)
    }
}
