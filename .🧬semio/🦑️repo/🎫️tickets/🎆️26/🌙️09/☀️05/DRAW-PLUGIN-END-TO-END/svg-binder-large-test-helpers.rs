#[cfg(test)]
impl SvgTreeBinding {
    pub fn test_create_frame(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if !self.stack.is_empty() || self.stack.capacity() != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test frame already present")); }
        let capacity = std::mem::size_of::<Element>();
        let copy = std::mem::size_of::<Vec<Element>>() + std::mem::size_of::<Element>();
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < capacity || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        self.stack.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test frame reserve"))?;
        let actual = self.stack.capacity() * std::mem::size_of::<Element>();
        *effect.actual() = Some(actual);
        self.stack.push(Element { name: String::new(), attrs: VecDeque::new(), bound_attrs: Vec::new(), children: VecDeque::new(), bound_children: Vec::new() });
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, ..Default::default() };
        if actual > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test frame capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_reserve_frame(&mut self, kind: u8, count: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let frame = self.stack.last_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "test frame absent"))?;
        let unit = match kind { 0 => std::mem::size_of::<XmlAttr>(), 1 => std::mem::size_of::<SvgAttr>(), 2 => std::mem::size_of::<XmlNode>(), 3 => std::mem::size_of::<SvgNode>(), _ => return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test vector kind")) };
        let capacity = count.checked_mul(unit).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "test extent"))?;
        let copy = 2 * std::mem::size_of::<Vec<usize>>();
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < capacity || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        let actual = match kind {
            0 => { frame.attrs.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test attrs reserve"))?; frame.attrs.capacity() * unit },
            1 => { frame.bound_attrs.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test bound attrs reserve"))?; frame.bound_attrs.capacity() * unit },
            2 => { frame.children.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test children reserve"))?; frame.children.capacity() * unit },
            _ => { frame.bound_children.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test bound children reserve"))?; frame.bound_children.capacity() * unit },
        };
        *effect.actual() = Some(actual);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, ..Default::default() };
        if actual > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test frame vector capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_push_frame(&mut self, kind: u8, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let frame = self.stack.last_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "test frame absent"))?;
        let available = match kind { 0 => frame.attrs.len() < frame.attrs.capacity(), 1 => frame.bound_attrs.len() < frame.bound_attrs.capacity(), 2 => frame.children.len() < frame.children.capacity(), 3 => frame.bound_children.len() < frame.bound_children.capacity(), _ => false };
        if !available { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test frame slot absent")); }
        let copy = std::mem::size_of::<SvgNode>().max(std::mem::size_of::<XmlNode>()).max(std::mem::size_of::<SvgAttr>()).max(std::mem::size_of::<XmlAttr>()) + 1;
        let g = effect.grant();
        if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_capacity_bytes < 1 || g.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        let mut name = String::new();
        name.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test element name"))?;
        let capacity = name.capacity();
        *effect.actual() = Some(capacity);
        name.push(if kind < 2 { 'a' } else { 'g' });
        match kind {
            0 => frame.attrs.push_back(XmlAttr { name, value: String::new() }),
            1 => frame.bound_attrs.push(SvgAttr { name, value: SvgAttributeValue::Number(1.0) }),
            2 => frame.children.push_back(XmlNode::Element { name, attrs: Vec::new(), children: Vec::new() }),
            _ => frame.bound_children.push(SvgNode::Element { name, attrs: Vec::new(), children: Vec::new() }),
        }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() };
        if capacity > g.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test name capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    pub fn test_plain_frame_ready(&self) -> bool {
        use semio_framework_value::retirement::RetireOwned;
        let frame = self.stack.last().unwrap();
        frame.attrs.retirement_ready() && frame.bound_attrs.retirement_ready() && frame.children.retirement_ready() && frame.bound_children.retirement_ready()
    }
}
