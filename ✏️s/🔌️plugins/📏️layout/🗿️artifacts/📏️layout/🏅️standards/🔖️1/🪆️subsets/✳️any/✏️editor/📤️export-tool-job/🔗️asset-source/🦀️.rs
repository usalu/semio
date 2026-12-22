//! 🔗️ Contract for a real, source-owned external package asset.
use semio_framework_job::{Generation, OperationId, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_hash::{Hasher, Sha256};
use semio_framework_value::{ByteReadSource, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneRef};
use semio_s_artifact_layout_layout_engine_export_primitives::{crc32_update, output::{ChunkRope, OutputWork}, zip::{self, AssetEntry, ZipAssetState, ZipState}};
use semio_s_artifact_layout_layout_model::{ImageLink, snapshot::LayoutSnapshot};

/// 🪪️ Names the original document projection and operation for one external link.
pub struct PackageAssetRequest<'a> {
    pub parent: RetainedCloneRef<'a, LayoutSnapshot>,
    pub link_index: usize,
    pub revision: [u8; 32],
    pub operation: OperationId,
    pub generation: Generation,
}

impl PackageAssetRequest<'_> {
    /// 🔎️ Borrows the exact link from the retained document source.
    pub fn link(&self) -> Result<&ImageLink, ValueError> {
        self.parent.get().links.get(self.link_index).ok_or_else(|| ValueError::invariant("package asset link address is stale"))
    }
}

/// 📦️ A ready value is a loan from the provider's original immutable byte owner.
pub enum PackageAssetRead<'a, B: PackageAssetBytes + ?Sized> {
    Pending,
    Missing,
    Ready(RetainedCloneRef<'a, B>),
}

/// 🔌️ A host provider authenticates document identity, revision and link-to-blob custody before lending.
pub trait PackageAssetProvider {
    type Bytes: PackageAssetBytes + ?Sized;

    fn read<'a>(&'a self, request: &PackageAssetRequest<'_>, cx: &mut StepContext<'_>) -> Result<PackageAssetRead<'a, Self::Bytes>, OriginalTurnFailure>;
}

/// 🛂️ Preserves the initiating source and never polls a producer after cancellation.
pub fn read_original_asset<'a, P: PackageAssetProvider>(provider: &'a P, request: &PackageAssetRequest<'_>, cx: &mut StepContext<'_>) -> Result<PackageAssetRead<'a, P::Bytes>, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if request.operation != cx.operation() || request.generation != cx.generation() {
        return Err(ValueError::invariant("package asset request changed original operation").into());
    }
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(PackageAssetRead::Pending); }
    request.link()?;
    cx.consume_fuel(1);
    provider.read(request, cx)
}

const PACKAGE_ASSET_STEP_BYTES: usize = 256;

/// 📍️ One source-owned page position; moving past a page consumes its own Work turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackageAssetPosition { pub page: usize, pub base: usize }

/// 🧮️ One call may probe at most one original page and copy at most the supplied bounded slice.
/// Returning `None` must advance `position`; returning `Some` must copy a nonempty prefix.
pub trait PackageAssetBytes: ByteReadSource {
    /// 📏️ Quotes the structural depth required to borrow this source offset.
    fn asset_read_depth(&self, _: usize) -> Result<usize, ValueError> { Ok(1) }
    fn copy_asset_step(&self, offset: usize, output: &mut [u8], position: &mut PackageAssetPosition) -> Result<Option<usize>, ValueError>;
}
impl PackageAssetBytes for [u8] {
    fn copy_asset_step(&self, offset: usize, output: &mut [u8], _: &mut PackageAssetPosition) -> Result<Option<usize>, ValueError> {
        let source = self.get(offset..).ok_or_else(|| ValueError::invariant("package asset offset changed"))?;
        let count = source.len().min(output.len());
        if count == 0 { return Err(ValueError::invariant("package asset returned an empty step")); }
        output[..count].copy_from_slice(&source[..count]); Ok(Some(count))
    }
}
impl PackageAssetBytes for Vec<u8> {
    fn copy_asset_step(&self, offset: usize, output: &mut [u8], position: &mut PackageAssetPosition) -> Result<Option<usize>, ValueError> { self.as_slice().copy_asset_step(offset, output, position) }
}
impl<const N: usize> PackageAssetBytes for semio_framework_value::paged::PagedBytes<N> {
    fn asset_read_depth(&self, offset: usize) -> Result<usize, ValueError> { self.byte_read_depth(offset) }
    fn copy_asset_step(&self, offset: usize, output: &mut [u8], _: &mut PackageAssetPosition) -> Result<Option<usize>, ValueError> {
        let source = self.contiguous_at(offset).ok_or_else(|| ValueError::invariant("package asset offset changed"))?;
        let count = source.len().min(output.len());
        if count == 0 { return Err(ValueError::invariant("package asset returned an empty step")); }
        output[..count].copy_from_slice(&source[..count]);
        Ok(Some(count))
    }
}
impl<const N: usize> PackageAssetBytes for [u8; N] {
    fn copy_asset_step(&self, offset: usize, output: &mut [u8], position: &mut PackageAssetPosition) -> Result<Option<usize>, ValueError> { self.as_slice().copy_asset_step(offset, output, position) }
}

/// 🧾️ ZIP-compatible length and checksums of the exact source borrowed during scanning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackageAssetDigest {
    pub length: u32,
    pub sha256: [u8; 32],
    pub crc32: u32,
    blake3: [u8; 32],
}

impl PackageAssetDigest {
    fn matches_content_address(&self, address: &str) -> bool {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let Some(address) = address.strip_prefix("blake3:") else { return false };
        address.len() == self.blake3.len() * 2
            && self.blake3.iter().zip(address.as_bytes().chunks_exact(2)).all(|(&byte, pair)| {
                pair == [HEX[usize::from(byte >> 4)], HEX[usize::from(byte & 0x0f)]]
            })
    }
}

/// 🔬️ Incrementally inspects original immutable asset bytes without retaining their owner.
pub struct PackageAssetScan {
    binding: Option<OriginalSourceBinding>,
    identity: Option<(u64, usize, usize, usize)>,
    length: usize,
    offset: usize,
    position: PackageAssetPosition,
    scratch: [u8; PACKAGE_ASSET_STEP_BYTES],
    staged_offset: Option<usize>,
    staged_len: usize,
    hash: Sha256,
    content_hash: Hasher,
    crc: u32,
    result: Option<PackageAssetDigest>,
    closed: bool,
}

impl PackageAssetScan {
    /// 🌱️ Creates an unbound, allocation-free scan.
    pub fn new() -> Self { Self { binding: None, identity: None, length: 0, offset: 0, position: PackageAssetPosition::default(), scratch: [0; PACKAGE_ASSET_STEP_BYTES], staged_offset: None, staged_len: 0, hash: Sha256::new(), content_hash: Hasher::new(), crc: 0, result: None, closed: false } }
    /// 📍️ Returns the number of source bytes already inspected.
    pub fn position(&self) -> usize { self.offset }
    fn validate<B: ByteReadSource + ?Sized>(&self, source: RetainedCloneRef<'_, B>, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.closed { return Err(ValueError::invariant("package asset scan is closed")); }
        if let Some(binding) = self.binding {
            if !binding.matches(cx) || self.identity != Some(source.reference_identity()) || self.length != source.get().byte_len() {
                return Err(ValueError::invariant("package asset scan source changed"));
            }
        }
        Ok(())
    }
    /// ⏩️ Advances at most 256 source bytes in one original work action.
    pub fn advance<B: PackageAssetBytes + ?Sized>(&mut self, source: RetainedCloneRef<'_, B>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.validate(source, cx)?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        if source.get().byte_len() > u32::MAX as usize { return Err(ValueError::invariant("package asset exceeds ZIP extent").into()); }
        if self.result.is_some() { return Ok(true); }
        let count = if self.binding.is_none() { 0 } else { (self.length - self.offset).min(PACKAGE_ASSET_STEP_BYTES) };
        let bytes = std::mem::size_of::<Self>() * 2 + count * 2;
        let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: 0, release_bytes: 0, depth: if count != 0 && self.staged_len == 0 { source.get().asset_read_depth(self.offset)?.max(1) } else { 1 } };
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        let grant = cx.retained_grant();
        let binding = OriginalSourceBinding::borrow(cx);
        let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
            if !effect.performed(1)? { return Ok(None); }
            if self.binding.is_none() {
                self.binding = Some(binding);
                self.identity = Some(source.reference_identity());
                self.length = source.get().byte_len();
            } else if self.staged_len != 0 {
                if self.staged_offset != Some(self.offset) { return Err(ValueError::invariant("package asset staged offset changed").with_retained_progress(progress)); }
                let part = &self.scratch[..self.staged_len];
                self.hash.update(part);
                self.content_hash.update(part);
                self.crc = crc32_update(self.crc, part);
                self.offset += self.staged_len;
                self.staged_offset = None;
                self.staged_len = 0;
            } else if count != 0 {
                let before = self.position;
                let copied = source.get().copy_asset_step(self.offset, &mut self.scratch[..count], &mut self.position).map_err(|error| error.with_retained_progress(progress))?;
                match copied {
                    None if self.position != before => {},
                    Some(n) if n > 0 && n <= count => { self.staged_offset = Some(self.offset); self.staged_len = n; },
                    _ => return Err(ValueError::invariant("package asset source did not advance").with_retained_progress(progress)),
                }
            } else {
                self.result = Some(PackageAssetDigest { length: self.length as u32, sha256: self.hash.clone().finalize(), crc32: self.crc, blake3: *self.content_hash.finalize().as_bytes() });
            }
            Ok(Some(progress))
        })? else { return Ok(false); };
        cx.consume_work(work);
        match turn {
            Ok(Some(progress)) => cx.consume_retained(progress)?,
            Ok(None) => {},
            Err(error) => {
                cx.consume_retained(error.retained_progress())?;
                return Err(error.into());
            }
        }
        Ok(self.result.is_some())
    }
    /// 📦️ Advances a provider response, preserving pending and missing distinctly.
    pub fn advance_read<B: PackageAssetBytes + ?Sized>(&mut self, read: PackageAssetRead<'_, B>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        match read { PackageAssetRead::Pending => Ok(false), PackageAssetRead::Missing => Err(ValueError::invariant("package asset is missing").into()), PackageAssetRead::Ready(source) => self.advance(source, cx) }
    }
    /// ✅️ Returns a checked digest only for the same source and live original operation.
    pub fn checked_result<B: ByteReadSource + ?Sized>(&self, source: RetainedCloneRef<'_, B>, cx: &mut StepContext<'_>) -> Result<Option<PackageAssetDigest>, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.validate(source, cx)?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(None); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<PackageAssetDigest>>(), capacity_bytes: 0, release_bytes: 0, depth: 1 };
        if !cx.retained_work_can_enter(demand) { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(self.result)
    }
    /// 🛶️ Writes one bounded slice of the scanned source through the original work effect.
    pub fn replay_chunk<B: PackageAssetBytes + ?Sized>(
        &mut self,
        source: RetainedCloneRef<'_, B>,
        offset: usize,
        cx: &mut StepContext<'_>,
        write: impl FnOnce(&[u8], &mut OutputWork) -> Result<bool, String>,
    ) -> Result<Option<usize>, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.validate(source, cx)?;
        if self.result.is_none() {
            return Err(ValueError::invariant("package asset replay precedes the source scan").into());
        }
        let remaining = self.length.checked_sub(offset).ok_or_else(|| ValueError::invariant("package asset replay offset exceeds the source extent"))?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(None); }
        let count = remaining.min(PACKAGE_ASSET_STEP_BYTES);
        if count == 0 { return Ok(Some(0)); }
        let grant = cx.retained_grant();
        if self.staged_len == 0 {
            let bytes = std::mem::size_of::<Self>() * 2 + count * 2;
            let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: 0, release_bytes: 0, depth: source.get().asset_read_depth(offset)?.max(1) };
            if !cx.retained_work_can_enter(demand) { return Ok(None); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
            let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<bool, ValueError> {
                if !effect.performed(1)? { return Ok(false); }
                let before = self.position;
                let copied = source.get().copy_asset_step(offset, &mut self.scratch[..count], &mut self.position).map_err(|error| error.with_retained_progress(progress))?;
                match copied {
                    None if self.position != before => {},
                    Some(n) if n > 0 && n <= count => { self.staged_offset = Some(offset); self.staged_len = n; },
                    _ => return Err(ValueError::invariant("package asset source did not advance").with_retained_progress(progress)),
                }
                Ok(true)
            })? else { return Ok(None); };
            cx.consume_work(work);
            match turn { Ok(true) => cx.consume_retained(progress)?, Ok(false) => {}, Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()); } }
            return Ok(None);
        }
        if self.staged_offset != Some(offset) { return Err(ValueError::invariant("package asset replay offset changed").into()); }
        let count = self.staged_len;
        let state_bytes = std::mem::size_of::<Option<usize>>() + std::mem::size_of::<usize>();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < count + state_bytes { return Ok(None); }
        Ok(with_asset_output(cx, |output| {
            output.copy(state_bytes, 1).map_err(output_error)?;
            let prior = output.receipt();
                let accepted = write(&self.scratch[..count], output).map_err(output_error)?;
                let progress = output.receipt();
                if !accepted {
                    if progress != prior {
                        return Err(ValueError::invariant("package asset replay receiver spent a denied grant"));
                    }
                    return Ok(None);
                }
                if progress.copied_bytes < prior.copied_bytes + count || progress.copied_items <= prior.copied_items {
                    return Err(ValueError::invariant("package asset replay receiver did not account for source bytes"));
                }
                self.staged_offset = None;
                self.staged_len = 0;
                Ok(Some(count))
        })?.flatten())
    }

    /// 🧹️ Retires the fixed-size scan state even after cancellation.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(binding) = self.binding { if !binding.matches(cx) { return Err(ValueError::invariant("package asset scan close changed original operation").into()); } }
        if self.closed { return Ok(true); }
        let bytes = std::mem::size_of::<Self>() * 2;
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, capacity_bytes: 0, release_bytes: 0, depth: 1 }) { return Ok(false); }
        *self = Self::new();
        self.closed = true;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(true)
    }
}
impl Default for PackageAssetScan { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy)]
enum MemberPhase {
    Scan,
    Header(PackageAssetDigest),
    Body { length: usize, offset: usize },
    Finish,
    Complete,
}

/// 📦️ Drives one authenticated asset through scanning and its ZIP local record.
pub struct PackageAssetMember {
    scan: PackageAssetScan,
    phase: MemberPhase,
}

impl Default for PackageAssetMember {
    fn default() -> Self {
        Self { scan: PackageAssetScan::new(), phase: MemberPhase::Scan }
    }
}

impl PackageAssetMember {
    /// 📏️ Gives the output-rope owner the next write size for bounded preparation.
    pub fn output_extent(&self) -> usize {
        match self.phase {
            MemberPhase::Header(_) => zip::ASSET_LOCAL_HEADER_BYTES,
            MemberPhase::Body { length, offset } => (length - offset).min(PACKAGE_ASSET_STEP_BYTES),
            MemberPhase::Finish => zip::ASSET_DESCRIPTOR_BYTES,
            _ => 0,
        }
    }

    /// 🛶️ Advances scanning, header, body or descriptor under a single original source work effect.
    pub fn advance<B: PackageAssetBytes + ?Sized>(
        &mut self,
        source: RetainedCloneRef<'_, B>,
        metadata: &ZipState,
        archive: &mut ZipAssetState,
        output: &mut ChunkRope,
        cx: &mut StepContext<'_>,
    ) -> Result<Option<AssetEntry>, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.scan.validate(source, cx)?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(None); }
        match self.phase {
            MemberPhase::Scan => {
                if self.scan.result.is_some() {
                    if let Some(digest) = self.scan.checked_result(source, cx)? {
                        self.phase = MemberPhase::Header(digest);
                    }
                } else {
                    self.scan.advance(source, cx)?;
                }
            }
            MemberPhase::Header(digest) => {
                let ready = with_asset_output(cx, |work| zip::asset_begin(archive, metadata, output, digest.sha256, digest.crc32, digest.length, work).map_err(output_error))?;
                if ready == Some(true) {
                    self.phase = if digest.length == 0 { MemberPhase::Finish } else { MemberPhase::Body { length: digest.length as usize, offset: 0 } };
                }
            }
            MemberPhase::Body { length, offset } => {
                let wrote = self.scan.replay_chunk(source, offset, cx, |bytes, work| zip::asset_data(archive, output, bytes, work))?;
                if let Some(count) = wrote {
                    let offset = offset + count;
                    self.phase = if offset == length { MemberPhase::Finish } else { MemberPhase::Body { length, offset } };
                }
            }
            MemberPhase::Finish => {
                if let Some(entry) = with_asset_output(cx, |work| zip::asset_finish(archive, output, work).map_err(output_error))?.flatten() {
                    self.phase = MemberPhase::Complete;
                    return Ok(Some(entry));
                }
            }
            MemberPhase::Complete => return Err(ValueError::invariant("package asset member is complete").into()),
        }
        Ok(None)
    }

    /// 🧹️ Retires source custody so the enclosing archive can discard any partial output.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.scan.close(cx)
    }
}

fn output_error(error: String) -> ValueError {
    ValueError::new(ValueRefusalKind::InvariantViolated, error)
}

fn with_asset_output<T>(
    cx: &mut StepContext<'_>,
    run: impl FnOnce(&mut OutputWork) -> Result<T, ValueError>,
) -> Result<Option<T>, OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let Some(((result, progress), work)) = cx.with_original_source_effect(grant, |_, effect| {
        let mut output = OutputWork::new(grant);
        let result = (|| {
            if !effect.performed(1)? { return Ok(None); }
            run(&mut output).map(Some)
        })();
        (result, output.receipt())
    })? else { return Ok(None); };
    cx.consume_work(work);
    cx.consume_retained(progress)?;
    Ok(result?)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "🧭️coordinator/🦀️.rs"]
pub mod coordinator;

#[path = "📚️payload/🦀️.rs"]
pub mod payload;
