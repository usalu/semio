/// 🚦 Keeps the original key when the raster credit ledger is busy.
pub enum PreparedRasterReserveStep {
    Ready(PreparedRasterReservation),
    Pending(String),
    Rejected(PreparedRasterRejected),
}

/// 🚦 Keeps the original reservation when a credit resize is busy.
pub enum PreparedRasterClaimStep {
    Ready(PreparedRasterReservation),
    Pending(PreparedRasterReservation),
    Rejected(PreparedRasterRejected),
}

impl PreparedRasterReservation {
    pub fn try_reserve_source_step(key: String, source_bytes: usize) -> PreparedRasterReserveStep {
        let reject = |fault, key| PreparedRasterRejected { fault, content: false, key, source: Vec::new(), retained_source: Vec::new(), credit: None, source_released: false, retained_source_released: false, key_released: false };
        if key.len() > PREPARED_RASTER_KEY_BYTES { return PreparedRasterReserveStep::Rejected(reject("raster producer exceeded fixed key credits", key)) }
        let Some(key_bytes) = key.capacity().checked_mul(2) else { return PreparedRasterReserveStep::Rejected(reject("raster producer key credits overflowed", key)) };
        let Some(source_peak_bytes) = source_bytes.checked_mul(2) else { return PreparedRasterReserveStep::Rejected(reject("raster producer source credits overflowed", key)) };
        let Some(bytes) = source_peak_bytes.checked_add(key_bytes) else { return PreparedRasterReserveStep::Rejected(reject("raster producer source credits overflowed", key)) };
        if source_bytes > PREPARED_RASTER_ITEM_BYTES { return PreparedRasterReserveStep::Rejected(reject("raster producer source exceeded fixed credits", key).into_content_refusal()) }
        let mut ledger = match PREPARED_RASTER_LEDGER.try_lock() {
            Ok(ledger) => ledger,
            Err(std::sync::TryLockError::WouldBlock) => return PreparedRasterReserveStep::Pending(key),
            Err(std::sync::TryLockError::Poisoned(_)) => return PreparedRasterReserveStep::Rejected(reject("raster producer credit ledger poisoned", key)),
        };
        let Some(credit) = ledger.reserve(1, bytes) else { return PreparedRasterReserveStep::Rejected(reject("raster producer process credits exhausted", key)) };
        PreparedRasterReserveStep::Ready(Self { key, credit: Some(credit), claim: None, source_bytes, source_peak_bytes })
    }

    pub fn try_claim_step(mut self, width: u32, height: u32) -> PreparedRasterClaimStep {
        let Some(row_bytes) = usize::try_from(width).ok().and_then(|value| value.checked_mul(4)) else { return PreparedRasterClaimStep::Rejected(self.reject("raster row byte credits overflowed", Vec::new())) };
        let Some(byte_len) = row_bytes.checked_mul(usize::try_from(height).unwrap_or(usize::MAX)) else { return PreparedRasterClaimStep::Rejected(self.reject("raster byte credits overflowed", Vec::new())) };
        if width == 0 || height == 0 || row_bytes > PREPARED_RASTER_PAGE_BYTES || byte_len > PREPARED_RASTER_ITEM_BYTES { return PreparedRasterClaimStep::Rejected(self.reject("raster producer exceeded fixed item or byte credits", Vec::new())) }
        let rows_per_page = (PREPARED_RASTER_PAGE_BYTES / row_bytes).max(1);
        let page_capacity = usize::try_from(height).unwrap_or(usize::MAX).div_ceil(rows_per_page);
        let Some(items) = page_capacity.checked_add(8) else { return PreparedRasterClaimStep::Rejected(self.reject("raster producer item credits overflowed", Vec::new())) };
        let Some(key_bytes) = self.key.capacity().checked_mul(2) else { return PreparedRasterClaimStep::Rejected(self.reject("raster producer key credits overflowed", Vec::new())) };
        let Some(page_slot_bytes) = page_capacity.checked_mul(size_of::<PreparedRasterPage>()) else { return PreparedRasterClaimStep::Rejected(self.reject("raster producer page slot credits overflowed", Vec::new())) };
        let Some(bytes) = self.source_peak_bytes.checked_add(byte_len).and_then(|value| value.checked_add(key_bytes)).and_then(|value| value.checked_add(page_slot_bytes)) else { return PreparedRasterClaimStep::Rejected(self.reject("raster producer aggregate bytes overflowed", Vec::new())) };
        let mut ledger = match PREPARED_RASTER_LEDGER.try_lock() {
            Ok(ledger) => ledger,
            Err(std::sync::TryLockError::WouldBlock) => return PreparedRasterClaimStep::Pending(self),
            Err(std::sync::TryLockError::Poisoned(_)) => return PreparedRasterClaimStep::Rejected(self.reject("raster producer credit ledger poisoned", Vec::new())),
        };
        let resized = self.credit.as_mut().is_some_and(|credit| ledger.resize(credit, items, bytes));
        if !resized { return PreparedRasterClaimStep::Rejected(self.reject("raster producer exact credit resize failed", Vec::new())) }
        self.claim = Some(PreparedRasterClaim { width, height, byte_len, rows_per_page, page_capacity });
        PreparedRasterClaimStep::Ready(self)
    }
}
