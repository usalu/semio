#[cfg(test)]
impl SvgDocument {
    pub fn test_create_root(slot: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if slot.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test document slot occupied")); }
        let copy = std::mem::size_of::<SvgDocument>() + std::mem::size_of::<SvgNode>() + 3;
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < 3 || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        let mut name = String::new();
        name.try_reserve_exact(3).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test root name"))?;
        let capacity = name.capacity();
        *effect.actual() = Some(capacity);
        name.push_str("svg");
        *slot = Some(Self { root: Some(SvgNode::Element { name, attrs: Vec::new(), children: Vec::new() }), ..Default::default() });
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() };
        if capacity > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test root capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_reserve_children(&mut self, count: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let Some(SvgNode::Element { children, .. }) = self.root.as_mut() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test root absent")); };
        if children.capacity() != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test children already reserved")); }
        let capacity = count.checked_mul(std::mem::size_of::<SvgNode>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "test extent"))?;
        let copy = std::mem::size_of::<Vec<SvgNode>>();
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < capacity || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        children.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test children reservation"))?;
        let actual = children.capacity() * std::mem::size_of::<SvgNode>();
        *effect.actual() = Some(actual);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, ..Default::default() };
        if actual > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test children capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_push_child(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let Some(SvgNode::Element { children, .. }) = self.root.as_mut() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test root absent")); };
        if children.len() == children.capacity() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test child slot absent")); }
        let copy = std::mem::size_of::<SvgNode>() + 1;
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < 1 || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        let mut name = String::new();
        name.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test child name"))?;
        let capacity = name.capacity();
        *effect.actual() = Some(capacity);
        name.push('g');
        children.push(SvgNode::Element { name, attrs: Vec::new(), children: Vec::new() });
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() };
        if capacity > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test child capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_plain_children_ready(&self) -> bool {
        let Some(SvgNode::Element { children, .. }) = self.root.as_ref() else { return false; };
        semio_framework_value::retirement::RetireOwned::retirement_ready(children)
    }
}
