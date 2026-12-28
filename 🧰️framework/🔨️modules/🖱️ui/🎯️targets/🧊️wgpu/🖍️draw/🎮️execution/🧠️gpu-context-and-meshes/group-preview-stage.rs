//! 🧩️ Bounded, inactive custody for independently staged members of one preview gesture.

use super::PreviewStage;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_ui_prepared::{PreparedMeshPreviewAcknowledger, PreparedMeshPreviewIdentity, PreparedMeshPreviewStatus};

/// 📦️ A paid stable shell that has not yet received any stage fields.
#[must_use]
pub(super) struct EmptyPreviewStageShell { pointer: Option<std::ptr::NonNull<std::mem::MaybeUninit<PreviewStage>>>, candidates: usize, header: u8 }

impl EmptyPreviewStageShell {
    pub(super) fn reserve(effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let layout = std::alloc::Layout::new::<PreviewStage>();
        let copy = std::mem::size_of::<Self>();
        let demand = RetirementDemand { copy_bytes: copy, capacity_bytes: layout.size(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok(None); }
        if effect.actual().is_some() { return Err(ValueError::invariant("preview shell allocation marker occupied")); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview shell allocation exceeded original work")); }
        *effect.actual() = Some(0);
        let raw = unsafe { std::alloc::alloc(layout) }.cast::<std::mem::MaybeUninit<PreviewStage>>();
        let Some(pointer) = std::ptr::NonNull::new(raw) else { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "preview shell allocation failed")); };
        *effect.actual() = Some(layout.size());
        Ok(Some((Self { pointer: Some(pointer), candidates: 0, header: 0 }, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: layout.size(), ..Default::default() })))
    }

    /// 🧱️ Initializes one empty candidate slot without constructing or moving the whole stage.
    pub(super) fn initialize_candidate_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        type Candidate = Option<(super::RasterTextureWitness, u32, bool, semio_ui_prepared::PreparedMeshPreviewPage)>;
        let Some(pointer) = self.pointer else { return Err(ValueError::invariant("preview stage shell is closed")); };
        if self.candidates == semio_ui_prepared::PreparedMeshPreviewPage::MAX_BATCH_PAGES { return Ok(Some(RetainedCloneProgress::default())); }
        let copy = std::mem::size_of::<Candidate>();
        let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview shell initialization exceeded original work")); }
        let stage = pointer.as_ptr().cast::<PreviewStage>();
        unsafe { std::ptr::addr_of_mut!((*stage).candidates).cast::<Candidate>().add(self.candidates).write(None); }
        self.candidates += 1;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    /// 🧱️ Initializes one remaining empty field after all candidate slots have been initialized.
    pub(super) fn initialize_header_step(&mut self, identity: &PreparedMeshPreviewIdentity, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let Some(pointer) = self.pointer else { return Err(ValueError::invariant("preview stage shell is closed")); };
        if self.candidates != semio_ui_prepared::PreparedMeshPreviewPage::MAX_BATCH_PAGES { return Err(ValueError::invariant("preview candidate slots are incomplete")); }
        if self.header == 13 { return Ok(Some(RetainedCloneProgress::default())); }
        let copy = match self.header {
            0 => std::mem::size_of::<PreparedMeshPreviewIdentity>(),
            1 => std::mem::size_of::<Option<super::PreviewMeshGpu>>(),
            2 => std::mem::size_of::<semio_ui_prepared::PreparedMeshPreviewSequence>(),
            3 | 4 | 7 => std::mem::size_of::<usize>(),
            5 => std::mem::size_of::<u64>(),
            6 => std::mem::size_of::<Option<PreparedMeshPreviewAcknowledger>>(),
            8 | 9 | 10 => std::mem::size_of::<Option<super::RasterTextureWitness>>(),
            11 => std::mem::size_of::<Option<super::gpu_device::Submission>>(),
            12 => std::mem::size_of::<bool>(),
            _ => return Err(ValueError::invariant("preview shell header cursor is invalid")),
        };
        let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview shell header exceeded original work")); }
        let stage = pointer.as_ptr().cast::<PreviewStage>();
        unsafe { match self.header {
            0 => std::ptr::addr_of_mut!((*stage).identity).write(*identity),
            1 => std::ptr::addr_of_mut!((*stage).mesh).write(None),
            2 => std::ptr::addr_of_mut!((*stage).sequence).write(Default::default()),
            3 => std::ptr::addr_of_mut!((*stage).candidate_len).write(0),
            4 => std::ptr::addr_of_mut!((*stage).patch).write(0),
            5 => std::ptr::addr_of_mut!((*stage).bytes).write(0),
            6 => std::ptr::addr_of_mut!((*stage).handle).write(None),
            7 => std::ptr::addr_of_mut!((*stage).accepted).write(0),
            8 => std::ptr::addr_of_mut!((*stage).last_used).write(None),
            9 => std::ptr::addr_of_mut!((*stage).drawn).write(None),
            10 => std::ptr::addr_of_mut!((*stage).protected).write(None),
            11 => std::ptr::addr_of_mut!((*stage).retirement_fence).write(None),
            12 => std::ptr::addr_of_mut!((*stage).fence_closed).write(false),
            _ => unreachable!(),
        } }
        self.header += 1;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    pub(super) fn initialized(&self) -> bool { self.pointer.is_some() && self.header == 13 }

    pub(super) fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let Some(pointer) = self.pointer else { return Ok(Some(RetainedCloneProgress::default())); };
        let layout = std::alloc::Layout::new::<PreviewStage>();
        let copy = std::mem::size_of::<Self>();
        let demand = RetirementDemand { copy_bytes: copy, release_bytes: layout.size(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview shell close exceeded original work")); }
        self.pointer = None;
        if self.header == 13 { unsafe { std::ptr::drop_in_place(pointer.as_ptr().cast::<PreviewStage>()); } }
        unsafe { std::alloc::dealloc(pointer.as_ptr().cast::<u8>(), layout); }
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, released_bytes: layout.size(), ..Default::default() }))
    }
}

impl Drop for EmptyPreviewStageShell {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.pointer.is_none(), "preview stage shell must be released under its original effect"); }
}

/// 🪪️ A physical target and sample bound to the exact prepared alias and original source.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct GroupPreviewStageKey {
    instance: [u8; 256],
    instance_len: u16,
    gesture: u64,
    sample: u64,
    identity: PreparedMeshPreviewIdentity,
}

impl GroupPreviewStageKey {
    pub(super) fn new(instance: &str, gesture: u64, sample: u64, identity: PreparedMeshPreviewIdentity) -> Option<Self> {
        if instance.is_empty() || instance.len() > 256 { return None; }
        let mut key = Self { instance: [0; 256], instance_len: instance.len() as u16, gesture, sample, identity };
        key.instance[..instance.len()].copy_from_slice(instance.as_bytes());
        Some(key)
    }
}

struct Entry { key: GroupPreviewStageKey, stage: PreviewStage }

/// 🚫️ Semantic refusal never consumes the stage or its receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroupPreviewStageRefusal { Receipt, Occupied, Duplicate, AliasConflict, Capacity }

/// 🤝️ An admission either transfers both owners or returns them intact.
#[must_use]
pub(super) enum GroupPreviewStageAdmission {
    Admitted(RetainedCloneProgress),
    Blocked { stage: PreviewStage, receipt: PreparedMeshPreviewAcknowledger },
    Refused { reason: GroupPreviewStageRefusal, stage: PreviewStage, receipt: PreparedMeshPreviewAcknowledger },
}

/// ⚠️ Original effect failures return both funded owners to the caller.
#[must_use]
pub(super) struct GroupPreviewStageFailure { pub error: ValueError, pub stage: PreviewStage, pub receipt: PreparedMeshPreviewAcknowledger }

/// 📤️ An extraction distinguishes an absent owner from grant denial.
#[must_use]
pub(super) enum GroupPreviewStageTake { Absent, Blocked, Taken { stage: PreviewStage, progress: RetainedCloneProgress } }

/// 🧺️ Inline bounded stage custody; callers must empty it through paid extraction before closing it.
#[must_use]
pub(super) struct GroupPreviewStageRoster<const N: usize> { entries: [Option<Entry>; N] }

impl<const N: usize> GroupPreviewStageRoster<N> {
    pub(super) const MAX_MEMBERS: usize = 8;
    pub(super) fn new() -> Option<Self> {
        if N == 0 || N > Self::MAX_MEMBERS { return None; }
        Some(Self { entries: std::array::from_fn(|_| None) })
    }
    pub(super) fn is_empty(&self) -> bool { self.entries.iter().all(Option::is_none) }
    pub(super) fn get(&self, key: &GroupPreviewStageKey) -> Option<&PreviewStage> { self.entries.iter().flatten().find(|entry| entry.key == *key).map(|entry| &entry.stage) }

    pub(super) fn admit(&mut self, key: GroupPreviewStageKey, mut stage: PreviewStage, receipt: PreparedMeshPreviewAcknowledger, effect: &mut RetainedAllocationEffect<'_>) -> Result<GroupPreviewStageAdmission, GroupPreviewStageFailure> {
        let bytes = std::mem::size_of::<Entry>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        match effect.funds(demand, 1) {
            Ok(false) => return Ok(GroupPreviewStageAdmission::Blocked { stage, receipt }),
            Err(error) => return Err(GroupPreviewStageFailure { error, stage, receipt }),
            Ok(true) => (),
        }
        match effect.performed(1) {
            Ok(true) => (),
            Ok(false) => return Err(GroupPreviewStageFailure { error: ValueError::literal(ValueRefusalKind::WorkLimit, "group preview stage work refused"), stage, receipt }),
            Err(error) => return Err(GroupPreviewStageFailure { error, stage, receipt }),
        }
        let refusal = if stage.identity != key.identity || receipt.identity() != Some(key.identity) || receipt.is_cancelled() || matches!(receipt.status(), PreparedMeshPreviewStatus::Invalid { .. }) { Some(GroupPreviewStageRefusal::Receipt) }
        else if stage.handle.is_some() { Some(GroupPreviewStageRefusal::Occupied) }
        else if self.entries.iter().flatten().any(|entry| entry.key.instance == key.instance && entry.key.instance_len == key.instance_len && entry.key.gesture == key.gesture && entry.key.sample == key.sample) { Some(GroupPreviewStageRefusal::Duplicate) }
        else if self.entries.iter().flatten().any(|entry| entry.key.identity.key() == key.identity.key() && entry.key.identity.version() == key.identity.version()) { Some(GroupPreviewStageRefusal::AliasConflict) }
        else if self.entries.iter().all(Option::is_some) { Some(GroupPreviewStageRefusal::Capacity) }
        else { None };
        if let Some(reason) = refusal { return Ok(GroupPreviewStageAdmission::Refused { reason, stage, receipt }); }
        stage.handle = Some(receipt);
        let slot = self.entries.iter_mut().find(|entry| entry.is_none()).expect("checked group preview capacity");
        *slot = Some(Entry { key, stage });
        Ok(GroupPreviewStageAdmission::Admitted(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    pub(super) fn take(&mut self, key: &GroupPreviewStageKey, effect: &mut RetainedAllocationEffect<'_>) -> Result<GroupPreviewStageTake, ValueError> {
        let bytes = std::mem::size_of::<Entry>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok(GroupPreviewStageTake::Blocked); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "group preview stage transfer work refused")); }
        let Some(slot) = self.entries.iter_mut().find(|entry| entry.as_ref().is_some_and(|entry| entry.key == *key)) else { return Ok(GroupPreviewStageTake::Absent); };
        let entry = slot.take().expect("located group preview stage");
        Ok(GroupPreviewStageTake::Taken { stage: entry.stage, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } })
    }
}
