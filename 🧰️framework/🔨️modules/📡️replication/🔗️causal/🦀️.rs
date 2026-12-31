//! 🎞️ Protocol causal layer: `MutationEnvelope`/`ArtifactDiff`/`InverseMutation`, the `MutationDag`
//! causal buffer, the runtime frontier-summary twin, the `MutationTransform` hook, and the
//! `mutation_envelope_from_edit` bridge from `crate::mutation::Edit`. Moved from
//! `framework/core/rs/lib.rs`'s `🔖️Sync` region (`MutationEnvelope` L6246, `ArtifactDiff` L6121,
//! `InverseMutation` L6137, `MutationDag`/`InsertResult`/`MutationDagError` L6266-6380 including its existing
//! unit tests at L6488-6572) and `vcs/rs/lib.rs`'s `mutation_envelope_from_edit`. Frozen contract:
//! `.🧬semio/🦑️repo/🎫️tickets/26/07/27/PROTOCOL-BINARY-OP-LOG-LAYER/contract.md` `## Amendment` §`protocol_causal`.
//!
//! This crate's `FrontierSummary`/`frontier_delta` are the runtime/wire twin of
//! `protocol_history`'s durable-log-derived pair — deliberately kept separate, see `🔖️Frontier`.

#[cfg(test)]
use semio_framework_value_testing_allocator as _;

/// 🪪️ Resolves the envelope author in its canonical source order.
pub fn canonical_envelope_actor<'a>(metadata: Option<&'a str>, operation: impl FnOnce() -> Option<&'a str>, edit: Option<&'a str>) -> &'a str {
    metadata.or_else(operation).or(edit).unwrap_or("unknown")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️actor-precedence.rs"]
mod actor_precedence_tests;

//#region 🔖️Envelope
// Moved from framework/core L6246 (MutationEnvelope), L6121 (ArtifactDiff), L6137
// (InverseMutation). The frozen contract's field shapes are simpler than the framework-core
// originals (no `schema_version`/`payload_hash` on the envelope, no `target_mutation`/
// `base_version`/`dependencies`/`undo_policy` on the inverse) — implemented exactly as specified
// below.
//
// 🎯️ W5: `payload`/`inverse_diff` flip from `serde_json::Value` to opaque `Vec<u8>` — the binary
// twin of an operation crossing the wire, matching M-C's "communication AND storage both binary"
// requirement. `payload` is the `crate::io::OpBinary` encoding of the op (or a
// producer-defined encoding named by `schema` for a non-typed-op payload, e.g. `db`'s pathmap
// convention); `schema` is a real `crate::ids::SchemaId`, no longer a `std::any::type_name`
// placeholder (see `🔖️Bridge` below). `InverseMutation.inverse_diff` is renamed to `payload` for
// the same reason `ArtifactDiff.payload` is named `payload`, not `diff` — both now hold the same
// kind of thing (an encoded op), not a structural diff.
//
// 🌱️ RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS (26/09/01): the "both fields still
// carry serde for the WIT/backbone JSON seam" note above is stale — repo-wide grep found zero
// non-test call site that serializes `MutationEnvelope`/`ArtifactDiff`/`InverseMutation` via serde;
// every real host↔guest value crossing in this codebase now goes through `to_dsl_value` +
// `store::pack_rt::encode_wire_value` (first-party, not JSON). Converted to hand-written
// `ToValue`/`FromValue` below, mirroring the pre-existing wire shape byte-for-byte.

/// ✉️ A causally-ordered operation crossing the wire: identity, actor, dependency set, the
/// forward diff, its precomputed inverse, and the HLC tick it was authored at. `dependencies` are
/// ordering constraints (a replica applies the operation only after every one of them); `observed`
/// is advisory authoring context and never orders anything: the newest operation of ANOTHER author
/// the author's replica had applied when it authored this one (`None`: none, or unknown). `target`
/// is the structured address the operation writes, as its mutation declares it (outermost segment
/// first; empty: the whole artifact). The hub grades a write against the other authors' writes
/// committed after `observed` whose targets overlap (ticket 26/09/23 LD item 2). `transaction` names
/// the committed tool transaction that authored the operation (`None` for every transition and for
/// operations authored outside a tool transaction). `verb` is the id of the action or command whose edit carried the
/// operation (`None` for every transition and for operations no verb authored), so a peer labels its history row
/// exactly as the author does.
#[derive(Clone, Debug, PartialEq)]
#[derive(semio_framework_value::RetainedClone)]
pub struct MutationEnvelope {
    pub mutation_id: semio_framework_replication_ids::MutationId,
    pub document_id: semio_framework_replication_ids::ArtifactId,
    pub actor: semio_framework_replication_ids::ActorId,
    pub dependencies: Vec<semio_framework_replication_ids::MutationId>,
    pub observed: Option<semio_framework_replication_ids::MutationId>,
    pub target: Vec<String>,
    pub diff: ArtifactDiff,
    pub inverse: InverseMutation,
    pub timestamp: semio_framework_replication_ids::HybridLogicalTimestamp,
    pub transaction: Option<semio_framework_replication_edit::TransactionRef>,
    pub verb: Option<String>,
    /// 🌿️ The alternative the operation was authored on. `None` is the trunk.
    pub line: Option<String>,
    /// 🗂️ The stored images and byte files the operation names, as
    /// [`semio_framework_replication_mutation::StoredReference::line`] writes them; `None` for an operation that names none.
    pub references: Option<String>,
}

impl MutationEnvelope {
    /// 🗂️ Everything this envelope names; empty for none, `None` when its line is not canonical.
    pub fn stored_references(&self) -> Option<Vec<semio_framework_replication_mutation::StoredReference>> {
        self.references.as_deref().map_or(Some(Vec::new()), semio_framework_replication_mutation::StoredReference::parse)
    }

    /// 🖼️ The stored images among [`Self::stored_references`].
    pub fn image_references(&self) -> Option<Vec<semio_framework_replication_mutation::ImageReference>> {
        Some(self.stored_references()?.into_iter().filter_map(|reference| match reference {
            semio_framework_replication_mutation::StoredReference::Image(image) => Some(image),
            semio_framework_replication_mutation::StoredReference::Bytes(_) => None,
        }).collect())
    }
}




/// 📦️ Canonical causal payload octets retain separately admitted native pages.
pub type CausalPayload=semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>;

/// 🧮️ A schema-tagged, opaque binary forward-op payload.
#[derive(Clone, Debug, PartialEq)]
#[derive(semio_framework_value::RetainedClone)]
pub struct ArtifactDiff {
    pub schema: semio_framework_replication_ids::SchemaId,
    pub payload: CausalPayload,
}




/// ↩️ A schema-tagged, opaque binary inverse-op payload.
#[derive(Clone, Debug, PartialEq)]
#[derive(semio_framework_value::RetainedClone)]
pub struct InverseMutation {
    pub schema: semio_framework_replication_ids::SchemaId,
    pub payload: CausalPayload,
}



//#endregion 🔖️Envelope

#[path="transition-comparison.rs"]
mod transition_comparison;
pub use transition_comparison::RetainedTransitionRowComparison;

#[path="dag-observation.rs"]
mod dag_observation;
pub use dag_observation::{CausalIdentityObservation,RetainedDagObservation};

//#region 🔖️MutationDag
// Moved verbatim from framework/core L6266-6379 including its existing unit tests (L6488-6572),
// field names adapted to the new `MutationEnvelope` shape (`id` -> `mutation_id`, `deps` ->
// `dependencies`). No behavior change, including the pre-existing quirk this port preserves
// faithfully: `insert`'s own per-envelope Applied/Pending classification treats a dependency as
// "not blocking" once it is merely *known* to the dag (present in `envelopes`, via any earlier
// Pending insert), not only once it is actually `applied` — see the inline comment on `insert`
// below. This never manifests for insertions performed in true topological order (every ancestor
// is already `applied`, not merely known, by induction), which is the property this crate's own
// `🧪️Tests::quick` convergence tests exercise; `protocol_testkit`'s exhaustive suite covers
// scrambled orderings.

/// 🕸️ Causal DAG of exchanged `MutationEnvelope`s: buffers envelopes until their
/// dependencies are applied.
pub const MUTATION_DAG_CAPACITY: usize = 8_192;
pub const MUTATION_DAG_IDENTIFIER_BYTES: usize = 256;

/// 🔑️ The identity a causal slot is found by.
trait MutationDagKeyed {
    fn key(&self) -> &str;
}

impl MutationDagKeyed for String {
    fn key(&self) -> &str { self }
}

impl MutationDagKeyed for MutationEnvelope {
    fn key(&self) -> &str { &self.mutation_id.0 }
}

struct MutationDagFixedSlots<T: MutationDagKeyed> {
    order: Box<[u16]>,
    slots: Box<[Option<Box<[std::mem::MaybeUninit<T>; MUTATION_DAG_PAGE_SLOTS]>>]>,
    close_page: usize,
    generations: Box<[u32]>,
    occupied: Box<[bool]>,
    next: Box<[u16]>,
    previous: Box<[u16]>,
    free: Box<[u16]>,
    free_len: usize,
    head: u16,
    tail: u16,
    len: usize,
}

const MUTATION_DAG_SLOT_NONE: u16 = u16::MAX;
const MUTATION_DAG_PAGE_SLOTS: usize = 64;
const MUTATION_DAG_PAGE_COUNT: usize = MUTATION_DAG_CAPACITY / MUTATION_DAG_PAGE_SLOTS;

struct MutationDagFixedSlotsIter<'a, T: MutationDagKeyed> {
    owner: &'a MutationDagFixedSlots<T>,
    next: u16,
}

impl<'a, T: MutationDagKeyed> Iterator for MutationDagFixedSlotsIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next == MUTATION_DAG_SLOT_NONE {
            return None;
        }
        let slot = usize::from(self.next);
        self.next = self.owner.next[slot];
        Some(unsafe { self.owner.slot(slot).assume_init_ref() })
    }
}

impl<T: MutationDagKeyed> MutationDagFixedSlots<T> {
    fn value(&self, slot: u16) -> &T {
        unsafe { self.slot(usize::from(slot)).assume_init_ref() }
    }

    /// 🔎️ The first place of the sorted slots whose identity is not before `key`.
    fn place(&self, key: &str) -> usize {
        self.order[..self.len].partition_point(|&slot| self.value(slot).key() < key)
    }

    /// 🔎️ The slot holding `key`, by binary search over the sorted slots.
    fn find(&self, key: &str) -> Option<u16> {
        if self.len == 0 { return None; }
        self.order[..self.len].get(self.place(key)).copied().filter(|&slot| self.value(slot).key() == key)
    }

    fn empty() -> Self {
        Self { order: Vec::new().into_boxed_slice(), slots: Vec::new().into_boxed_slice(), close_page: 0, generations: Vec::new().into_boxed_slice(), occupied: Vec::new().into_boxed_slice(), next: Vec::new().into_boxed_slice(), previous: Vec::new().into_boxed_slice(), free: Vec::new().into_boxed_slice(), free_len: 0, head: MUTATION_DAG_SLOT_NONE, tail: MUTATION_DAG_SLOT_NONE, len: 0 }
    }

    fn new() -> Self {
        let free = (0..MUTATION_DAG_CAPACITY).rev().map(|slot| slot as u16).collect::<Vec<_>>().into_boxed_slice();
        let born = Self {
            order: vec![0; MUTATION_DAG_CAPACITY].into_boxed_slice(),
            slots: (0..MUTATION_DAG_PAGE_COUNT).map(|_| None).collect::<Vec<_>>().into_boxed_slice(),
            close_page: 0,
            generations: vec![0; MUTATION_DAG_CAPACITY].into_boxed_slice(),
            occupied: vec![false; MUTATION_DAG_CAPACITY].into_boxed_slice(),
            next: vec![MUTATION_DAG_SLOT_NONE; MUTATION_DAG_CAPACITY].into_boxed_slice(),
            previous: vec![MUTATION_DAG_SLOT_NONE; MUTATION_DAG_CAPACITY].into_boxed_slice(),
            free,
            free_len: MUTATION_DAG_CAPACITY,
            head: MUTATION_DAG_SLOT_NONE,
            tail: MUTATION_DAG_SLOT_NONE,
            len: 0,
        };
        semio_framework_value::birth_ledger::record_original_birth(born.backing_bytes());
        born
    }

    fn backing_bytes(&self)->usize{
        self.slots.iter().flatten().count()*size_of::<[std::mem::MaybeUninit<T>; MUTATION_DAG_PAGE_SLOTS]>()+size_of_val(&*self.slots)+size_of_val(&*self.generations)+size_of_val(&*self.occupied)+size_of_val(&*self.next)+size_of_val(&*self.previous)+size_of_val(&*self.free)+size_of_val(&*self.order)
    }

    fn birth_bytes(&self)->usize{
        if self.slots.is_empty(){return MUTATION_DAG_PAGE_COUNT*std::mem::size_of::<Option<Box<[std::mem::MaybeUninit<T>;MUTATION_DAG_PAGE_SLOTS]>>>()}
        if self.generations.is_empty(){return MUTATION_DAG_CAPACITY*std::mem::size_of::<u32>()}
        if self.occupied.is_empty(){return MUTATION_DAG_CAPACITY*std::mem::size_of::<bool>()}
        if self.next.is_empty()||self.previous.is_empty()||self.free.is_empty()||self.order.is_empty(){return MUTATION_DAG_CAPACITY*std::mem::size_of::<u16>()}0
    }
    fn admit_backing(&mut self){
        if self.slots.is_empty(){self.slots=(0..MUTATION_DAG_PAGE_COUNT).map(|_|None).collect::<Vec<_>>().into_boxed_slice();}
        else if self.generations.is_empty(){self.generations=vec![0;MUTATION_DAG_CAPACITY].into_boxed_slice();}
        else if self.occupied.is_empty(){self.occupied=vec![false;MUTATION_DAG_CAPACITY].into_boxed_slice();}
        else if self.next.is_empty(){self.next=vec![MUTATION_DAG_SLOT_NONE;MUTATION_DAG_CAPACITY].into_boxed_slice();}
        else if self.previous.is_empty(){self.previous=vec![MUTATION_DAG_SLOT_NONE;MUTATION_DAG_CAPACITY].into_boxed_slice();}
        else if self.order.is_empty(){self.order=vec![0;MUTATION_DAG_CAPACITY].into_boxed_slice();}
        else if self.free.is_empty(){self.free=(0..MUTATION_DAG_CAPACITY).rev().map(|slot|slot as u16).collect::<Vec<_>>().into_boxed_slice();self.free_len=MUTATION_DAG_CAPACITY;}
    }

    fn slot(&self, slot: usize) -> &std::mem::MaybeUninit<T> {
        &self.slots[slot / MUTATION_DAG_PAGE_SLOTS].as_ref().expect("causal page remains retained")[slot % MUTATION_DAG_PAGE_SLOTS]
    }

    fn slot_mut(&mut self, slot: usize) -> &mut std::mem::MaybeUninit<T> {
        let page = self.slots[slot / MUTATION_DAG_PAGE_SLOTS].get_or_insert_with(|| {
            semio_framework_value::birth_ledger::record_original_birth(size_of::<[std::mem::MaybeUninit<T>; MUTATION_DAG_PAGE_SLOTS]>());
            Box::new([const { std::mem::MaybeUninit::<T>::uninit() }; MUTATION_DAG_PAGE_SLOTS])
        });
        &mut page[slot % MUTATION_DAG_PAGE_SLOTS]
    }

    /// 📏️ The one slot page the next push needs and does not yet own; zero while that page is resident or the metadata is unborn.
    fn next_push_page_bytes(&self) -> usize {
        if self.free_len == 0 || self.free.is_empty() || self.slots.is_empty() { return 0; }
        let slot = usize::from(self.free[self.free_len - 1]);
        if self.slots[slot / MUTATION_DAG_PAGE_SLOTS].is_none() { size_of::<[std::mem::MaybeUninit<T>; MUTATION_DAG_PAGE_SLOTS]>() } else { 0 }
    }

    /// 🎟️ Births the page [`Self::next_push_page_bytes`] quoted.
    fn admit_next_push_page(&mut self) {
        if self.next_push_page_bytes() == 0 { return; }
        let slot = usize::from(self.free[self.free_len - 1]);
        let _ = self.slot_mut(slot);
    }

    /// 📄️ Slot pages currently resident.
    fn resident_pages(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    fn backing_is_empty(&self) -> bool {
        self.slots.is_empty() && self.generations.is_empty() && self.occupied.is_empty() && self.next.is_empty() && self.previous.is_empty() && self.free.is_empty() && self.order.is_empty()
    }

    fn next_backing_release_byte_demand(&self) -> usize {
        if !self.is_empty() { return 0; }
        if !self.slots.is_empty() {
            return if self.slots[self.close_page..].iter().any(Option::is_some) { size_of::<[std::mem::MaybeUninit<T>; MUTATION_DAG_PAGE_SLOTS]>() } else { size_of_val(&*self.slots) };
        }
        if !self.generations.is_empty() { return size_of_val(&*self.generations); }
        if !self.occupied.is_empty() { return size_of_val(&*self.occupied); }
        if !self.next.is_empty() { return size_of_val(&*self.next); }
        if !self.previous.is_empty() { return size_of_val(&*self.previous); }
        if !self.order.is_empty() { return size_of_val(&*self.order); }
        size_of_val(&*self.free)
    }

    fn close_backing_step(&mut self, maximum_items: usize, maximum_release_bytes: usize) -> (usize, usize, bool) {
        if self.backing_is_empty() { return (0, 0, true); }
        let demand = self.next_backing_release_byte_demand();
        if !self.is_empty() || maximum_items == 0 || maximum_release_bytes < demand { return (0, 0, false); }
        if !self.slots.is_empty() {
            if let Some(offset)=self.slots[self.close_page..].iter().position(Option::is_some) {
                let index=self.close_page+offset;drop(self.slots[index].take());
                self.close_page = index+1;
            } else { self.slots = Vec::new().into_boxed_slice(); }
        } else if !self.generations.is_empty() { self.generations = Vec::new().into_boxed_slice(); }
        else if !self.occupied.is_empty() { self.occupied = Vec::new().into_boxed_slice(); }
        else if !self.next.is_empty() { self.next = Vec::new().into_boxed_slice(); }
        else if !self.previous.is_empty() { self.previous = Vec::new().into_boxed_slice(); }
        else if !self.order.is_empty() { self.order = Vec::new().into_boxed_slice(); }
        else { self.free = Vec::new().into_boxed_slice(); self.free_len = 0; }
        (1, demand, self.backing_is_empty())
    }

    fn len(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn get(&self, index: usize) -> Option<&T> {
        self.iter().nth(index)
    }

    fn iter(&self) -> MutationDagFixedSlotsIter<'_, T> {
        MutationDagFixedSlotsIter { owner: self, next: self.head }
    }

    #[cfg(test)]
    fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == MUTATION_DAG_CAPACITY {
            return Err(value);
        }
        self.push_reserved(value);
        Ok(())
    }

    fn push_reserved(&mut self, value: T) {
        assert!(self.free_len > 0, "fixed causal slot reservation was not established");
        self.free_len -= 1;
        let slot = usize::from(self.free[self.free_len]);
        let at = self.place(value.key());
        self.order.copy_within(at..self.len, at + 1);
        self.order[at] = slot as u16;
        self.slot_mut(slot).write(value);
        self.generations[slot] = self.generations[slot].wrapping_add(1).max(1);
        self.occupied[slot] = true;
        self.previous[slot] = self.tail;
        self.next[slot] = MUTATION_DAG_SLOT_NONE;
        if self.tail == MUTATION_DAG_SLOT_NONE {
            self.head = slot as u16;
        } else {
            self.next[usize::from(self.tail)] = slot as u16;
        }
        self.tail = slot as u16;
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        (self.tail != MUTATION_DAG_SLOT_NONE).then(|| self.remove_slot(self.tail))
    }

    fn swap_remove(&mut self, index: usize) -> Option<T> {
        let mut ticket = self.head;
        for _ in 0..index {
            if ticket == MUTATION_DAG_SLOT_NONE {
                return None;
            }
            ticket = self.next[usize::from(ticket)];
        }
        (ticket != MUTATION_DAG_SLOT_NONE).then(|| self.remove_slot(ticket))
    }

    fn remove_slot(&mut self, ticket: u16) -> T {
        let slot = usize::from(ticket);
        assert!(self.occupied[slot], "fixed causal generation ticket addressed a vacant slot");
        let mut at = self.place(self.value(ticket).key());
        while self.order[at] != ticket {
            at += 1;
        }
        self.order.copy_within(at + 1..self.len, at);
        let previous = self.previous[slot];
        let next = self.next[slot];
        if previous == MUTATION_DAG_SLOT_NONE {
            self.head = next;
        } else {
            self.next[usize::from(previous)] = next;
        }
        if next == MUTATION_DAG_SLOT_NONE {
            self.tail = previous;
        } else {
            self.previous[usize::from(next)] = previous;
        }
        self.occupied[slot] = false;
        self.next[slot] = MUTATION_DAG_SLOT_NONE;
        self.previous[slot] = MUTATION_DAG_SLOT_NONE;
        self.generations[slot] = self.generations[slot].wrapping_add(1).max(1);
        self.free[self.free_len] = ticket;
        self.free_len += 1;
        self.len -= 1;
        unsafe { self.slot_mut(slot).assume_init_read() }
    }
}

impl<T: Clone + MutationDagKeyed> Clone for MutationDagFixedSlots<T> {
    fn clone(&self) -> Self {
        let mut clone = Self::new();
        for value in self.iter() {
            clone.push_reserved(value.clone());
        }
        clone
    }
}

impl<T: std::fmt::Debug + MutationDagKeyed> std::fmt::Debug for MutationDagFixedSlots<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

impl<T: PartialEq + MutationDagKeyed> PartialEq for MutationDagFixedSlots<T> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl<T: MutationDagKeyed> Drop for MutationDagFixedSlots<T> {
    fn drop(&mut self) {
        assert!(self.is_empty() || std::thread::panicking(), "fixed causal slots reached Drop before every exact nested owner was detached");
    }
}

#[derive(Debug, PartialEq)]
pub struct MutationDag {
    original_seed_stage:Option<original_seeds::OriginalSeedStage>,
    original_seed_epoch:u64,
    envelopes: MutationDagFixedSlots<MutationEnvelope>,
    applied: MutationDagFixedSlots<String>,
    drained: usize,
    pending: MutationDagFixedSlots<String>,
    limit: usize,
    peers_refused: bool,
    lifted: usize,
}

impl Default for MutationDag {
    fn default() -> Self {
        Self { original_seed_stage:None,original_seed_epoch:0,envelopes: MutationDagFixedSlots::new(), applied: MutationDagFixedSlots::new(), drained: 0, pending: MutationDagFixedSlots::new(), limit: MUTATION_DAG_CAPACITY, peers_refused: false, lifted: 0 }
    }
}

impl Clone for MutationDag {
    fn clone(&self) -> Self {
        assert!(self.original_seed_stage.is_none(),"original causal seed reservation must settle before cold cloning");
        Self { original_seed_stage:None,original_seed_epoch:self.original_seed_epoch,envelopes: self.envelopes.clone(), applied: self.applied.clone(), drained: self.drained, pending: self.pending.clone(), limit: self.limit, peers_refused: self.peers_refused, lifted: self.lifted }
    }
}

impl Drop for MutationDag {
    fn drop(&mut self) {
        assert!(self.terminal_is_empty() || std::thread::panicking(), "mutation dag reached Drop before every exact envelope and identity owner was cursor-retired");
    }
}

/// 🚦️ The outcome of one `MutationDag::insert` call.
#[derive(Debug, PartialEq)]
#[cfg_attr(target_pointer_width = "64", expect(clippy::large_enum_variant, reason = "Duplicate admission returns the exact envelope owner without allocating on refusal."))]
pub enum InsertResult {
    Applied,
    Pending,
    AlreadyApplied(MutationEnvelope),
}

/// 🚨️ `MutationDag`'s one failure mode: the same operation id inserted twice while still pending.
/// Hand-rolled `Display`/`Error` (this crate has no `thiserror` dependency — `protocol_core`/
/// `protocol_command` are the only path deps).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MutationDagError {
    Duplicate,
    Capacity,
    IdentifierTooLong,
    OriginalSeedActive,
}

impl std::fmt::Display for MutationDagError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MutationDagError::Duplicate => write!(f, "duplicate mutation id"),
            MutationDagError::Capacity => write!(f, "mutation dag fixed capacity exhausted"),
            MutationDagError::OriginalSeedActive=>write!(f,"original causal seed reservation is active"),
            MutationDagError::IdentifierTooLong => write!(f, "mutation dag identifier exceeds its fixed byte authority"),
        }
    }
}

impl std::error::Error for MutationDagError {}

#[derive(Debug, PartialEq)]
pub struct MutationDagInsertRejected {
    pub error: MutationDagError,
    pub envelope: MutationEnvelope,
}

impl std::fmt::Display for MutationDagInsertRejected {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.error, formatter)
    }
}

#[derive(Debug, PartialEq)]
pub struct MutationDagSeedRejected {
    pub error: MutationDagError,
    pub mutation_id: semio_framework_replication_ids::MutationId,
}

impl std::fmt::Display for MutationDagSeedRejected {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.error, formatter)
    }
}

pub enum MutationDagCloseOwner {
    Envelope(MutationEnvelope),
    Identity(String),
}

#[cfg_attr(target_pointer_width = "64", expect(clippy::large_enum_variant, reason = "Each bounded drain step transfers an existing envelope owner without allocating a wrapper."))]
pub enum MutationDagAppliedStep {
    Envelope(MutationEnvelope),
    SeededIdentity,
    Complete,
}

impl MutationDag {
    /// 🪹️ An allocation-free terminal shell for granted transfer of the original causal owner.
    pub fn empty() -> Self {
        Self { original_seed_stage:None,original_seed_epoch:0,envelopes: MutationDagFixedSlots::empty(), applied: MutationDagFixedSlots::empty(), drained: 0, pending: MutationDagFixedSlots::empty(), limit: MUTATION_DAG_CAPACITY, peers_refused: false, lifted: 0 }
    }

    /// 🧮️ Identities a history holds once it is opened again: an edit of one operation is one, an edit of several is the edit and each operation, a transition is one.
    pub fn history_identities(operations_per_edit: impl IntoIterator<Item = usize>, transitions: usize) -> usize {
        operations_per_edit.into_iter().map(|operations| if operations == 1 { 1 } else { operations.saturating_add(1) }).fold(transitions, usize::saturating_add)
    }

    /// ↩️ Identities kept free for undo, redo and checkpoints once edits are refused: a sixteenth of the limit.
    pub fn history_verb_reserve(&self) -> usize {
        self.limit / 16
    }

    /// 🚧️ Whether `more` identities fit beside `held` while `reserve` stays free.
    pub fn admits_identities(&self, held: usize, more: usize, reserve: usize) -> bool {
        held.saturating_add(more).saturating_add(reserve) <= self.limit
    }

    /// 📊️ How full the room for edits is with `held` identities, in percent.
    pub fn history_fill_percent(&self, held: usize) -> u32 {
        (held.saturating_mul(100) / (self.limit - self.history_verb_reserve()).max(1)).min(100) as u32
    }

    /// 🧷️ Remembers that a peer's operation did not fit and is missing here; true the first time.
    pub fn note_peer_refused(&mut self) -> bool {
        !std::mem::replace(&mut self.peers_refused, true)
    }

    /// 👥️ Whether this replica misses a peer's operation for lack of room.
    pub fn peers_refused(&self) -> bool {
        self.peers_refused
    }

    /// 🪂️ Counts `identities` of an open gesture that is lifted out of the history while a peer's change folds.
    pub fn set_lifted_identities(&mut self, identities: usize) {
        self.lifted = identities;
    }

    /// 🪂️ Identities of the lifted gesture, zero while none is lifted.
    pub fn lifted_identities(&self) -> usize {
        self.lifted
    }

    /// 🎚️ Lowers how many identities this history admits; [`MUTATION_DAG_CAPACITY`] is the most its tables hold.
    #[cfg(any(test, feature = "history-limit"))]
    pub fn limit_identities(&mut self, limit: usize) {
        self.limit = limit.min(MUTATION_DAG_CAPACITY);
    }

    /// 📏️ Quotes the slot page the next applied identity needs when it is not resident yet.
    pub fn original_seed_page_demands(&self) -> semio_framework_value::RetirementDemand {
        let capacity_bytes = self.applied.next_push_page_bytes();
        semio_framework_value::RetirementDemand { capacity_bytes, depth: usize::from(capacity_bytes != 0), ..Default::default() }
    }

    /// 🎟️ Births the applied slot page [`Self::original_seed_page_demands`] quoted under the caller's grant.
    pub fn admit_original_seed_page_step(&mut self, grant: semio_framework_value::RetainedCloneGrant) -> semio_framework_value::RetainedCloneProgress {
        let d = self.original_seed_page_demands();
        if d.capacity_bytes == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, d) { return Default::default(); }
        self.applied.admit_next_push_page();
        semio_framework_value::RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: d.capacity_bytes, ..Default::default() }
    }

    /// 📄️ Slot pages resident across the three tables.
    pub fn resident_pages(&self) -> usize {
        self.envelopes.resident_pages() + self.applied.resident_pages() + self.pending.resident_pages()
    }

    /// 📏️ Quotes one actual original causal page or fixed metadata allocation.
    pub fn backing_admission_demands(&self)->semio_framework_value::RetirementDemand{let capacity_bytes=[self.envelopes.birth_bytes(),self.applied.birth_bytes(),self.pending.birth_bytes()].into_iter().find(|bytes|*bytes>0).unwrap_or(0);semio_framework_value::RetirementDemand{capacity_bytes,depth:1,..Default::default()}}
    /// 🎟️ Admits one original page without growing a private budget or replacing retained sources.
    pub fn admit_backing_step(&mut self,grant:semio_framework_value::RetainedCloneGrant)->semio_framework_value::RetainedCloneProgress{
        let d=self.backing_admission_demands();if d.capacity_bytes==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Default::default()}
        if self.envelopes.birth_bytes()>0{self.envelopes.admit_backing();}else if self.applied.birth_bytes()>0{self.applied.admit_backing();}else{self.pending.admit_backing();}
        semio_framework_value::RetainedCloneProgress{copied_items:1,retained_capacity_bytes:d.capacity_bytes,..Default::default()}
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// 🧹 Proves every original mutation and identity owner has been detached; backing remains separately retained.
    pub fn terminal_is_empty(&self) -> bool {
        self.original_seed_stage.is_none() && self.envelopes.is_empty() && self.applied.is_empty() && self.pending.is_empty()
    }

    /// 🪫️ Proves all causal payload pages and fixed metadata allocations have been funded and released.
    pub fn backing_is_empty(&self) -> bool {
        self.envelopes.backing_is_empty() && self.applied.backing_is_empty() && self.pending.backing_is_empty()
    }

    /// 📏️ Queries the next indivisible original page or metadata allocation without work or ownership transfer.
    pub fn next_backing_release_byte_demand(&self) -> usize {
        if !self.terminal_is_empty() { return 0; }
        if !self.envelopes.backing_is_empty() { self.envelopes.next_backing_release_byte_demand() }
        else if !self.applied.backing_is_empty() { self.applied.next_backing_release_byte_demand() }
        else { self.pending.next_backing_release_byte_demand() }
    }

    /// 🧱️ Releases at most one original backing allocation after every exact payload owner has detached.
    pub fn close_backing_step(&mut self, maximum_items: usize, maximum_release_bytes: usize) -> (usize, usize, bool) {
        if !self.terminal_is_empty() { return (0, 0, false); }
        if self.backing_is_empty() { return (0, 0, true); }
        let (items, bytes, _) = if !self.envelopes.backing_is_empty() { self.envelopes.close_backing_step(maximum_items, maximum_release_bytes) }
        else if !self.applied.backing_is_empty() { self.applied.close_backing_step(maximum_items, maximum_release_bytes) }
        else { self.pending.close_backing_step(maximum_items, maximum_release_bytes) };
        (items, bytes, self.backing_is_empty())
    }

    /// ⏳️ No inserted envelope still waits on a dependency this dag has never seen.
    pub fn pending_is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// ➕️ Inserts one envelope. Returns `AlreadyApplied` if its id was applied before,
    /// `Err(Duplicate)` if it's already buffered as pending, `Pending` while any dependency is not
    /// applied — unknown to this dag, or buffered and itself still pending — else `Applied`.
    ///
    /// ⛓️ The unblocking is a CASCADE, not one step. An accepted envelope can release a whole
    /// pending chain — `c` depends on `b` depends on `a`, all three arriving in reverse order — and a
    /// single {@link advance_ready_one} released only `b`, leaving `c` pending forever. That is the
    /// exact shape `assert_op_dag_convergence` measured: the same closed dependency set converged to
    /// DIFFERENT applied sets depending on arrival order. The loop terminates because every
    /// successful step moves one id out of `pending`, which is fixed-capacity.
    #[expect(clippy::result_large_err, reason = "Fixed-capacity admission returns the original envelope without allocating on rejection.")]
    pub fn insert(&mut self, envelope: MutationEnvelope) -> Result<InsertResult, MutationDagInsertRejected> {
        if self.original_seed_stage.is_some(){return Err(MutationDagInsertRejected{error:MutationDagError::OriginalSeedActive,envelope})}
        let id = envelope.mutation_id.0.as_str();
        if id.len() > MUTATION_DAG_IDENTIFIER_BYTES || envelope.dependencies.iter().any(|dependency| dependency.0.len() > MUTATION_DAG_IDENTIFIER_BYTES) {
            return Err(MutationDagInsertRejected { error: MutationDagError::IdentifierTooLong, envelope });
        }
        if self.applied_holds(id) {
            return Ok(InsertResult::AlreadyApplied(envelope));
        }
        if self.envelopes.find(id).is_some() {
            return Err(MutationDagInsertRejected { error: MutationDagError::Duplicate, envelope });
        }
        if self.holds_limit() {
            return Err(MutationDagInsertRejected { error: MutationDagError::Capacity, envelope });
        }
        let pending = envelope.dependencies.iter().any(|dependency| !self.applied_holds(&dependency.0));
        let id = envelope.mutation_id.0.clone();
        self.envelopes.push_reserved(envelope);
        if pending {
            self.pending.push_reserved(id);
            return Ok(InsertResult::Pending);
        }
        self.mark_applied(&id);
        while self.advance_ready_one() {}
        Ok(InsertResult::Applied)
    }

    /// ✅️ Borrows one ready identity at a caller-owned cursor without materializing a list.
    pub fn ready_identity_at(&self, cursor: usize) -> Option<&str> {
        let id = self.pending.get(cursor)?;
        self.envelopes.find(id).map(|slot| self.envelopes.value(slot)).filter(|envelope| envelope.dependencies.iter().all(|dependency| self.applied_holds(&dependency.0))).map(|envelope| envelope.mutation_id.0.as_str())
    }

    /// 🧺️ Transfers at most one exact applied owner at the retained drain cursor.
    pub fn take_next_applied(&mut self) -> MutationDagAppliedStep {
        if self.original_seed_stage.is_some(){return MutationDagAppliedStep::Complete}
        if self.drained>=self.visible_applied_len(){return MutationDagAppliedStep::Complete}
        let Some(id) = self.applied.get(self.drained) else { return MutationDagAppliedStep::Complete };
        self.drained += 1;
        let Some(slot) = self.envelopes.find(id) else {
            return MutationDagAppliedStep::SeededIdentity;
        };
        MutationDagAppliedStep::Envelope(self.envelopes.remove_slot(slot))
    }

    /// 🌱️ Seeds one id into the applied-set from out-of-band knowledge (e.g. a full-document
    /// snapshot merge) — without this, a later envelope whose `dependencies` reference this id
    /// stays `Pending` forever, since `insert` only recognizes a dependency as satisfied through
    /// this dag's own `envelopes`/`applied` bookkeeping, never through edits a peer adopted by some
    /// other route.
    /// 🔎️ Checks the actual borrowed seed identity before any original string is copied.
    pub fn validate_seed(&self,id:&str)->Result<(),MutationDagError>{
        if self.original_seed_stage.is_some(){return Err(MutationDagError::OriginalSeedActive)}
        if id.len()>MUTATION_DAG_IDENTIFIER_BYTES{return Err(MutationDagError::IdentifierTooLong)}
        if self.applied_holds(id){return Err(MutationDagError::Duplicate)}
        if self.envelopes.find(id).is_none()&&self.holds_limit(){return Err(MutationDagError::Capacity)}Ok(())
    }
    pub fn seed_applied(&mut self,mutation_id:semio_framework_replication_ids::MutationId)->Result<(),MutationDagSeedRejected>{
        if let Err(error)=self.validate_seed(&mutation_id.0){return Err(MutationDagSeedRejected{error,mutation_id})}
        if let Some(slot)=self.pending.find(&mutation_id.0){let pending=self.pending.remove_slot(slot);self.applied.push_reserved(pending);}else{self.applied.push_reserved(mutation_id.0);}
        Ok(())
    }

    /// 🧽️ Takes `id` out of the applied set: the identity of an operation a history withdrew, so the same identity is admitted
    /// again when it is delivered anew.
    pub fn forget_applied(&mut self, id: &str) {
        if self.applied.find(id).is_none() {
            return;
        }
        if let Some(index) = self.applied.iter().position(|applied| applied == id) {
            drop(self.applied.swap_remove(index));
            if index < self.drained {
                self.drained -= 1;
            }
        }
    }

    pub fn take_one_close_owner(&mut self) -> Option<MutationDagCloseOwner> {
        if self.original_seed_stage.is_some(){return None}
        if let Some(id) = self.pending.pop() {
            return Some(MutationDagCloseOwner::Identity(id));
        }
        if let Some(id) = self.applied.pop() {
            self.drained = self.drained.min(self.applied.len());
            return Some(MutationDagCloseOwner::Identity(id));
        }
        self.envelopes.pop().map(MutationDagCloseOwner::Envelope)
    }

    /// ✅️ Whether `id` is applied and visible: a binary search, or a walk while an original seed suffix is staged.
    fn applied_holds(&self, id: &str) -> bool {
        if self.original_seed_stage.is_none() { self.applied.find(id).is_some() } else { self.visible_applied().any(|applied| applied == id) }
    }

    /// 📏️ Whether the applied identities and the envelopes not yet among them fill the limit; counted only near it.
    fn holds_limit(&self) -> bool {
        let applied = self.visible_applied_len();
        self.envelopes.len() + applied >= self.limit && self.envelopes.len() + applied - self.envelopes.iter().filter(|envelope| self.applied_holds(&envelope.mutation_id.0)).count() >= self.limit
    }

    fn mark_applied(&mut self, id: &str) {
        if let Some(slot) = self.pending.find(id) {
            let pending = self.pending.remove_slot(slot);
            self.applied.push_reserved(pending);
        } else {
            self.applied.push_reserved(id.to_string());
        }
    }

    pub fn advance_ready_one(&mut self) -> bool {
        if self.original_seed_stage.is_some(){return false}
        let ready = self
            .pending
            .iter()
            .find(|id| self.envelopes.find(id).is_some_and(|slot| self.envelopes.value(slot).dependencies.iter().all(|dependency| self.applied_holds(&dependency.0))))
            .cloned();
        let Some(id) = ready else { return false };
        self.mark_applied(&id);
        true
    }
}
//#endregion 🔖️MutationDag

//#region 🔖️Frontier
/// 🏔️ Runtime/wire twin of `os_spr::history::FrontierSummary` — the shape `db` and
/// `framework/sync` exchange without a full history-log decode. Deliberately NOT unified with the
/// durable-log-derived version: they serve different layers (live runtime state vs on-disk log).
/// 🌱️ Carries serde's derives alongside the hand-written `ToValue`/`FromValue` twin below, the same
/// transitional shape every sibling wire type in `📡️wire` holds: `server`'s CQRS contract embeds this
/// struct inside serde-derived envelopes (`CommandEnvelope.causal_frontier`, `CommandOutcome`,
/// `QueryConsistency::AtFrontier`, `QueryResult`), a bound only a real derive can satisfy. `serde` is
/// an unconditional dependency of this crate, so the derive adds nothing to any target, wasm included.
/// No `#[serde(rename_all = …)]`, matching the `ToValue` twin's snake_case field names byte-for-byte.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FrontierSummary {
    pub document_id: semio_framework_replication_ids::ArtifactId,
    pub head_edit_ordinal: u64,
    pub head_edit_id: String,
    pub last_commit_seq: u64,
    pub chain_hash: [u8; 32],
}

/// 🆚️ Hand-written, not derived — same DAG reason `MutationEnvelope`'s hand-written twin above
/// documents. No `#[serde(rename_all = …)]` on the original, so field names stay snake_case.



/// ⚖️ How a `local` frontier relates to a `remote` one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrontierComparison {
    Equal,
    Ahead,
    Behind,
    Diverged { common_edit_count: u64 },
}

/// 🧬️ Hand-written, not derived — same reason as `FrontierSummary` above. No `#[serde(tag = …)]`
/// on the original and one data-carrying variant, so serde's default representation applies:
/// externally tagged, unit variants as bare strings, `Diverged` as a one-key object — and no
/// `rename_all`, so both the outer key and `common_edit_count` stay exactly as declared.



/// 🔎️ Compares two frontier summaries. Design choice (the contract fixes the enum shape,
/// not the comparison algorithm): identical `(head_edit_ordinal, head_edit_id, chain_hash)` is
/// `Equal`; a strictly greater/lesser `head_edit_ordinal` alone is `Ahead`/`Behind` (a summary
/// carries no ancestry chain to verify beyond its tip, so ordinal order is the only signal
/// available at this layer); equal ordinal with a differing `head_edit_id`/`chain_hash` is
/// `Diverged`, with `common_edit_count` conservatively reported as the shared ordinal floor
/// (`min` of both ordinals) since this summary-only comparison cannot walk history to find the
/// true common ancestor — callers wanting an exact count must consult the durable log via
/// `protocol_history`.
pub fn frontier_delta(local: &FrontierSummary, remote: &FrontierSummary) -> FrontierComparison {
    if local.head_edit_ordinal == remote.head_edit_ordinal && local.head_edit_id == remote.head_edit_id && local.chain_hash == remote.chain_hash {
        return FrontierComparison::Equal;
    }
    if local.head_edit_ordinal > remote.head_edit_ordinal {
        return FrontierComparison::Ahead;
    }
    if local.head_edit_ordinal < remote.head_edit_ordinal {
        return FrontierComparison::Behind;
    }
    FrontierComparison::Diverged { common_edit_count: local.head_edit_ordinal.min(remote.head_edit_ordinal) }
}
//#endregion 🔖️Frontier

//#region 🔖️Transform
/// 🔀️ The result of transforming one operation against a concurrent one.
#[derive(Clone, Debug, PartialEq)]
pub enum TransformOutcome<Op> {
    Unchanged(Op),
    Transformed(Op),
    Conflict(String),
}

/// 🪝️ Operational-transform hook: rewrites `self` so it applies cleanly after `against`
/// (both assumed concurrent, same base). New trait — no prior `vcs`/`framework-core` equivalent.
pub trait MutationTransform<P>: semio_framework_replication_mutation::Mutation<P> {
    fn transform(&self, against: &Self) -> TransformOutcome<Self>
    where
        Self: Sized;
}
//#endregion 🔖️Transform

//#region 🔖️Bridge
// Moved from vcs/rs (was mutation_envelope_from_edit). The original signature took a
// `ArtifactEnvelope<P, Mutation>` (for its `.id`/`.schema`) and a `deps: Vec<MutationId>` and
// returned a single `Result<MutationEnvelope, VcsError>` whose diff/inverse payloads were the
// *whole* `Edit` serialized once. The frozen contract's signature drops both the vcs envelope and
// the `deps` parameter and returns `Vec<MutationEnvelope>` — one envelope per forward op — which
// only works because `Op: crate::mutation::Mutation<P>` supplies each op's own
// `mutation_id`/`dependencies`/`author_id`/`timestamp` via trait methods, no base `P` needed.
//
// 🎯️ W5: payloads flip from `serde_json::to_value` to `OpBinary::encode_op` (new `Op: OpBinary`
// bound — every real op type has had this since W2's derive flip), so the function becomes
// fallible (`Result<Vec<MutationEnvelope>, ProtocolError>`, one encode failure aborts the whole
// batch — an op that can't encode is a hard error, not a partial envelope). `schema` is now a
// caller-supplied real `crate::ids::SchemaId` (new parameter) instead of
// `std::any::type_name::<Op>()` — the type-name placeholder was never a stable/meaningful tag
// across a process boundary; callers already know their document's schema string (it's what they
// register a `ArtifactCodec` under). `inverse.payload` is an empty `Vec<u8>` past the end of
// `edit.inverse` (was `Value::Null`) — still the same "shorter inverse vec is not an error"
// contract, just spelled in the new payload type.
//
// 🎯️ Design choices (genuine ambiguity the contract leaves to the implementer, unchanged from the
// original wave): `edit.forwards` is zipped index-wise with `edit.mutation_meta` (the richer,
// already-computed per-op metadata a live appender fills in) with a documented fallback chain:
// `mutation_meta[i]` field, else the `Op` trait method, else a structural default
// (`{edit.id}#{i}` for the id, `edit.actor` or `"unknown"` for the actor,
// `HybridLogicalTimestamp::new(0, 0).await` for the timestamp) so this function is total (modulo encode
// failure) even for a bare-bones `Edit` with no explicit meta.
/// ✏️ The wire `MutationId` each of `edit.forwards` would get if fanned out through
/// `mutation_envelope_from_edit` — same fallback chain (`mutation_meta[i]` field, else the `Op`
/// trait method, else `{edit.id}#{i}`), extracted so callers that only need identity (e.g.
/// snapshot-vs-operations-message dedup) don't have to pay for `encode_op`/`inverse` work, and so
/// there is exactly one place this chain is spelled out.
pub fn mutation_ids_for_edit<P, Op: semio_framework_replication_mutation::Mutation<P>>(edit: &semio_framework_replication_edit::Edit<Op>) -> Vec<semio_framework_replication_ids::MutationId> {
    edit.forwards.iter().enumerate().map(|(index, op)| edit_operation_mutation_id(edit, index, op)).collect()
}

/// 🪪️ One operation's wire identity without materializing its edit's other identities.
pub fn mutation_id_for_edit_operation<P, Op: semio_framework_replication_mutation::Mutation<P>>(edit: &semio_framework_replication_edit::Edit<Op>, index: usize) -> Option<semio_framework_replication_ids::MutationId> {
    edit.forwards.get(index).map(|op| edit_operation_mutation_id(edit, index, op))
}

fn edit_operation_mutation_id<P, Op: semio_framework_replication_mutation::Mutation<P>>(edit: &semio_framework_replication_edit::Edit<Op>, index: usize, op: &Op) -> semio_framework_replication_ids::MutationId {
    match edit.mutation_meta.get(index).and_then(|m| m.mutation_id.clone()) {
        Some(id) => id,
        None => match op.mutation_id().cloned() {
            Some(id) => id,
            None => semio_framework_replication_ids::MutationId(format!("{}#{index}", edit.id)),
        },
    }
}

pub fn mutation_envelope_from_edit<P, Op: semio_framework_replication_mutation::Mutation<P> + semio_framework_replication_codec::OpBinary>(
    edit: &semio_framework_replication_edit::Edit<Op>,
    document_id: &semio_framework_replication_ids::ArtifactId,
    schema: &semio_framework_replication_ids::SchemaId,
) -> Result<Vec<MutationEnvelope>, semio_framework_replication_error::ProtocolError> {
    mutation_envelopes_from_edit_since(edit, 0, document_id, schema)
}

/// ✂️ The envelopes of `edit`'s operations from position `from` on — exactly the tail of
/// [`mutation_envelope_from_edit`]'s answer, encoding only that tail. An edit that absorbs later
/// operations (a coalesced typing run) is announced one appended range at a time, so re-encoding its
/// whole history per keystroke would make a long run quadratic (ticket 26/09/23 LD item 1).
pub fn mutation_envelopes_from_edit_since<P, Op: semio_framework_replication_mutation::Mutation<P> + semio_framework_replication_codec::OpBinary>(
    edit: &semio_framework_replication_edit::Edit<Op>,
    from: usize,
    document_id: &semio_framework_replication_ids::ArtifactId,
    schema: &semio_framework_replication_ids::SchemaId,
) -> Result<Vec<MutationEnvelope>, semio_framework_replication_error::ProtocolError> {
    let mut out = Vec::with_capacity(edit.forwards.len().saturating_sub(from));
    for (index, op) in edit.forwards.iter().enumerate().skip(from) {
        let meta = edit.mutation_meta.get(index);
        let mutation_id = edit_operation_mutation_id(edit, index, op);
        let dependencies = match meta {
            Some(m) => m.dependencies.clone(),
            None => op.dependencies(),
        };
        let actor = match meta.and_then(|m| m.author_id.clone()) {
            Some(actor) => actor,
            None => match op.author_id() {
                Some(actor) => actor,
                None => semio_framework_replication_ids::ActorId(edit.actor.clone().unwrap_or_else(|| "unknown".into())),
            },
        };
        let timestamp = match meta.map(|m| m.timestamp) {
            Some(ts) => ts,
            None => match op.timestamp() {
                Some(ts) => ts,
                None => semio_framework_replication_ids::HybridLogicalTimestamp::new(0, 0),
            },
        };
        let payload = op.encode_op()?;
        let references = semio_framework_replication_mutation::StoredReference::line(&op.references());
        if references.as_ref().is_some_and(|line| line.len() > semio_framework_replication_mutation::ENVELOPE_REFERENCES_MAXIMUM_BYTES) {
            return Err(semio_framework_replication_error::ProtocolError::LimitExceeded("causal stored references"));
        }
        out.push(MutationEnvelope {
            mutation_id,
            document_id: document_id.clone(),
            actor,
            dependencies,
            observed: None,
            target: op.conflict_target(),
            diff: ArtifactDiff { schema: schema.clone(), payload:CausalPayload::try_from_slice(&payload).map_err(|_|semio_framework_replication_error::ProtocolError::LimitExceeded("causal operation payload"))? },
            inverse: InverseMutation { schema: schema.clone(), payload: CausalPayload::default() },
            timestamp,
            transaction: meta.and_then(|m| m.transaction.clone()), verb: edit.verb.clone(), line: edit.line.clone(), references,
        });
    }
    Ok(out)
}
//#endregion 🔖️Bridge

pub const DOCUMENT_BACKBONE_PENDING_MAXIMUM_BYTES: usize = 2 * semio_framework_replication_ids::EDIT_MAXIMUM_BYTES;
pub const DOCUMENT_BACKBONE_PENDING_MAXIMUM_MESSAGES: usize = 64;


//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

mod owned_retirement {
    use super::*;
    semio_framework_value::artifact_retire_struct!(MutationEnvelope { mutation_id, document_id, actor, dependencies, observed, target, diff, inverse, timestamp, transaction, verb, line, references });
    semio_framework_value::artifact_retire_struct!(ArtifactDiff { schema, payload });
    semio_framework_value::artifact_retire_struct!(InverseMutation { schema, payload });
}

#[path="🌱️original-seeds/🦀️.rs"]
pub mod original_seeds;

#[cfg(test)]
#[path="🧬️clone/🧪️tests/🦀️.rs"]
mod original_clone_tests;

#[path = "../🚪️io/📝️text/🔗️causal/🦀️.rs"]
mod text;
