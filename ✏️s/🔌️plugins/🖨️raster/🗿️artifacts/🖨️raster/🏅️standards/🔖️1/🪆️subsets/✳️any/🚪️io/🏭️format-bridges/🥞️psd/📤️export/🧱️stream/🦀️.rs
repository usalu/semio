//! 🧱️ Fully ordered Raw PSD bytes over retained snapshot and composite owners.
use super::{PsdMergedFrame, PsdMergedPlaneCursor, RasterPsdChannelTurn, RasterPsdRawChannelCursor, RasterPsdRawRecord, RasterPsdRawRecordCursor, RasterSnapshot};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_psd::PsdRawRgbFrames;

/// 📦️ The working buffer for one maximum-length editable layer record.
pub const RASTER_PSD_RECORD_BUFFER_BYTES: usize = 16_384;
const RECORD_WORK: u64 = 16_384;
const COPY_WORK: u64 = 4;
const MAXIMUM_COPY: usize = 4096;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage { Quote, Prefix, Records, Channels, Tail, Merge, Done }

/// 🛠️ Keeps no heap allocations beyond the caller's funded record buffer and source owners.
pub struct RasterPsdRawStream {
    stage: Stage,
    records: RasterPsdRawRecordCursor,
    frames: Option<PsdRawRgbFrames>,
    active: Option<RasterPsdRawRecord>,
    channels: RasterPsdRawChannelCursor,
    merged: Option<PsdMergedPlaneCursor>,
    offset: usize,
    written: u64,
    quota: u64,
}

fn fault(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, reason) }

impl RasterPsdRawStream {
    /// 🎟️ Starts preflight with the exact source and a maximum total unencoded size.
    pub fn new(snapshot: &RasterSnapshot, quota: u64) -> Result<Self, ValueError> {
        let records = RasterPsdRawRecordCursor::new(snapshot).map_err(|_| fault("raster.psd.export-profile"))?;
        Ok(Self { stage: Stage::Quote, records, frames: None, active: None, channels: Default::default(), merged: None, offset: 0, written: 0, quota })
    }

    /// 🖼️ Commits the merged plane phase to the calling compositor's completed RGBA frame.
    pub fn needs_composite(&self) -> bool { self.stage == Stage::Merge }
    /// 📨️ Whether the next turn can write bytes to the supplied page.
    pub fn writes_output(&self) -> bool {
        match self.stage {
            Stage::Quote | Stage::Done => false,
            Stage::Records | Stage::Channels => self.active.is_some(),
            _ => true,
        }
    }

    /// ⏱️ The existing localized export stage for the current Photoshop work.
    pub fn stage(&self) -> &'static str {
        match self.stage {
            Stage::Quote => "prepare",
            Stage::Merge => "composite",
            _ => "output",
        }
    }

    /// 🧾️ Becomes true once the final merged byte matches the preflight extent.
    pub fn done(&self) -> bool { self.stage == Stage::Done }

    /// 🪜️ Quotes one record or writes one bounded span of the file into a caller-owned page.
    pub fn advance(&mut self, snapshot: &RasterSnapshot, rgba: Option<&PsdMergedFrame<'_>>, scratch: &mut Vec<u8>, out: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RasterPsdChannelTurn>> {
        let before = effect.performed_work();
        let result = self.advance_step(snapshot, rgba, scratch, out, effect);
        let result = result.and_then(|turn| {
            let Some(turn) = turn else { return Ok(None); };
            self.written += turn.written as u64;
            if self.done() && self.frames.as_ref().is_none_or(|frames| self.written != frames.total_bytes) {
                return Err(fault("raster.psd.export-size-changed"));
            }
            Ok(Some(turn))
        });
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn advance_step(&mut self, snapshot: &RasterSnapshot, rgba: Option<&PsdMergedFrame<'_>>, scratch: &mut Vec<u8>, out: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RasterPsdChannelTurn>, ValueError> {
        self.records.validate_source(snapshot).map_err(|_| fault("raster.psd.source-changed"))?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
        let empty = |done| Some(RasterPsdChannelTurn { written: 0, done, progress: RetainedCloneProgress::default() });
        let reading_record = match self.stage {
            Stage::Quote => true,
            Stage::Records | Stage::Channels => self.active.is_none(),
            _ => false,
        };
        if reading_record {
            if scratch.capacity() < RASTER_PSD_RECORD_BUFFER_BYTES { return Err(fault("raster.psd.record-buffer")); }
            if effect.remaining_work_units()? < RECORD_WORK { return Ok(None); }
            if !effect.performed(RECORD_WORK)? { return Err(fault("raster.psd.work-limit")); }
            self.active = self.records.next_record(snapshot, scratch, RASTER_PSD_RECORD_BUFFER_BYTES).map_err(|_| fault("raster.psd.export-profile"))?;
            match self.stage {
                Stage::Quote if self.active.is_some() => { self.active = None; }
                Stage::Quote => {
                    let frames = self.records.frames(snapshot).map_err(|_| fault("raster.psd.export-profile"))?.ok_or_else(|| fault("raster.psd.record-plan"))?;
                    if frames.total_bytes > self.quota { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "raster.psd.output-quota")); }
                    self.frames = Some(frames);
                    self.stage = Stage::Prefix;
                }
                Stage::Records if self.active.is_none() => {
                    self.stage = Stage::Channels;
                    self.records = RasterPsdRawRecordCursor::new(snapshot).map_err(|_| fault("raster.psd.export-profile"))?;
                }
                Stage::Channels if self.active.is_none() => { self.stage = Stage::Tail; }
                _ => {}
            }
            return Ok(empty(false));
        }
        let bytes = match self.stage {
            Stage::Prefix => self.frames.as_ref().unwrap().prefix(),
            Stage::Records => scratch.as_slice(),
            Stage::Tail => self.frames.as_ref().unwrap().before_composite(),
            Stage::Channels => {
                let turn = self.channels.advance(snapshot, self.active.as_ref().unwrap(), out, effect).result?;
                return Ok(turn.map(|mut turn| {
                    if turn.done {
                        self.active = None;
                        self.channels = Default::default();
                        turn.done = false;
                    }
                    turn
                }));
            }
            Stage::Merge => {
                let Some(rgba) = rgba else { return Ok(None); };
                if (rgba.width, rgba.height) != (snapshot.canvas.width, snapshot.canvas.height) { return Err(fault("raster.psd.composite-extent")); }
                if self.merged.is_none() { self.merged = Some(PsdMergedPlaneCursor::new(rgba)?); }
                let turn = self.merged.as_mut().unwrap().advance(rgba, out, effect).result?;
                if turn.as_ref().is_some_and(|turn| turn.done) { self.stage = Stage::Done; }
                return Ok(turn);
            }
            Stage::Done => return Ok(empty(true)),
            Stage::Quote => unreachable!(),
        };
        let available = (effect.remaining_work_units()? / COPY_WORK) as usize;
        let count = (bytes.len() - self.offset).min(available).min(out.len()).min(grant.maximum_copy_bytes).min(MAXIMUM_COPY);
        if count == 0 { return Ok(None); }
        if !effect.performed(count as u64 * COPY_WORK)? { return Err(fault("raster.psd.work-limit")); }
        out[..count].copy_from_slice(&bytes[self.offset..self.offset + count]);
        self.offset += count;
        if self.offset == bytes.len() {
            self.offset = 0;
            match self.stage {
                Stage::Prefix => {
                    self.records = RasterPsdRawRecordCursor::new(snapshot).map_err(|_| fault("raster.psd.export-profile"))?;
                    self.stage = Stage::Records;
                }
                Stage::Records => self.active = None,
                Stage::Tail => self.stage = Stage::Merge,
                _ => unreachable!(),
            }
        }
        Ok(Some(RasterPsdChannelTurn { written: count, done: false, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() } }))
    }
}
