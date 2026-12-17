/// 🧺 Owns a frame's private Canvas producers until admission or funded retirement.
pub struct FrameCanvasRasterBatch {
    slots: [Option<semio_ui_prepared::PreparedRasterProducer>; 16],
    next: usize,
    len: usize,
    retiring: bool,
    closing: bool,
}

impl Default for FrameCanvasRasterBatch {
    fn default() -> Self { Self::new() }
}

impl FrameCanvasRasterBatch {
    pub fn new() -> Self { Self { slots: std::array::from_fn(|_| None), next: 0, len: 0, retiring: false, closing: false } }

    pub fn push(&mut self, producer: semio_ui_prepared::PreparedRasterProducer) -> Result<(), semio_ui_prepared::PreparedRasterProducer> {
        if self.retiring || self.next != 0 || self.len == self.slots.len() || self.slots[..self.len].iter().flatten().any(|entry| entry.key() == producer.key()) { return Err(producer) }
        self.slots[self.len] = Some(producer);
        self.len += 1;
        Ok(())
    }

    pub fn remaining(&self) -> usize { self.len - self.next }

    pub fn take_next(&mut self) -> Option<semio_ui_prepared::PreparedRasterProducer> {
        if self.retiring || self.next == self.len { return None }
        let producer = self.slots[self.next].take()?;
        self.next += 1;
        Some(producer)
    }

    pub fn restore_last(&mut self, producer: semio_ui_prepared::PreparedRasterProducer) -> Result<(), semio_ui_prepared::PreparedRasterProducer> {
        if self.retiring || self.next == 0 || self.slots[self.next - 1].is_some() { return Err(producer) }
        self.next -= 1;
        self.slots[self.next] = Some(producer);
        Ok(())
    }

    pub fn terminal_is_empty(&self) -> bool { self.slots.iter().all(Option::is_none) }

    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        self.retiring = true;
        if self.next == self.len { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }) }
        let slot = &mut self.slots[self.next];
        if !self.closing {
            if let Some(owner) = slot.as_mut() { owner.begin_close(); }
            self.closing = true;
        }
        let step = semio_renderer_wgpu_scene_state::close_pending_raster_producer(slot, cx)?;
        if slot.is_none() {
            self.next += 1;
            self.closing = false;
        }
        Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step })
    }
}
