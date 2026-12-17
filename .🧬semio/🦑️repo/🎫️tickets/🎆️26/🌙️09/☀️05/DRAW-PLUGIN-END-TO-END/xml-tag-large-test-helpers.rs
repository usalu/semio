#[cfg(test)]
impl XmlTagAccumulator {
    pub fn test_reserve_many(&mut self, count: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if !self.attrs.is_empty() || self.attrs.capacity() != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test vector must be empty")); }
        let capacity = count.checked_mul(std::mem::size_of::<XmlAttr>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "test extent overflow"))?;
        let copy = std::mem::size_of::<Vec<XmlAttr>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < capacity || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        self.attrs.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test reservation failed"))?;
        let actual = self.attrs.capacity() * std::mem::size_of::<XmlAttr>();
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, ..Default::default() };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test allocator exceeded grant").with_retained_progress(progress)); }
        Ok(progress)
    }

    pub fn test_push_attribute(&mut self, name: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if self.attrs.len() == self.attrs.capacity() || name.is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test attribute slot unavailable")); }
        let copy = std::mem::size_of::<XmlAttr>() + name.len();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < name.len() || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        let mut owned = String::new();
        owned.try_reserve_exact(name.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "test name reservation failed"))?;
        let capacity = owned.capacity();
        *effect.actual() = Some(capacity);
        owned.push_str(name);
        self.attrs.push(XmlAttr { name: owned, value: String::new() });
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() };
        if capacity > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "test name allocation exceeded grant").with_retained_progress(progress)); }
        Ok(progress)
    }

    pub fn test_plain_vector_ready(&self) -> bool {
        semio_framework_value::retirement::RetireOwned::retirement_ready(&self.attrs)
    }
}
