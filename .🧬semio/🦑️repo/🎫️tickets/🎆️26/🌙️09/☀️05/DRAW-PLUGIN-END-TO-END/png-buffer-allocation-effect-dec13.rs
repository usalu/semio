fn allocation_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<usize, PngDecodeError> {
    let target = match self.allocation_at { 0 if self.paged_output.is_some() => 0, 0 => self.total_pixels * 4, 1 | 2 => self.stride, _ => { self.phase = "inflating"; self.allocation_at += 1; return Ok(0) } };
    if target == 0 { self.allocation_at += 1; return Ok(0) }
    if effect.actual().is_some() { return Err(PngDecodeError::WorkLimit) }
    if !matches!(effect.performed(1), Ok(true)) { return Err(PngDecodeError::WorkLimit) }
    let bytes = match self.allocation_at { 0 => &mut self.output.pixels, 1 => &mut self.current, _ => &mut self.previous };
    if bytes.capacity() != 0 { return Err(invalid("PNG allocation target already owns backing")) }
    *effect.actual() = Some(0);
    let result = bytes.try_reserve_exact(target);
    let actual = bytes.capacity();
    *effect.actual() = Some(actual);
    if result.is_err() { return Err(PngDecodeError::AllocationFailed) }
    if actual > effect.grant().maximum_capacity_bytes { self.partial_allocated = actual; return Err(PngDecodeError::AllocationFailed) }
    self.allocation_at += 1;
    Ok(actual)
}
