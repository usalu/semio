//! 📚️ The receiver of an owner that declares none. The archive's pages are hashed turn by turn before it is born, with progress
//! and cancel; then the owner's whole decoder runs once, over a copy of the Pack that lives for that one step. That step is not
//! cancellable and declares the Pack's length only: the decoder's real bound is `SNAPSHOT_MEMORY_BYTES`, which no turn grant
//! can carry. The receiver holds no buffer between turns, so closing it asks for no large release. A Pack above the archive
//! maximum or too dense for that bound is refused by name and size; such a document needs its own stepped receiver.
use super::*;
use semio_framework_value::{OriginalReceivingPrimary, OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkOutcome};

/// 🧠️ The most memory one reopened snapshot may take: the component's 512 MiB less what the program itself holds.
const SNAPSHOT_MEMORY_BYTES: usize = 448 << 20;
/// 🧩️ The bytes one decoded item, such as a line, a field or an element, takes beside its text: its own struct and its slot in
/// a growing list.
const DECODED_ITEM_BYTES: usize = 64;

/// 🌾️ The memory decoding `pack` may take: its length times the owner's expansion, and an item for every byte that separates
/// one in a text form. A decoder need not count its own allocations: a file too dense to hold is refused before it runs.
fn decoded_bytes(pack: &[u8], expansion: usize) -> usize {
    let items = pack.iter().filter(|byte| matches!(byte, b'\n' | b',' | b'<' | b'{' | b'[')).count();
    pack.len().saturating_mul(expansion).saturating_add(items.saturating_mul(DECODED_ITEM_BYTES))
}

pub(super) struct WholePackReceiver<P> {
    output: Option<P>,
    declared: usize,
    closed: bool,
}

fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand) -> bool {
    let grant = effect.grant();
    effect.maximum_work_units() != 0 && grant.maximum_items != 0 && semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand)
}

fn outcome<T, E>(effect: &RetainedAllocationEffect<'_>, result: Result<T, E>) -> RetainedWorkPoll<T, E> {
    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
}

impl<P: ArtifactStoreSnapshot + pack::snapshot::ArtifactPack + Send> WholePackReceiver<P> {
    pub(super) fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Self>(), capacity_bytes: size_of::<Self>(), depth: 1, ..Default::default() }
    }

    fn refusal(length: usize, reason: &str) -> ValueError {
        ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit, format!("the stored {} document of {length} bytes cannot be reopened: {reason}; it was not changed / das gespeicherte Dokument mit {length} Bytes kann nicht wieder geöffnet werden; es wurde nicht verändert", std::any::type_name::<P>()))
    }

    pub(super) fn admit(source: &dyn protocol::RetainedWireByteSource, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Box<dyn PagedSnapshotReceiver<P>>, RetainedCloneProgress)>, ValueError>
    where P: 'static {
        let result = (|| {
            let demand = Self::birth_demand();
            if !admits(effect, demand) { return Ok(None); }
            let length = source.original_source_identity().extent;
            if length > protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES || length.saturating_mul(P::paged_snapshot_expansion()) > SNAPSHOT_MEMORY_BYTES {
                return Err(Self::refusal(length, "it needs more memory than the editor has in one step, and this kind of document has no stepped receiver yet"));
            }
            if !effect.performed(1)? { return Ok(None); }
            *effect.actual() = Some(0);
            let owner: Box<dyn PagedSnapshotReceiver<P>> = Box::new(Self { output: None, declared: length, closed: false });
            *effect.actual() = Some(demand.capacity_bytes);
            Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }

    fn advance(&mut self, source: &dyn protocol::RetainedWireByteSource, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let demand = PagedSnapshotReceiver::demands(self, source, body)?;
        if self.closed || self.output.is_some() || !admits(effect, demand) { return Ok(Default::default()); }
        if !effect.performed(1)? { return Ok(Default::default()); }
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(self.declared).map_err(|_| Self::refusal(self.declared, "its bytes could not be allocated"))?;
        for at in 0..self.declared {
            bytes.push(source.byte_at(at).ok_or_else(|| ValueError::invariant("archive Pack lost its source extent"))?);
        }
        if decoded_bytes(&bytes, P::paged_snapshot_expansion()) > SNAPSHOT_MEMORY_BYTES {
            return Err(Self::refusal(self.declared, "it holds more lines, fields or elements than the editor has memory for"));
        }
        let mut options = store::PackDecodeOptions::default();
        options.limits.max_file_len = self.declared as u64;
        options.limits.max_total_alloc = SNAPSHOT_MEMORY_BYTES as u64;
        *effect.actual() = Some(0);
        let decoded = P::decode_pack_with(&bytes, &options).map_err(|error| Self::refusal(self.declared, &error.to_string()))?;
        *effect.actual() = Some(demand.capacity_bytes);
        self.output = Some(decoded);
        Ok(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })
    }
}

impl<P: ArtifactStoreSnapshot + pack::snapshot::ArtifactPack + Send> PagedSnapshotReceiver<P> for WholePackReceiver<P> {
    fn demands(&self, _: &dyn protocol::RetainedWireByteSource, _: usize) -> Result<RetirementDemand, ValueError> {
        Ok(if self.output.is_some() { Default::default() } else { RetirementDemand { capacity_bytes: self.declared, depth: 1, ..Default::default() } })
    }

    fn select_advance(&self, _: &dyn protocol::RetainedWireByteSource, _: usize, _: u64) -> Result<PagedSnapshotAction, ValueError> {
        Ok(PagedSnapshotAction::Local { work: 1 })
    }

    fn step_local(&mut self, source: &dyn protocol::RetainedWireByteSource, native: &mut semio_framework_value::NativeDecodeControl<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
        let result = native.checkpoint().and_then(|()| self.advance(source, body, effect));
        outcome(effect, result.map_err(Into::into))
    }

    fn step_nested(&mut self, _: &dyn protocol::RetainedWireByteSource, _: &mut semio_framework_value::NativeDecodeControl<'_>, _: usize, _: u64, _: RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(Default::default()), work: 0 })
    }

    fn recovery_pending(&self) -> bool {
        false
    }

    fn recover_pending(&mut self, _: &mut semio_framework_value::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(Default::default()), work: 0 })
    }

    fn is_ready(&self) -> bool {
        !self.closed && self.output.is_some()
    }

    fn take_demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { copy_bytes: size_of::<P>(), depth: 1, ..Default::default() })
    }

    fn take_into(&mut self, output: &mut Option<P>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() || !self.is_ready() || grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<P>() { return Ok(Default::default()); }
        *output = self.output.take();
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<P>(), ..Default::default() })
    }

    fn close_demands(&self, _: usize) -> Result<RetirementDemand, ValueError> {
        Ok(if self.closed { Default::default() } else { RetirementDemand { depth: 1, ..Default::default() } })
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if self.closed { return outcome(effect, Ok(RetainedCloneStep::Complete(Default::default()))); }
        let result = (|| {
            let demand = self.close_demands(effect.grant().maximum_copy_bytes)?;
            if !admits(effect, demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.output = None;
            self.closed = true;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
        })();
        outcome(effect, result.map_err(|error: ValueError| error.into()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.closed
    }
}
