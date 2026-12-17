/// 🧺 Owns fully prepared producers until one queue transfer or incremental retirement.
pub struct PendingRasterBatch {
    slots: [Option<PreparedRasterProducer>; RASTER_UPLOADS_PER_SURFACE_CAPACITY],
    len: usize,
    closing: bool,
    retiring: bool,
}

impl Default for PendingRasterBatch {
    fn default() -> Self { Self::new() }
}

impl PendingRasterBatch {
    pub fn new() -> Self {
        Self { slots: std::array::from_fn(|_| None), len: 0, closing: false, retiring: false }
    }

    pub fn len(&self) -> usize { self.len }

    pub fn push(&mut self, producer: PreparedRasterProducer) -> Result<(), PreparedRasterProducer> {
        if self.retiring || self.len == self.slots.len() || self.slots[..self.len].iter().flatten().any(|entry| entry.key() == producer.key()) {
            return Err(producer);
        }
        self.slots[self.len] = Some(producer);
        self.len += 1;
        Ok(())
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.retiring = true;
        if self.len == 0 { return Ok(true) }
        let slot = &mut self.slots[self.len - 1];
        if !self.closing {
            if let Some(producer) = slot.as_mut() { producer.begin_close(); }
            self.closing = true;
        }
        if matches!(close_pending_raster_producer(slot, cx)?, InteractiveJobCloseStep::Complete { .. }) {
            self.len -= 1;
            self.closing = false;
        }
        Ok(self.len == 0)
    }
}

/// 🔑 Identifies one reservation on one particular surface queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingRasterBatchToken {
    epoch: u64,
    count: u8,
}

static NEXT_RASTER_BATCH_TOKEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl PendingRasterQueue {
    pub fn reserve_batch(&mut self, count: usize) -> Option<PendingRasterBatchToken> {
        if count == 0 || count > RASTER_UPLOADS_PER_SURFACE_CAPACITY || self.batch_reservation.is_some() || self.len().checked_add(count)? > RASTER_UPLOADS_PER_SURFACE_CAPACITY {
            return None;
        }
        let mut epoch = NEXT_RASTER_BATCH_TOKEN.load(std::sync::atomic::Ordering::Relaxed);
        loop {
            let next = epoch.checked_add(1)?;
            match NEXT_RASTER_BATCH_TOKEN.compare_exchange_weak(epoch, next, std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed) {
                Ok(_) => break,
                Err(actual) => epoch = actual,
            }
        }
        let token = PendingRasterBatchToken { epoch, count: count as u8 };
        self.batch_reservation = Some(token);
        Some(token)
    }

    pub fn cancel_batch(&mut self, token: PendingRasterBatchToken) -> bool {
        if self.batch_reservation != Some(token) { return false }
        self.batch_reservation = None;
        true
    }

    pub fn can_commit_batch(&self, token: PendingRasterBatchToken, batch: &PendingRasterBatch) -> bool {
        let count = usize::from(token.count);
        self.batch_reservation == Some(token)
            && !batch.retiring
            && batch.len == count
            && self.len().checked_add(count).is_some_and(|len| len <= RASTER_UPLOADS_PER_SURFACE_CAPACITY)
            && batch.slots[..count].iter().all(Option::is_some)
            && batch.slots[count..].iter().all(Option::is_none)
            && (0..count).all(|offset| self.slots[(usize::from(self.head) + self.len() + offset) % RASTER_UPLOADS_PER_SURFACE_CAPACITY].is_none())
    }

    pub fn commit_batch(&mut self, token: PendingRasterBatchToken, batch: &mut PendingRasterBatch) -> bool {
        if !self.can_commit_batch(token, batch) { return false }
        let count = batch.len;
        for offset in 0..count {
            let index = (usize::from(self.head) + self.len() + offset) % RASTER_UPLOADS_PER_SURFACE_CAPACITY;
            self.epochs[index] = self.epochs[index].wrapping_add(1).max(1);
            self.slots[index] = batch.slots[offset].take();
        }
        self.len += count as u8;
        batch.len = 0;
        self.batch_reservation = None;
        true
    }
}
