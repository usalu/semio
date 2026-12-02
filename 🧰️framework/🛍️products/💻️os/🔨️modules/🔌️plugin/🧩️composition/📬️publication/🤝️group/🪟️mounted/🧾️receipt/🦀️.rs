use semio_framework::kernel::ActorId;
use semio_framework::kernel::ArtifactDiff;
use semio_framework::kernel::ArtifactHandle;
use semio_framework::kernel::ArtifactVersion;
use semio_framework::kernel::HybridLogicalTimestamp;
use semio_framework::kernel::InverseMutation;
use semio_framework::kernel::InvocationId;
use semio_framework::kernel::KernelMutation;
use semio_framework::kernel::MutationId;
use semio_framework_value::RetirementDemand;
use semio_framework::kernel::SchemaId;
use semio_framework::kernel::UndoPolicy;
use semio_plugin_ownership::bounded_ownership::plugin_grant_funds;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_views::child_view::ChildContentRetainers;
use semio_plugin_decl_emission::Emit;
use semio_framework::FaultFrom;
use store::MemberFactory;
use store::SpaceMember;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::SharedUtf8;
use semio_framework_value::RetainedAllocationEffect;
use std::mem::ManuallyDrop;


#[path="📦️payload/🦀️.rs"]
mod canonical_payload;
pub use canonical_payload::{MountedCausalPayload,MountedReceiptPayload,payload_demands,payload_close};
#[doc(hidden)]
pub fn mounted_nested_retirement_demand(mut demand: RetirementDemand, layers: usize) -> Result<RetirementDemand, ValueError> {
    demand.depth = demand.depth.checked_add(layers).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "mounted receipt retirement depth overflow"))?;
    Ok(demand)
}

pub const MOUNTED_RECEIPT_MAXIMUM_BYTES: usize = 1_048_576;
/// ⛽️ Work units one shared author admission records on its original effect.
const SHARED_UTF8_ADMISSION_WORK: u64 = 2;

#[doc(hidden)]
pub struct MountedReceiptBytes {
    pub bytes: ManuallyDrop<Vec<u8>>,
    pub candidate: ManuallyDrop<Option<Vec<u8>>>,
    pub copied: usize,
    pub required: Option<usize>,
    pub closing: bool,
    pub closed: bool,
}

impl MountedReceiptBytes {
    pub fn new() -> Self { Self::from_original(Vec::new()) }
    pub fn from_original(bytes: Vec<u8>) -> Self { Self { bytes: ManuallyDrop::new(bytes), candidate: ManuallyDrop::new(None), copied: 0, required: None, closing: false, closed: false } }
    pub fn as_slice(&self) -> &[u8] { self.bytes.as_slice() }
    pub fn ready_for(&self, additional: usize) -> bool { !self.closed && !self.closing && self.candidate.is_none() && self.bytes.capacity() - self.bytes.len() >= additional }
    /// 📐️ Queries one whole replacement capacity while retaining the original byte allocation.
    pub fn next_capacity_byte_demand(&self, additional: usize) -> Result<usize, ValueError> {
        if self.closed || self.closing { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "mounted receipt byte owner is closed")); }
        let required = self.bytes.len().checked_add(additional).filter(|bytes| *bytes <= MOUNTED_RECEIPT_MAXIMUM_BYTES).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "mounted receipt exceeds its original byte admission"))?;
        if self.required.is_some_and(|retained| retained != required) { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "mounted receipt growth changed its exact required prefix")); }
        Ok(if self.candidate.is_some() || self.bytes.capacity() >= required { 0 } else { required.max(self.bytes.capacity().saturating_mul(2)).max(64).min(MOUNTED_RECEIPT_MAXIMUM_BYTES) })
    }
    /// 🪵️ Exposes the exact old allocation only after its initialized prefix has been copied.
    pub fn next_growth_release_byte_demand(&self) -> usize { if self.candidate.is_some() && self.copied == self.bytes.len() { self.bytes.capacity() } else { 0 } }
    /// 🌱️ Separates whole birth, bounded prefix copying, and whole original retirement into distinct turns.
    pub fn reserve_step(&mut self, additional: usize, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        let capacity = self.next_capacity_byte_demand(additional)?;
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.ready_for(additional) { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.candidate.is_none() {
            if grant.maximum_capacity_bytes < capacity { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *self.candidate = Some(Vec::with_capacity(capacity));
            self.required = Some(self.bytes.len() + additional);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() }));
        }
        if self.copied < self.bytes.len() {
            let count = (self.bytes.len() - self.copied).min(grant.maximum_copy_bytes).min(64);
            if count == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.candidate.as_mut().unwrap().extend_from_slice(&self.bytes[self.copied..self.copied + count]);
            self.copied += count;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() }));
        }
        let bytes = self.bytes.capacity();
        if grant.maximum_release_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let next = self.candidate.take().unwrap();
        drop(std::mem::replace(&mut *self.bytes, next));
        self.required = None;
        self.copied = 0;
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }))
    }
    /// ✍️ Appends one original borrowed prefix into already funded storage.
    pub fn append_step(&mut self, source: &[u8], grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        if self.closed || self.closing || self.candidate.is_some() { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "mounted receipt append requires its exact settled backing")); }
        let count = source.len().min(grant.maximum_copy_bytes).min(64).min(self.bytes.capacity() - self.bytes.len());
        if grant.maximum_items == 0 || count == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.bytes.extend_from_slice(&source[..count]);
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() }))
    }
    /// 🧳️ Transfers completed original backing without copying or a second allocation.
    pub fn take(&mut self, grant: RetainedCloneGrant) -> Option<Vec<u8>> { if self.closed || self.closing || self.candidate.is_some() || grant.maximum_items == 0 { return None; } self.closed = true; Some(std::mem::take(&mut *self.bytes)) }
    pub fn next_close_byte_demand(&self) -> usize { self.candidate.as_ref().map_or_else(|| self.bytes.capacity(), Vec::capacity) }
    /// 📏️ Quotes independent currencies for the original retained close frontier.
    pub fn retirement_demands(&self) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { release_bytes: self.next_close_byte_demand(), depth: usize::from(!self.terminal_is_empty()), ..Default::default() })
    }
    /// ♻️ Retires each original candidate and output allocation under its own whole physical grant.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> RetainedCloneStep {
        if self.terminal_is_empty() { return RetainedCloneStep::Complete(Default::default()); }
        let bytes = self.next_close_byte_demand();
        if grant.maximum_items == 0 || grant.maximum_release_bytes < bytes { return RetainedCloneStep::Progress(Default::default()); }
        if !plugin_grant_funds(self.retirement_demands().expect("bounded receipt close demand"), grant) { return RetainedCloneStep::Progress(Default::default()); }
        self.closing = true;
        if self.candidate.is_some() { drop(self.candidate.take()); self.required = None; self.copied = 0; }
        else { drop(std::mem::take(&mut *self.bytes)); self.closed = true; }
        RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })
    }
    pub fn terminal_is_empty(&self) -> bool { self.closed && self.bytes.capacity() == 0 && self.candidate.is_none() }
}

impl Drop for MountedReceiptBytes { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "mounted receipt byte owner requires exact transfer or whole funded close"); } }

#[doc(hidden)]
pub struct MountedPreparedOperationBytes {
    pub cursor: store::ArtifactPreparedOperationCursor,
    pub output: MountedReceiptBytes,
    pub pending: [u8; 64],
    pub pending_len: usize,
    pub pending_offset: usize,
    encoded_complete: bool,
    cursor_closed: bool,
    pub failed: bool,
    pub closing: bool,
}

impl MountedPreparedOperationBytes {
    pub fn new() -> Self { Self { cursor: Default::default(), output: MountedReceiptBytes::new(), pending: [0; 64], pending_len: 0, pending_offset: 0, encoded_complete: false, cursor_closed: false, failed: false, closing: false } }
    pub fn next_capacity_byte_demand(&self) -> Result<usize, ValueError> { if self.pending_offset < self.pending_len { self.output.next_capacity_byte_demand(self.pending_len - self.pending_offset) } else { self.cursor.next_capacity_byte_demand() } }
    pub fn next_growth_release_byte_demand(&self) -> Result<usize, ValueError> { if self.pending_offset < self.pending_len { Ok(self.output.next_growth_release_byte_demand()) } else if !self.cursor_closed { self.cursor.next_close_byte_demand() } else { Ok(0) } }
    pub fn next_minimum_copy_bytes(&self)->usize{if self.pending_offset<self.pending_len{1}else{self.cursor.next_minimum_copy_bytes()}}
    pub fn is_complete(&self) -> bool { !self.failed && !self.closing && self.encoded_complete && self.cursor_closed && self.pending_len == self.pending_offset }
    /// 🧵️ Retains the exact encoded prefix before copying it into independently admitted output backing.
    pub fn advance(&mut self, source: store::ArtifactPreparedOperationSource<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if self.failed || self.closing { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "mounted prepared operation requires funded close after refusal")); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.pending_offset < self.pending_len {
            let additional = self.pending_len - self.pending_offset;
            if !self.output.ready_for(additional) { return self.output.reserve_step(additional, grant); }
            let step = self.output.append_step(&self.pending[self.pending_offset..self.pending_len], grant)?;
            self.pending_offset += step.progress().copied_bytes;
            return Ok(step);
        }
        if self.encoded_complete {
            if self.cursor_closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let progress = self.cursor.close(effect).map_err(|error| error.reason)?;
            self.cursor_closed = progress.complete;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: progress.processed_items, copied_bytes: progress.copied_bytes, retained_capacity_bytes: progress.retained_capacity_bytes, released_bytes: progress.released_bytes, ..Default::default() }));
        }
        match self.cursor.advance(source, &mut self.pending, effect) {
            Ok(progress) => {
                self.pending_offset = 0;
                self.pending_len = progress.written_bytes;
                self.encoded_complete = progress.complete;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: progress.processed_items, copied_bytes: progress.copied_bytes, retained_capacity_bytes: progress.retained_capacity_bytes, released_bytes: progress.released_bytes, ..Default::default() }))
            }
            Err(error) => { self.pending_offset = 0; self.pending_len = error.written_bytes; self.failed = true; Err(error.reason) }
        }
    }
    /// 🈵️ Transfers the fully prestaged original operation only after inline codec authority is closed.
    pub fn take(&mut self, grant: RetainedCloneGrant) -> Option<Vec<u8>> { if !self.is_complete() { return None; } self.output.take(grant) }
    pub fn next_close_byte_demand(&self) -> Result<usize, ValueError> { if self.cursor_closed { Ok(self.output.next_close_byte_demand()) } else { self.cursor.next_close_byte_demand() } }
    /// 🚪️ Quotes independent currencies for the original retained close frontier.
    pub fn retirement_demands(&self) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if !self.cursor_closed { return mounted_nested_retirement_demand(self.cursor.retirement_demands()?, 1); }
        mounted_nested_retirement_demand(self.output.retirement_demands()?, 1)
    }
    /// 🍂️ Closes inline codec authority before retiring either original output allocation.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(self.retirement_demands()?,grant){ return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.closing = true;
        if !self.cursor_closed {
            let progress = self.cursor.close(&mut effect.nested(RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant })).map_err(|error| error.reason)?;
            self.cursor_closed = progress.complete;
            if self.cursor_closed { self.pending_len = 0; self.pending_offset = 0; }
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: progress.processed_items, copied_bytes: progress.copied_bytes, retained_capacity_bytes: progress.retained_capacity_bytes, released_bytes: progress.released_bytes, ..Default::default() }));
        }
        Ok(self.output.close_step(RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant }))
    }
    pub fn terminal_is_empty(&self) -> bool { self.cursor_closed && self.output.terminal_is_empty() }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[doc(hidden)]
pub enum MountedOperationFramingPhase { Count, Encoding, Length, Payload, Release, Complete }

#[doc(hidden)]
pub struct MountedPreparedOperationsBytes {
    pub output: MountedReceiptBytes,
    pub operation: Option<MountedPreparedOperationBytes>,
    pub encoded: ManuallyDrop<Option<Vec<u8>>>,
    pub count: usize,
    pub index: usize,
    pub phase: MountedOperationFramingPhase,
    pub integer: [u8; 10],
    integer_len: usize,
    integer_offset: usize,
    pub payload_offset: usize,
    pub closing: bool,
}

impl MountedPreparedOperationsBytes {
    pub fn integer(value: usize) -> ([u8; 10], usize) {
        let mut output = [0; 10]; let mut value = value; let mut count = 0;
        loop { let byte = (value & 127) as u8; value >>= 7; output[count] = byte | if value == 0 { 0 } else { 128 }; count += 1; if value == 0 { break; } }
        (output, count)
    }
    pub fn new(count: usize) -> Self { let (integer, integer_len) = Self::integer(count); Self { output: MountedReceiptBytes::new(), operation: (count > 0).then(MountedPreparedOperationBytes::new), encoded: ManuallyDrop::new(None), count, index: 0, phase: MountedOperationFramingPhase::Count, integer, integer_len, integer_offset: 0, payload_offset: 0, closing: false } }
    pub fn next_minimum_copy_bytes(&self)->usize{if self.phase==MountedOperationFramingPhase::Encoding{self.operation.as_ref().unwrap().next_minimum_copy_bytes()}else{1}}
    pub fn operation_index(&self) -> Option<usize> { (!self.closing && self.phase == MountedOperationFramingPhase::Encoding).then_some(self.index) }
    fn additional(&self) -> usize { match self.phase { MountedOperationFramingPhase::Count | MountedOperationFramingPhase::Length => self.integer_len - self.integer_offset, MountedOperationFramingPhase::Payload => (self.encoded.as_ref().unwrap().len() - self.payload_offset).min(64), _ => 0 } }
    pub fn next_capacity_byte_demand(&self) -> Result<usize, ValueError> { if self.phase == MountedOperationFramingPhase::Encoding { self.operation.as_ref().unwrap().next_capacity_byte_demand() } else { self.output.next_capacity_byte_demand(self.additional()) } }
    pub fn next_release_byte_demand(&self) -> Result<usize, ValueError> { match self.phase { MountedOperationFramingPhase::Encoding => self.operation.as_ref().unwrap().next_growth_release_byte_demand(), MountedOperationFramingPhase::Release => Ok(self.encoded.as_ref().unwrap().capacity()), _ => Ok(self.output.next_growth_release_byte_demand()) } }
    pub fn is_complete(&self) -> bool { !self.closing && self.phase == MountedOperationFramingPhase::Complete }
    /// 📦️ Frames every original inverse operation only after its complete length is retained.
    pub fn advance(&mut self, source: Option<store::ArtifactPreparedOperationSource<'_>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if self.closing { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "mounted operation list is closing")); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.phase == MountedOperationFramingPhase::Complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.phase == MountedOperationFramingPhase::Encoding {
            let operation = self.operation.as_mut().unwrap();
            if !operation.is_complete() { return operation.advance(source.ok_or_else(|| ValueError::new(ValueRefusalKind::InvariantViolated, "mounted operation list lost its original prepared codec"))?, effect); }
            *self.encoded = operation.take(grant);
            self.operation = None;
            (self.integer, self.integer_len) = Self::integer(self.encoded.as_ref().unwrap().len());
            self.integer_offset = 0; self.payload_offset = 0; self.phase = MountedOperationFramingPhase::Length;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        if self.phase == MountedOperationFramingPhase::Release {
            let bytes = self.encoded.as_ref().unwrap().capacity();
            if grant.maximum_release_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            drop(self.encoded.take()); self.index += 1;
            self.phase = if self.index == self.count { MountedOperationFramingPhase::Complete } else { self.operation = Some(MountedPreparedOperationBytes::new()); MountedOperationFramingPhase::Encoding };
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }));
        }
        let additional = self.additional();
        if additional > 0 {
            if !self.output.ready_for(additional) { return self.output.reserve_step(additional, grant); }
            let source = if self.phase == MountedOperationFramingPhase::Payload { &self.encoded.as_ref().unwrap()[self.payload_offset..self.payload_offset + additional] } else { &self.integer[self.integer_offset..self.integer_len] };
            let step = self.output.append_step(source, grant)?;
            if self.phase == MountedOperationFramingPhase::Payload { self.payload_offset += step.progress().copied_bytes; } else { self.integer_offset += step.progress().copied_bytes; }
            return Ok(step);
        }
        self.phase = match self.phase { MountedOperationFramingPhase::Count if self.count == 0 => MountedOperationFramingPhase::Complete, MountedOperationFramingPhase::Count => MountedOperationFramingPhase::Encoding, MountedOperationFramingPhase::Length => MountedOperationFramingPhase::Payload, MountedOperationFramingPhase::Payload => MountedOperationFramingPhase::Release, _ => unreachable!() };
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    }
    pub fn take(&mut self, grant: RetainedCloneGrant) -> Option<Vec<u8>> { if !self.is_complete() { return None; } self.output.take(grant) }
    pub fn next_close_byte_demand(&self) -> Result<usize, ValueError> { if let Some(operation) = self.operation.as_ref() { operation.next_close_byte_demand() } else if let Some(encoded) = self.encoded.as_ref() { Ok(encoded.capacity()) } else { Ok(self.output.next_close_byte_demand()) } }
    /// 🌀️ Quotes independent currencies for the original retained close frontier.
    pub fn retirement_demands(&self) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if let Some(operation) = self.operation.as_ref() { return mounted_nested_retirement_demand(operation.retirement_demands()?, 1); }
        if let Some(encoded) = self.encoded.as_ref() { return Ok(RetirementDemand { release_bytes: encoded.capacity(), depth: 1, ..Default::default() }); }
        mounted_nested_retirement_demand(self.output.retirement_demands()?, 1)
    }
    /// 🎞️ Retains the exact operation, candidate, and framed backing until each original extent is funded.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(self.retirement_demands()?,grant){ return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.closing = true;
        if let Some(operation) = self.operation.as_mut() { let step = operation.close_step(&mut effect.nested(RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant }))?; if operation.terminal_is_empty() { self.operation = None; } return Ok(step); }
        if let Some(encoded) = self.encoded.as_ref() {
            let bytes = encoded.capacity();
            if grant.maximum_release_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            drop(self.encoded.take());
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }));
        }
        Ok(self.output.close_step(RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant }))
    }
    pub fn terminal_is_empty(&self) -> bool { self.operation.is_none() && self.encoded.is_none() && self.output.terminal_is_empty() }
}

impl Drop for MountedPreparedOperationsBytes { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "mounted operation framing retains every original owner until funded transfer or close"); } }

#[doc(hidden)]
pub struct MountedKernelMutationReceiptSource<'a> {
    pub document: ArtifactHandle,
    pub mutation_id: &'a str,
    pub invocation_id: &'a str,
    pub schema: &'a str,
    pub schema_separator: &'a str,
    pub schema_suffix: &'a str,
    pub author: &'a str,
    pub dependencies: &'a [MutationId],
    pub inverse: &'a [u8],
    pub base_version: ArtifactVersion,
    pub timestamp: HybridLogicalTimestamp,
    pub undo_policy: UndoPolicy,
}

impl MountedKernelMutationReceiptSource<'_> {
    pub fn identity(&self) -> [(usize, usize); 8] { [(self.mutation_id.as_ptr() as usize, self.mutation_id.len()), (self.invocation_id.as_ptr() as usize, self.invocation_id.len()), (self.schema.as_ptr() as usize, self.schema.len()), (self.schema_separator.as_ptr() as usize, self.schema_separator.len()), (self.schema_suffix.as_ptr() as usize, self.schema_suffix.len()), (self.author.as_ptr() as usize, self.author.len()), (self.dependencies.as_ptr() as usize, self.dependencies.len()), (self.inverse.as_ptr() as usize, self.inverse.len())] }
    fn text_parts(&self, field: usize) -> [&str; 4] { match field { 0 | 3 | 6 | 7 => [self.mutation_id, "", "", ""], 1 => [self.invocation_id, "", "", ""], 2 => [self.schema, self.schema_separator, self.schema_suffix, ""], 4 | 8 => [self.schema, self.schema_separator, self.schema_suffix, ".inverse"], 5 => [self.author, "", "", ""], _ => unreachable!() } }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[doc(hidden)]
pub enum MountedKernelReceiptPhase { Strings, Inverse, DependencyBacking, Dependencies, Author, Forward, ForwardRelease, Complete }

#[doc(hidden)]
pub struct MountedKernelMutationReceipt {
    pub identity: [(usize, usize); 8],
    pub document: ArtifactHandle,
    pub base_version: ArtifactVersion,
    pub timestamp: HybridLogicalTimestamp,
    pub undo_policy: UndoPolicy,
    pub strings: [MountedReceiptBytes; 9],
    pub forward: MountedReceiptBytes,
    pub inverse: [MountedReceiptPayload; 2],
    pub forward_payload:MountedReceiptPayload,
    pub dependencies: [ManuallyDrop<Vec<MutationId>>; 3],
    pub dependency: Option<MountedReceiptBytes>,
    pub author: ManuallyDrop<Option<SharedUtf8>>,
    pub phase: MountedKernelReceiptPhase,
    pub field: usize,
    pub segment: usize,
    pub offset: usize,
    dependency_index: usize,
    pub closing: bool,
    pub transferred: bool,
}

impl MountedKernelMutationReceipt {
    pub fn frame_birth_bytes() -> usize { size_of::<Self>() }
    pub fn new(source: &MountedKernelMutationReceiptSource<'_>, forward: Vec<u8>) -> Self { Self { identity: source.identity(), document: source.document, base_version: source.base_version, timestamp: source.timestamp, undo_policy: source.undo_policy, strings: std::array::from_fn(|_| MountedReceiptBytes::new()), forward: MountedReceiptBytes::from_original(forward), inverse: std::array::from_fn(|_| MountedReceiptPayload::new()), forward_payload:MountedReceiptPayload::new(), dependencies: std::array::from_fn(|_| ManuallyDrop::new(Vec::new())), dependency: Some(MountedReceiptBytes::new()), author: ManuallyDrop::new(None), phase: MountedKernelReceiptPhase::Strings, field: 0, segment: 0, offset: 0, dependency_index: 0, closing: false, transferred: false } }
    pub fn validate(&self, source: &MountedKernelMutationReceiptSource<'_>) -> Result<(), ValueError> { if self.closing || self.transferred || self.identity != source.identity() || self.document != source.document || self.base_version != source.base_version || self.timestamp != source.timestamp || self.undo_policy != source.undo_policy { Err(ValueError::new(ValueRefusalKind::InvariantViolated, "mounted host receipt lost its exact original causal source")) } else { Ok(()) } }
    fn active_bytes(&self) -> Option<&MountedReceiptBytes> { match self.phase { MountedKernelReceiptPhase::Strings => self.strings.get(self.field), MountedKernelReceiptPhase::Dependencies => self.dependency.as_ref(), _ => None } }
    fn additional(&self, source: &MountedKernelMutationReceiptSource<'_>) -> usize { match self.phase { MountedKernelReceiptPhase::Strings => (source.text_parts(self.field)[self.segment].len() - self.offset).min(64), MountedKernelReceiptPhase::Inverse => (source.inverse.len() - self.offset).min(64), MountedKernelReceiptPhase::Forward => (self.forward.as_slice().len()-self.offset).min(64), MountedKernelReceiptPhase::Dependencies if self.dependency_index < source.dependencies.len() => (source.dependencies[self.dependency_index].0.len() - self.offset).min(64), _ => 0 } }
    pub fn next_capacity_byte_demand(&self, source: &MountedKernelMutationReceiptSource<'_>) -> Result<usize, ValueError> {
        self.validate(source)?;
        if self.phase == MountedKernelReceiptPhase::Author { return Ok(SharedUtf8::admission_demand().capacity_bytes); }
        if self.phase == MountedKernelReceiptPhase::Forward { return self.forward_payload.next_capacity_byte_demand(self.additional(source)); }
        if self.phase == MountedKernelReceiptPhase::Inverse { return self.inverse[self.field].next_capacity_byte_demand(self.additional(source)); }
        if self.phase == MountedKernelReceiptPhase::DependencyBacking { return source.dependencies.len().checked_mul(size_of::<MutationId>()).filter(|bytes| *bytes <= MOUNTED_RECEIPT_MAXIMUM_BYTES).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "mounted causal dependency backing exceeds original admission")); }
        self.active_bytes().map_or(Ok(0), |bytes| bytes.next_capacity_byte_demand(self.additional(source)))
    }
    pub fn next_release_byte_demand(&self) -> usize { if self.phase==MountedKernelReceiptPhase::ForwardRelease{self.forward.next_close_byte_demand()}else{self.active_bytes().map_or(0, MountedReceiptBytes::next_growth_release_byte_demand)} }
    pub fn next_minimum_copy_bytes(&self) -> usize {
        if self.phase == MountedKernelReceiptPhase::Author { SharedUtf8::admission_demand().copy_bytes } else { 1 }
    }
    pub fn is_complete(&self) -> bool { !self.closing && !self.transferred && self.phase == MountedKernelReceiptPhase::Complete }
    /// 🧬️ Copies every original host-visible causal field and all independent dependency owners before staging.
    pub fn advance(&mut self, source: &MountedKernelMutationReceiptSource<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        self.validate(source)?;
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.phase == MountedKernelReceiptPhase::Complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.phase == MountedKernelReceiptPhase::Author {
            let demand = SharedUtf8::admission_demand();
            if grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < SHARED_UTF8_ADMISSION_WORK { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let bytes = self.strings[5].take(grant).ok_or_else(|| ValueError::new(ValueRefusalKind::InvariantViolated, "mounted receipt author text is not settled"))?;
            let turn = SharedUtf8::admit(unsafe { String::from_utf8_unchecked(bytes) }, grant, effect.actual());
            let progress = match turn.result {
                Ok((author, progress)) => { *self.author = Some(author); self.phase = MountedKernelReceiptPhase::Forward; self.offset=0; progress }
                Err((error, original)) => { self.strings[5] = MountedReceiptBytes::from_original(original.into_bytes()); effect.performed(u64::try_from(turn.work).unwrap_or(u64::MAX))?; return Err(error); }
            };
            if !effect.performed(u64::try_from(turn.work).unwrap_or(u64::MAX))? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mounted receipt author admission exceeded its original work")); }
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if self.phase == MountedKernelReceiptPhase::DependencyBacking {
            let capacity = self.next_capacity_byte_demand(source)?;
            if grant.maximum_capacity_bytes < capacity { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *self.dependencies[self.field] = Vec::with_capacity(source.dependencies.len()); self.field += 1;
            if self.field == 3 { self.field = 0; self.phase = MountedKernelReceiptPhase::Dependencies; }
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() }));
        }
        if self.phase == MountedKernelReceiptPhase::Dependencies && self.dependency_index == source.dependencies.len() {
            if let Some(dependency) = self.dependency.as_mut() { let step = dependency.close_step(grant); if dependency.terminal_is_empty() { self.dependency = None; } return Ok(step); }
            self.field += 1; self.dependency_index = 0; self.offset = 0;
            if self.field == 3 { self.phase = MountedKernelReceiptPhase::Author; } else { self.dependency = Some(MountedReceiptBytes::new()); }
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        if self.phase==MountedKernelReceiptPhase::ForwardRelease { let step=self.forward.close_step(grant); if self.forward.terminal_is_empty(){self.phase=MountedKernelReceiptPhase::Complete;}return Ok(step); }
        let additional = self.additional(source);
        if self.phase==MountedKernelReceiptPhase::Inverse||self.phase==MountedKernelReceiptPhase::Forward { if additional>0 {let (input,owner)=if self.phase==MountedKernelReceiptPhase::Inverse{(source.inverse,&mut self.inverse[self.field])}else{(self.forward.as_slice(),&mut self.forward_payload)};if !owner.ready_for(additional){return owner.reserve_step(additional,grant)}let step=owner.append_step(&input[self.offset..self.offset+additional],grant)?;self.offset+=step.progress().copied_bytes;return Ok(step)} self.offset=0;if self.phase==MountedKernelReceiptPhase::Inverse{self.field+=1;if self.field==2{self.field=0;self.phase=MountedKernelReceiptPhase::DependencyBacking;}}else{self.phase=MountedKernelReceiptPhase::ForwardRelease;}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})); }
        if additional > 0 {
            let borrowed = match self.phase { MountedKernelReceiptPhase::Strings => source.text_parts(self.field)[self.segment].as_bytes(), MountedKernelReceiptPhase::Inverse => source.inverse, MountedKernelReceiptPhase::Dependencies => source.dependencies[self.dependency_index].0.as_bytes(), _ => unreachable!() };
            let owner = match self.phase { MountedKernelReceiptPhase::Strings => &mut self.strings[self.field], MountedKernelReceiptPhase::Dependencies => self.dependency.as_mut().unwrap(), _ => unreachable!() };
            if !owner.ready_for(additional) { return owner.reserve_step(additional, grant); }
            let step = owner.append_step(&borrowed[self.offset..self.offset + additional], grant)?; self.offset += step.progress().copied_bytes;
            return Ok(step);
        }
        self.offset = 0;
        match self.phase {
            MountedKernelReceiptPhase::Strings => { self.segment += 1; if self.segment == 4 { self.segment = 0; self.field += 1; if self.field == 9 { self.field = 0; self.phase = MountedKernelReceiptPhase::Inverse; } } }
            MountedKernelReceiptPhase::Inverse => { self.field += 1; if self.field == 2 { self.field = 0; self.phase = MountedKernelReceiptPhase::DependencyBacking; } }
            MountedKernelReceiptPhase::Dependencies => { let bytes = self.dependency.as_mut().unwrap().take(grant).unwrap(); self.dependency = None; self.dependencies[self.field].push(MutationId(unsafe { String::from_utf8_unchecked(bytes) })); self.dependency_index += 1; if self.dependency_index < source.dependencies.len() { self.dependency = Some(MountedReceiptBytes::new()); } }
            _ => unreachable!(),
        }
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    }
    /// ↩️ Assembles the complete mutation, undo ID, and undo inverse through constant original-owner moves.
    pub fn take(&mut self, grant: RetainedCloneGrant) -> Option<(KernelMutation, MutationId, InverseMutation)> {
        if !self.is_complete() || grant.maximum_items == 0 { return None; }
        let [id, invocation, schema, target, inverse_schema, _, undo_id, undo_target, undo_schema] = std::array::from_fn(|index| if index == 5 { String::new() } else { unsafe { String::from_utf8_unchecked(self.strings[index].take(grant).unwrap()) } });
        let author = self.author.take().expect("complete receipt owns its admitted author");
        let [inverse, undo_inverse] = std::array::from_fn(|index| self.inverse[index].take(grant).unwrap());
        let dependencies = std::mem::take(&mut *self.dependencies[0]); let inverse_dependencies = std::mem::take(&mut *self.dependencies[1]); let undo_dependencies = std::mem::take(&mut *self.dependencies[2]);
        let forward = self.forward_payload.take(grant).unwrap(); self.transferred = true;
        Some((KernelMutation { id: MutationId(id), document: self.document, base_version: self.base_version, invocation_id: InvocationId(invocation), diff: ArtifactDiff { schema: SchemaId(schema), payload: forward }, inverse: InverseMutation { target_mutation: MutationId(target), inverse_diff: ArtifactDiff { schema: SchemaId(inverse_schema), payload: inverse }, base_version: self.base_version, dependencies: inverse_dependencies, undo_policy: self.undo_policy }, dependencies, author: ActorId(author), timestamp: self.timestamp }, MutationId(undo_id), InverseMutation { target_mutation: MutationId(undo_target), inverse_diff: ArtifactDiff { schema: SchemaId(undo_schema), payload: undo_inverse }, base_version: self.base_version, dependencies: undo_dependencies, undo_policy: self.undo_policy }))
    }
    pub fn next_close_byte_demand(&self) -> usize {
        if !self.forward.terminal_is_empty() { return self.forward.next_close_byte_demand(); }
        if !self.forward_payload.terminal_is_empty(){return self.forward_payload.next_close_byte_demand()}
        if let Some(payload)=self.inverse.iter().find(|p|!p.terminal_is_empty()){return payload.next_close_byte_demand()}
        if let Some(bytes) = self.strings.iter().find(|bytes| !bytes.terminal_is_empty()) { return bytes.next_close_byte_demand(); }
        if let Some(bytes) = self.dependency.as_ref() { return bytes.next_close_byte_demand(); }
        if let Some(author) = self.author.as_ref() { return author.original_allocation_bytes(); }
        for dependencies in &self.dependencies { if let Some(id) = dependencies.last() { return id.0.capacity(); } if dependencies.capacity() > 0 { return dependencies.capacity() * size_of::<MutationId>(); } }
        0
    }
    /// 🌁️ Quotes independent currencies for the original retained close frontier.
    pub fn retirement_demands(&self) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if !self.forward.terminal_is_empty() { return mounted_nested_retirement_demand(self.forward.retirement_demands()?, 1); }
        if !self.forward_payload.terminal_is_empty(){return mounted_nested_retirement_demand(self.forward_payload.retirement_demands()?,1)}
        if let Some(payload)=self.inverse.iter().find(|p|!p.terminal_is_empty()){return mounted_nested_retirement_demand(payload.retirement_demands()?,1)}
        if let Some(bytes) = self.strings.iter().find(|bytes| !bytes.terminal_is_empty()) { return mounted_nested_retirement_demand(bytes.retirement_demands()?, 1); }
        if let Some(bytes) = self.dependency.as_ref() { return mounted_nested_retirement_demand(bytes.retirement_demands()?, 1); }
        if self.author.is_some() { return mounted_nested_retirement_demand(RetirementDemand { release_bytes: self.next_close_byte_demand(), depth: 1, ..Default::default() }, 1); }
        Ok(RetirementDemand { release_bytes: self.next_close_byte_demand(), depth: 2, ..Default::default() })
    }
    /// 🛑️ Cancels each original payload, field, dependency string, and vector backing under whole physical grants.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !plugin_grant_funds(self.retirement_demands()?, grant) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.closing = true;
        let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant };
        if !self.forward.terminal_is_empty() { return Ok(self.forward.close_step(child)); }
        if !self.forward_payload.terminal_is_empty(){return self.forward_payload.close_step(&mut effect.nested(child))}
        if let Some(payload)=self.inverse.iter_mut().find(|p|!p.terminal_is_empty()){return payload.close_step(&mut effect.nested(child))}
        if let Some(bytes) = self.strings.iter_mut().find(|bytes| !bytes.terminal_is_empty()) { return Ok(bytes.close_step(child)); }
        if let Some(bytes) = self.dependency.as_mut() { let step = bytes.close_step(child); if bytes.terminal_is_empty() { self.dependency = None; } return Ok(step); }
        if let Some(author) = self.author.take() {
            return Ok(match author.close_original_lease(child) {
                Ok((original, mut progress)) => { progress.released_bytes += original.as_ref().map_or(0, String::capacity); drop(original); RetainedCloneStep::Progress(progress) }
                Err((_, author)) => { *self.author = Some(author); RetainedCloneStep::Progress(Default::default()) }
            });
        }
        for dependencies in &mut self.dependencies {
            if let Some(id) = dependencies.last_mut() { let bytes = id.0.capacity(); if grant.maximum_release_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); } drop(std::mem::take(&mut id.0)); dependencies.pop(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })); }
            let bytes = dependencies.capacity() * size_of::<MutationId>();
            if bytes > 0 { if grant.maximum_release_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); } drop(std::mem::take(&mut **dependencies)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })); }
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }
    pub fn terminal_is_empty(&self) -> bool { self.forward.terminal_is_empty() && self.forward_payload.terminal_is_empty() && self.inverse.iter().all(MountedReceiptPayload::terminal_is_empty) && self.strings.iter().all(MountedReceiptBytes::terminal_is_empty) && self.dependency.is_none() && self.author.is_none() && self.dependencies.iter().all(|dependencies| dependencies.is_empty() && dependencies.capacity() == 0) }
}

impl Drop for MountedKernelMutationReceipt { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "mounted host receipt retains every original causal field until funded transfer or close"); } }

#[doc(hidden)]
pub struct MountedArtifactHandleIssuer {
    pub identity: Option<(usize, usize)>,
    pub offset: usize,
    pub first: u64,
    pub second: u64,
    pub complete: bool,
    pub closed: bool,
}

impl MountedArtifactHandleIssuer {
    pub fn new() -> Self { Self { identity: None, offset: 0, first: 0xcbf2_9ce4_8422_2325, second: 0xcbf2_9ce4_8422_2325 ^ 0x9e37_79b9_7f4a_7c15, complete: false, closed: false } }
    /// 🆔️ Hashes one exact borrowed UTF-8 prefix into the existing two-lane child document handle.
    pub fn advance(&mut self, source: &str, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.closed || self.identity.is_some_and(|identity| identity != (source.as_ptr() as usize, source.len())) { return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "mounted child handle lost its exact original artifact identity")); }
        if self.complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let count = (source.len() - self.offset).min(grant.maximum_copy_bytes).min(64);
        if count == 0 && !source.is_empty() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.identity = Some((source.as_ptr() as usize, source.len()));
        for byte in &source.as_bytes()[self.offset..self.offset + count] { self.first = (self.first ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3); self.second = (self.second ^ u64::from(*byte).rotate_left(7)).wrapping_mul(0x0000_0100_0000_01b3); }
        self.offset += count; self.complete = self.offset == source.len();
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() };
        Ok(if self.complete { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }
    pub fn ready(&self) -> bool { self.complete && !self.closed }
    pub fn take(&mut self, grant: RetainedCloneGrant) -> Option<ArtifactHandle> { if !self.ready() || grant.maximum_items == 0 { return None; } self.closed = true; Some(ArtifactHandle((u128::from(self.first) << 64) | u128::from(self.second))) }
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> RetainedCloneStep { if self.closed { return RetainedCloneStep::Complete(Default::default()); } if grant.maximum_items == 0 { return RetainedCloneStep::Progress(Default::default()); } self.identity = None; self.closed = true; RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }) }
}
