/// 🧺 Keeps the worker allocation owner with the caller on every refusal.
pub enum BinarySourceStorageStep {
    Pending,
    Ready(RetainedCloneProgress),
    Refused(RetainedCloneProgress),
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BinarySourceDispatchIdentity(semio_framework_value::retained_clone::OriginalSourceTurnIdentity);
semio_framework_value::artifact_retire_leaf!(BinarySourceDispatchIdentity);

/// 🪪 Names the exact validated binary source requiring an empty allocation.
#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct BinarySourceStorageRequest { dispatch: BinarySourceDispatchIdentity, frame_generation: u64, source_identity: usize, source_length: usize, bytes: usize }

impl BinarySourceStorageRequest {
    pub fn required_bytes(self) -> usize { self.bytes }
}

/// 🧺 Retains a real worker-funded backing until handoff or controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct BinarySourceStorage { buffer: Vec<u8>, funded_bytes: usize, request: BinarySourceStorageRequest }

impl BinarySourceStorage {
    pub fn empty(request: BinarySourceStorageRequest) -> Self { Self { buffer: Vec::new(), funded_bytes: 0, request } }
    pub fn capacity(&self) -> usize { self.buffer.capacity() }
    pub fn backing_ptr(&self) -> *const u8 { self.buffer.as_ptr() }
}

/// 🏭 Allocates one empty source buffer under the worker's original effect.
pub fn reserve_binary_source_storage(storage: &mut BinarySourceStorage, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> BinarySourceStorageStep {
    if effect.work_source_turn() != Some(storage.request.dispatch.0) { return BinarySourceStorageStep::Pending }
    let bytes = storage.request.bytes;
    let buffer = &mut storage.buffer;
    if !buffer.is_empty() || buffer.capacity() != 0 || storage.funded_bytes != 0 || bytes == 0 { return BinarySourceStorageStep::Refused(Default::default()) }
    let grant = effect.grant();
    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_capacity_bytes < bytes || effect.remaining_work_units().unwrap_or(0) == 0 || effect.actual().is_some() { return BinarySourceStorageStep::Pending }
    if !matches!(effect.performed(1), Ok(true)) { return BinarySourceStorageStep::Refused(Default::default()) }
    *effect.actual() = Some(0);
    let allocation = buffer.try_reserve_exact(bytes);
    let actual = buffer.capacity();
    *effect.actual() = Some(actual);
    let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: actual, ..Default::default() };
    if allocation.is_err() || actual < bytes || actual > grant.maximum_capacity_bytes { return BinarySourceStorageStep::Refused(progress) }
    storage.funded_bytes = actual;
    BinarySourceStorageStep::Ready(progress)
}
