/// 🧾 Advances one source action under the caller's original allocation marker.
pub fn advance_one_effect(&mut self, source: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> (Result<BinarySourceProgress, BinarySourceError>, RetainedCloneProgress) {
    self.last_progress = Default::default();
    self.last_work = 0;
    if let Err(error) = self.check() { return (Err(error), Default::default()) }
    if source.len() != self.source_length || source.as_ptr() as usize != self.source_identity { return (Err(invalid("Original binary source changed")), Default::default()) }
    let grant = effect.grant();
    if self.phase == "complete" || grant.maximum_items == 0 || grant.maximum_depth == 0 || self.next_copy_byte_demand() > grant.maximum_copy_bytes || self.next_capacity_byte_demand() > grant.maximum_capacity_bytes || effect.remaining_work_units().unwrap_or(0) == 0 { return (Ok(self.progress()), Default::default()) }
    let allocating = self.phase == "validate" && self.at == self.source_length && self.total_bytes != 0;
    if allocating && effect.actual().is_some() { return (Ok(self.progress()), Default::default()) }
    if !matches!(effect.performed(1), Ok(true)) { return (Err(invalid("Binary source work refused")), Default::default()) }
    let copy = self.next_copy_byte_demand();
    let before = self.binary.capacity() + self.output.capacity();
    let result = if self.work >= self.max_work { Err(invalid("Binary source work limit exceeded")) } else if self.phase == "header" { self.header_step(source) } else { self.source_step(source, effect.actual()) };
    let allocated = (self.binary.capacity() + self.output.capacity()).saturating_sub(before);
    self.last_work = 1;
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: allocated, ..Default::default() };
    self.last_progress = progress;
    if allocated > grant.maximum_capacity_bytes { let error = invalid("Binary source allocation exceeded its grant"); self.failed = Some(error.clone()); return (Err(error), progress) }
    if let Err(error) = result { self.failed = Some(error.clone()); return (Err(error), progress) }
    self.work += 1;
    (Ok(self.progress()), progress)
}
