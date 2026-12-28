//! 🧵️ Resumable ZIP expansion over one immutable archive.

use super::*;
use std::mem::size_of;
use semio_s_artifact_stdio_deflate::archive_member::{InflateRunBudget, RetainedInflateCloseStep, ZipEntryDecoder};

const BATCH: usize = 8192;
const MAXIMUM_FIELD_BYTES: usize = u16::MAX as usize;

/// ♻️ Dynamic storage remaining after the member inflater has been retired.
pub type ZipExpansionStorage = (Option<String>, Option<ZipEntry>, Vec<ZipEntry>, Vec<bool>, Option<ZipSnapshot>);

#[derive(Clone, Copy, Debug, Default)]
pub struct ZipExpansionGrant {
    pub work: u64,
    pub copy_bytes: usize,
    pub capacity_bytes: usize,
    pub release_bytes: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZipExpansionReceipt {
    pub work: u64,
    pub copied_bytes: usize,
    pub allocated_bytes: usize,
    pub released_bytes: usize,
    pub complete: bool,
}

struct Member {
    plan: ZipEntryPlan,
    retain: bool,
    data: Vec<u8>,
    decoder: ZipEntryDecoder,
    complete: bool,
}

/// 🗂️ Advances directory discovery, one member at a time, and final archive validation on separate turns.
/// Active inflater history must be closed before abandoning the expansion.
pub struct ZipExpansion {
    input_length: usize,
    maximum_entries: usize,
    maximum_expanded: usize,
    locator: Option<ZipDirectoryLocator>,
    directory: Option<ZipMemberCursor>,
    member: Option<Member>,
    entries: Vec<ZipEntry>,
    retained: Vec<bool>,
    ready: Option<ZipSnapshot>,
    complete: bool,
    last_failed_allocation: usize,
    progress: ZipDecodeProgress,
}

impl ZipExpansion {
    /// 📏️ Starts with no expanded allocation and an exact source extent.
    pub fn new(input_length: usize, maximum_entries: usize, maximum_expanded: usize) -> Result<Self, ZipError> {
        Ok(Self {
            input_length, maximum_entries, maximum_expanded, locator: Some(ZipDirectoryLocator::new(input_length)?),
            directory: None, member: None, entries: Vec::new(), retained: Vec::new(),
            ready: None, complete: false, last_failed_allocation: 0, progress: ZipDecodeProgress::default(),
        })
    }

    pub fn progress(&self) -> ZipDecodeProgress { self.progress }

    /// 🧾️ Reports bytes retained by a failing inflater reservation.
    pub fn last_failed_allocation(&self) -> usize { self.last_failed_allocation }

    /// 📸️ Borrows the verified archive until the caller retires the expansion.
    pub fn snapshot(&self) -> Option<&ZipSnapshot> { self.ready.as_ref() }

    /// 💾️ Quotes retained member payload and inflater history capacity separately.
    pub fn next_capacity(&self) -> usize {
        if let Some(member) = self.member.as_ref() {
            if member.complete { return 0; }
            return if member.retain && member.data.capacity() < member.plan.uncompressed_size {
                member.plan.uncompressed_size
            } else {
                member.decoder.next_allocation_bytes().unwrap_or(0)
            };
        }
        if let Some(locator) = self.locator.as_ref() {
            return locator.located.map_or(0, |at| {
                let comment = self.input_length - at - 22;
                comment.saturating_mul(8).saturating_add(32).saturating_add(
                    self.maximum_entries.min(self.input_length / 46).saturating_mul(size_of::<ZipEntry>() + size_of::<bool>()),
                )
            });
        }
        if let Some(directory) = self.directory.as_ref() {
            if directory.has_next_entry() {
                return self.input_length.min(MAXIMUM_FIELD_BYTES * 5).saturating_mul(24).saturating_add(512);
            }
            return STDIO_ZIP_DOCUMENT_SCHEMA.len();
        }
        0
    }

    /// ⛽️ Quotes the copy floor for one decoding action on the current member.
    pub fn next_copy(&self) -> usize {
        let Some(member) = self.member.as_ref() else { return 0; };
        member.decoder.next_step_budget(
            member.decoder.compressed_read() < member.plan.payload.len(), true, usize::from(member.retain), 0,
        ).map_or(0, |budget| budget.copy_bytes)
    }

    /// ♻️ Quotes a physical history release once the decoder reaches its retirement frontier.
    pub fn next_release(&self) -> usize {
        self.member.as_ref().and_then(|member| member.decoder.next_release_bytes()).unwrap_or(0)
    }

    /// ▶️ Executes one stage or a bounded batch of decoding actions. Provisional member bytes stay private.
    pub fn advance(&mut self, data: &[u8], grant: ZipExpansionGrant, keep: &dyn Fn(&str) -> bool, current: &mut dyn FnMut() -> bool) -> Result<ZipExpansionReceipt, ZipError> {
        self.last_failed_allocation = 0;
        if data.len() != self.input_length { return Err(ZipError::Malformed("archive extent changed during expansion".into())); }
        if self.complete { return Ok(ZipExpansionReceipt { complete: true, ..Default::default() }); }
        if grant.work == 0 || !current() { return Ok(ZipExpansionReceipt::default()); }
        let capacity = self.next_capacity();
        if capacity > grant.capacity_bytes { return Ok(ZipExpansionReceipt::default()); }
        if let Some(locator) = self.locator.as_mut() {
            if locator.located.is_none() {
                let (work, _) = locator.advance(data, grant.work.min(BATCH as u64) as usize)?;
                locator.offset()?;
                return Ok(ZipExpansionReceipt { work: work as u64, ..Default::default() });
            }
            let directory = locator.directory(data)?.ok_or_else(|| ZipError::Malformed("missing ZIP directory".into()))?;
            validate_zip_comment(&directory.comment, directory.comment_utf8)?;
            let cursor = ZipMemberCursor::new(directory, self.input_length, self.maximum_entries, self.maximum_expanded)?;
            self.progress.total_entries = cursor.entry_count();
            let mut entries = Vec::new();
            let mut retained = Vec::new();
            entries.try_reserve_exact(cursor.entry_count()).map_err(|error| ZipError::Malformed(error.to_string()))?;
            retained.try_reserve_exact(cursor.entry_count()).map_err(|error| ZipError::Malformed(error.to_string()))?;
            let allocated_bytes = cursor.comment_capacity() + entries.capacity() * size_of::<ZipEntry>() + retained.capacity() * size_of::<bool>();
            self.entries = entries;
            self.retained = retained;
            self.directory = Some(cursor);
            self.locator = None;
            return Ok(ZipExpansionReceipt { work: 1, allocated_bytes, ..Default::default() });
        }
        if self.member.is_some() {
            return self.advance_member(data, grant, current);
        }
        let directory = self.directory.as_mut().ok_or_else(|| ZipError::Malformed("missing ZIP member cursor".into()))?;
        if let Some(plan) = directory.next_entry(data)? {
            validate_zip_entry_headers(&plan.name, &plan.metadata)?;
            let decoder = ZipEntryDecoder::from_index(plan.payload.clone(), plan.metadata.compression_method, plan.uncompressed_size, plan.crc, self.maximum_expanded)
                .map_err(|error| ZipError::Malformed(format!("{}: {error:?}", plan.name)))?;
            let allocated_bytes = metadata_capacity(&plan);
            self.member = Some(Member { retain: keep(&plan.name), plan, data: Vec::new(), decoder, complete: false });
            return Ok(ZipExpansionReceipt { work: 1, allocated_bytes, ..Default::default() });
        } else {
            directory.validate_shape(self.entries.len())?;
            super::super::encode::validate_zip_names(&self.entries)?;
            self.ready = Some(self.directory.take().unwrap().into_snapshot(std::mem::take(&mut self.entries)));
            self.complete = true;
        }
        Ok(ZipExpansionReceipt {
            work: 1,
            allocated_bytes: self.ready.as_ref().map_or(0, |snapshot| snapshot.schema.capacity()),
            complete: self.complete,
            ..Default::default()
        })
    }

    fn advance_member(&mut self, data: &[u8], grant: ZipExpansionGrant, current: &mut dyn FnMut() -> bool) -> Result<ZipExpansionReceipt, ZipError> {
        let capacity = self.next_capacity();
        let member = self.member.as_mut().unwrap();
        if member.complete {
            if !member.decoder.terminal_is_empty() { return Ok(self.close_member_step(grant.release_bytes)); }
            let member = self.member.take().unwrap();
            self.entries.push(ZipEntry { name: member.plan.name, metadata: member.plan.metadata, data: member.data });
            self.retained.push(member.retain);
            self.progress.completed_entries += 1;
            return Ok(ZipExpansionReceipt { work: 1, ..Default::default() });
        }
        if capacity != 0 {
            if capacity > grant.capacity_bytes { return Ok(ZipExpansionReceipt::default()); }
            let allocated = if member.retain && member.data.capacity() < member.plan.uncompressed_size {
                member.data.try_reserve_exact(member.plan.uncompressed_size)
                    .map_err(|error| ZipError::Malformed(error.to_string()))?;
                member.data.capacity()
            } else {
                match member.decoder.reserve_history(grant.capacity_bytes) {
                    Ok(step) => step.allocated_bytes,
                    Err(error) => {
                        self.last_failed_allocation = error.allocated_bytes;
                        return Err(ZipError::Malformed(error.reason.into()));
                    }
                }
            };
            return Ok(ZipExpansionReceipt { work: 1, allocated_bytes: allocated, ..Default::default() });
        }
        let mut output = [0; BATCH];
        let range = member.decoder.data_range();
        let source = &data[range.start + member.decoder.compressed_read()..range.end];
        let budget = InflateRunBudget {
            actions: BATCH, work: grant.work,
            copy_bytes: grant.copy_bytes, copy_overhead: usize::from(member.retain), read_work: 0,
        };
        let (step, result) = member.decoder.advance(source, true, &mut output, budget, current);
        result.map_err(|error| ZipError::Malformed(format!("{}: {error:?}", member.plan.name)))?;
        if member.retain { member.data.extend_from_slice(&output[..step.written]); }
        self.progress.expanded_bytes += step.written;
        member.complete = step.done;
        Ok(ZipExpansionReceipt { work: step.work, copied_bytes: step.copy_bytes, ..Default::default() })
    }

    /// 🛑️ Closes the active inflater before its caller releases the partial archive owner.
    pub fn close_member_step(&mut self, maximum_release: usize) -> ZipExpansionReceipt {
        let Some(member) = self.member.as_mut() else { return ZipExpansionReceipt::default(); };
        if member.decoder.terminal_is_empty() { return ZipExpansionReceipt::default(); }
        match member.decoder.close_step(1, maximum_release) {
            RetainedInflateCloseStep::Complete => ZipExpansionReceipt { work: 1, ..Default::default() },
            RetainedInflateCloseStep::Pending { released_items, released_bytes } => ZipExpansionReceipt {
                work: released_items as u64, released_bytes, ..Default::default()
            },
        }
    }

    pub fn decoder_is_retired(&self) -> bool {
        self.member.as_ref().is_none_or(|member| member.decoder.terminal_is_empty())
    }

    /// 📤️ Transfers a fully validated archive after its last inflater has been retired.
    pub fn take_snapshot(&mut self) -> Option<ZipSnapshot> {
        let mut snapshot = self.ready.take()?;
        let mut retained = self.retained.drain(..);
        snapshot.entries.retain(|_| retained.next() == Some(true));
        Some(snapshot)
    }

    /// ♻️ Moves all dynamic owners back to the caller after the active inflater has closed.
    pub fn into_storage(self) -> ZipExpansionStorage {
        assert!(self.decoder_is_retired(), "ZIP expansion storage requires a retired decoder");
        let partial = self.member.map(|member| ZipEntry { name: member.plan.name, metadata: member.plan.metadata, data: member.data });
        (self.directory.map(ZipMemberCursor::take_comment), partial, self.entries, self.retained, self.ready)
    }
}

fn metadata_capacity(plan: &ZipEntryPlan) -> usize {
    fn extras(fields: &Vec<ZipExtraField>) -> usize {
        fields.capacity() * size_of::<ZipExtraField>() + fields.iter().map(|field| field.data.capacity()).sum::<usize>()
    }
    let local = &plan.metadata.local;
    let central = &plan.metadata.central;
    plan.name.capacity() + central.comment.capacity() +
        extras(&local.extra_fields) + extras(&central.extra_fields) +
        [local.unicode_path_legacy_name.as_ref(), central.unicode_path_legacy_name.as_ref(), central.unicode_comment_legacy.as_ref()]
            .into_iter().flatten().map(Vec::capacity).sum::<usize>()
}

/// 🧪️ Runs the resumable decoder for a caller that owns a native cancellation checkpoint.
pub fn expand_zip_selected(
    data: &[u8], maximum_entries: usize, maximum_expanded: usize,
    keep: &dyn Fn(&str) -> bool, checkpoint: &mut dyn FnMut(ZipDecodeProgress) -> bool,
) -> Result<ZipSnapshot, ZipError> {
    let mut expansion = ZipExpansion::new(data.len(), maximum_entries, maximum_expanded)?;
    let result = loop {
        if !checkpoint(expansion.progress()) { break Err(ZipError::Malformed("ZIP decoding cancelled".into())); }
        let grant = ZipExpansionGrant { work: 32 * 1024, copy_bytes: 64 * 1024, capacity_bytes: expansion.next_capacity(), release_bytes: expansion.next_release() };
        match expansion.advance(data, grant, keep, &mut || true) {
            Ok(step) if step.complete => {
                if !checkpoint(expansion.progress()) { break Err(ZipError::Malformed("ZIP decoding cancelled".into())); }
                break expansion.take_snapshot().ok_or_else(|| ZipError::Malformed("ZIP expansion lost its completed archive".into()));
            }
            Ok(step) if step == ZipExpansionReceipt::default() => break Err(ZipError::Malformed("ZIP expansion could not advance".into())),
            Ok(_) => {}
            Err(error) => break Err(error),
        }
    };
    while !expansion.decoder_is_retired() { expansion.close_member_step(usize::MAX); }
    result
}
