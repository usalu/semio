//! 🧊️ Staged verification of an immutable normalized picker mesh.

use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_replication::{ByteReference, BYTE_CHUNK_BYTES, BYTE_FILE_MAXIMUM_BYTES, BYTE_NODE_CHILDREN};
use semio_framework_hash::Hasher;
use semio_framework_value::{paged::ByteReadSource, ValueError};
use semio_plugin::original_media::{OriginalGuestMediaInput, OriginalMediaLoan};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::GlbLayoutCursor;

const TURN_BYTES: usize = 512;

/// 🔗️ An allocation-free canonical byte-file URL derived from a verified original.
pub(super) struct MeshUrl { bytes: [u8; 87], len: usize }
impl MeshUrl {
    pub(super) fn as_str(&self) -> &str { std::str::from_utf8(&self.bytes[..self.len]).expect("ASCII mesh URL") }
    fn from_reference(reference: ByteReference) -> Self {
        let mut bytes = [0; 87];
        let scheme = b"semio-blob:"; bytes[..scheme.len()].copy_from_slice(scheme);
        let digits = b"0123456789abcdef";
        let mut at = scheme.len();
        for byte in reference.root { bytes[at] = digits[(byte >> 4) as usize]; bytes[at + 1] = digits[(byte & 15) as usize]; at += 2; }
        bytes[at] = b':'; at += 1;
        let mut number = reference.byte_size; let mut decimal = [0; 10]; let mut count = 0;
        while number > 0 { decimal[count] = b'0' + (number % 10) as u8; number /= 10; count += 1; }
        while count > 0 { count -= 1; bytes[at] = decimal[count]; at += 1; }
        bytes[at] = b'b'; at += 1;
        Self { bytes, len: at }
    }
}

/// 🔎️ Borrows the same original pages each turn and derives the root from those bytes.
/// The inline workspace has no heap-owned byte tree; its containing retained job pays its admission and retirement.
pub(super) struct MeshVerifier {
    source: Option<OriginalSourceBinding>,
    owner: usize,
    first: usize,
    extent: usize,
    layout: Option<GlbLayoutCursor>,
    leaf: Hasher,
    group: Hasher,
    root: Hasher,
    group_count: usize,
    offset: usize,
    result: Option<ByteReference>,
    failed: bool,
}

impl Default for MeshVerifier {
    fn default() -> Self { Self { source: None, owner: 0, first: 0, extent: 0, layout: None, leaf: Hasher::new(), group: Hasher::new(), root: Hasher::new(), group_count: 0, offset: 0, result: None, failed: false } }
}

impl MeshVerifier {
    pub(super) fn ready(&self) -> bool { self.result.is_some() && !self.failed }

    /// 📍️ Verifies one fixed header or at most 512 original bytes while the picker loan is live.
    pub(super) fn step<T, const N: usize>(&mut self, input: &mut OriginalGuestMediaInput<T, N>, live: OriginalMediaLoan<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.failed { return Err(ValueError::invariant("mesh verifier is faulted").into()); }
        if cx.is_cancelled() { self.failed = true; return Err(ValueError::invariant("mesh verifier was cancelled").into()); }
        if cx.should_yield() { return Ok(false); }
        if !cx.charge_retained_item(std::mem::size_of::<Self>(), 0, 0)? || !cx.charge_work_units(1024) { return Ok(false); }
        if self.source.is_some_and(|source| !source.matches(cx)) { self.failed = true; return Err(ValueError::invariant("mesh verifier source changed").into()); }
        let owner = input as *const _ as usize;
        let Some(received) = input.current_input(live, cx)? else { return Ok(false) };
        let source = received.bytes.original().ok_or_else(|| ValueError::invariant("mesh original pages are closing"))?;
        let extent = source.byte_len();
        let first = source.contiguous_fragment(0).map(|part| part.as_ptr() as usize).unwrap_or(0);
        if self.source.is_none() {
            if extent < 12 || extent as u64 > BYTE_FILE_MAXIMUM_BYTES || first == 0 { self.failed = true; return Err(ValueError::invariant("mesh original extent is invalid").into()); }
            let mut header = [0; 12];
            if source.read_bytes(0, &mut header) != header.len() { self.failed = true; return Err(ValueError::invariant("mesh original header is absent").into()); }
            let layout = GlbLayoutCursor::start(header, extent).map_err(|_| ValueError::invariant("invalid normalized GLB header"))?;
            self.source = Some(OriginalSourceBinding::borrow(cx)); self.owner = owner; self.first = first; self.extent = extent; self.layout = Some(layout);
            return Ok(false);
        }
        if self.owner != owner || self.first != first || self.extent != extent { self.failed = true; return Err(ValueError::invariant("mesh original backing changed").into()); }
        if self.result.is_some() { return Ok(true); }
        if let Some(layout) = self.layout.as_mut() {
            if let Some(range) = layout.next_header().map_err(|_| ValueError::invariant("invalid GLB chunk"))? {
                let mut header = [0; 8];
                if source.read_bytes(range.start, &mut header) != header.len() { self.failed = true; return Err(ValueError::invariant("mesh chunk header is absent").into()); }
                layout.accept_header(range.start, header).map_err(|_| ValueError::invariant("invalid GLB chunk"))?;
                return Ok(false);
            }
            let ranges = self.layout.take().ok_or_else(|| ValueError::invariant("mesh layout is absent"))?.finish().map_err(|_| ValueError::invariant("invalid GLB layout"))?;
            if ranges.json.is_empty() { self.failed = true; return Err(ValueError::invariant("mesh JSON chunk is empty").into()); }
            return Ok(false);
        }
        let fragment = source.contiguous_fragment(self.offset).ok_or_else(|| ValueError::invariant("mesh original page is absent"))?;
        let count = fragment.len().min(TURN_BYTES).min(extent - self.offset).min(BYTE_CHUNK_BYTES - self.offset % BYTE_CHUNK_BYTES);
        if count == 0 { self.failed = true; return Err(ValueError::invariant("mesh original page is empty").into()); }
        self.leaf.update(&fragment[..count]);
        self.offset += count;
        if self.offset % BYTE_CHUNK_BYTES != 0 && self.offset != extent { return Ok(false); }
        let leaf = *self.leaf.finalize().as_bytes();
        self.leaf = Hasher::new();
        let leaves = extent.div_ceil(BYTE_CHUNK_BYTES);
        if leaves == 1 {
            self.result = Some(ByteReference { root: leaf, byte_size: extent as u64 });
            return Ok(true);
        }
        self.group.update(&leaf);
        self.group_count += 1;
        if self.group_count == BYTE_NODE_CHILDREN || self.offset == extent {
            let group = *self.group.finalize().as_bytes();
            self.group = Hasher::new(); self.group_count = 0;
            if leaves <= BYTE_NODE_CHILDREN {
                self.result = Some(ByteReference { root: group, byte_size: extent as u64 });
            } else {
                self.root.update(&group);
                if self.offset == extent { self.result = Some(ByteReference { root: *self.root.finalize().as_bytes(), byte_size: extent as u64 }); }
            }
        }
        Ok(self.result.is_some())
    }

    /// 🔗️ Names only the root derived from the exact complete original, without allocating.
    pub(super) fn reference<T, const N: usize>(&mut self, input: &mut OriginalGuestMediaInput<T, N>, live: OriginalMediaLoan<'_>, cx: &mut StepContext<'_>) -> Result<Option<MeshUrl>, OriginalTurnFailure> {
        if self.failed || self.source.is_none_or(|source| !source.matches(cx)) || input as *const _ as usize != self.owner { return Err(ValueError::invariant("mesh result lost its source").into()); }
        if cx.is_cancelled() || cx.should_yield() || !cx.charge_retained_item(std::mem::size_of::<MeshUrl>(), 0, 0)? || !cx.charge_work_units(256) { return Ok(None); }
        let Some(received) = input.current_input(live, cx)? else { return Ok(None) };
        let source = received.bytes.original().ok_or_else(|| ValueError::invariant("mesh original pages are closing"))?;
        if source.byte_len() != self.extent || source.contiguous_fragment(0).map(|part| part.as_ptr() as usize) != Some(self.first) { return Err(ValueError::invariant("mesh original backing changed").into()); }
        Ok(self.result.map(MeshUrl::from_reference))
    }

    /// ♻️ Clears the fixed workspace under the same caller before its enclosing owner retires.
    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.source.is_some_and(|source| !source.matches(cx)) { return Err(ValueError::invariant("mesh verifier source changed").into()); }
        if !cx.charge_retirement_retained_item(std::mem::size_of::<Self>() + std::mem::size_of::<bool>(), 0, 0)? { return Ok(false); }
        *self = Self::default(); self.failed = true;
        Ok(true)
    }
}
