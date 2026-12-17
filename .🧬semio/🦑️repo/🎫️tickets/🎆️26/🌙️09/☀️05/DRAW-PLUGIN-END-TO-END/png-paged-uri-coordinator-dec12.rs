//! 🧵️ Builds page-backed PNG data URIs with funded source and destination custody.

use semio_framework_value::{
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress,
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    ValueRefusalKind, paged::PagedBytes, retained_clone::{RetainedCloneClose, retained_clone_grant_admits},
};
use semio_framework_value_persistent::list::{PagedByteOwnedAppend, PagedByteOwnedCursor, PagedListReservationOutcome};
use std::mem::{ManuallyDrop, size_of};
use super::original_work::reservation_failure;

type Bytes = PagedBytes<{ usize::MAX }>;
type Reader = PagedByteOwnedCursor<{ usize::MAX }>;
type Writer = PagedByteOwnedAppend<{ usize::MAX }>;
const PREFIX: &[u8] = b"data:image/png;base64,";
const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const WINDOW: usize = 192;
const ASCII_WINDOW: usize = WINDOW / 3 * 4;
const INDEX: usize = size_of::<usize>();

fn fault(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct UriData { source: Bytes, output: Bytes }

/// 🧾️ Independently retired ASCII pages.
#[derive(semio_framework_value::RetireOwned)]
pub struct PagedPngDataUri { bytes: Bytes }

impl PagedPngDataUri {
    pub fn bytes(&self) -> &Bytes { &self.bytes }
    pub fn len(&self) -> usize { self.bytes.len() }
    pub fn is_empty(&self) -> bool { self.bytes.is_empty() }
}

#[derive(Clone, Copy)]
enum Turn { Reserve, BeginWrite, Write, EndWrite, BeginRead, Read, EndRead }

/// 🪢️ Holds the exact PNG source and reserved output pages until their funded transfer.
pub struct PagedPngUriWork {
    data: ManuallyDrop<Option<UriData>>,
    close: RetainedCloneClose,
    reader: Option<Reader>,
    writer: Option<Writer>,
    input: [u8; WINDOW],
    input_len: usize,
    encoded_at: usize,
    read: usize,
    source_len: usize,
    extent: usize,
    at: usize,
    closing: bool,
}

impl PagedPngUriWork {
    pub fn new(source: Bytes, maximum: usize) -> Result<Self, (ValueError, Bytes)> {
        let source_len = source.len();
        let extent = source_len.checked_add(2).and_then(|n| n.checked_div(3))
            .and_then(|n| n.checked_mul(4)).and_then(|n| n.checked_add(PREFIX.len()));
        let Some(extent) = extent else { return Err((fault("png.paged-uri-extent-overflow"), source)); };
        if extent > maximum { return Err((fault("png.paged-uri-output-limit"), source)); }
        Ok(Self {
            data: ManuallyDrop::new(Some(UriData { source, output: Bytes::default() })),
            close: Default::default(), reader: None, writer: None,
            input: [0; WINDOW], input_len: 0, encoded_at: 0, read: 0, source_len, extent, at: 0,
            closing: false,
        })
    }

    pub fn output_ready(&self) -> bool {
        !self.closing && self.at == self.extent && self.reader.is_none() && self.writer.is_none()
            && self.data.as_ref().is_some_and(|data| data.output.len() == self.extent)
    }

    fn output_pending(&self) -> bool {
        self.at < PREFIX.len() || self.input_len == WINDOW || (self.input_len != 0 && self.read == self.source_len)
    }

    fn writer_turn(&self) -> Option<Turn> {
        self.writer.as_ref().map(|cursor| if cursor.ready() { Turn::EndWrite } else { Turn::Write })
    }

    fn reader_turn(&self) -> Option<Turn> {
        self.reader.as_ref().map(|cursor| if cursor.ready() { Turn::EndRead } else { Turn::Read })
    }

    fn next_turn(&self) -> Result<Option<Turn>, ValueError> {
        if self.at == self.extent {
            return Ok(self.writer_turn().or_else(|| self.reader_turn()));
        }
        if self.output_pending() {
            if let Some(turn) = self.writer_turn() { return Ok(Some(turn)); }
            let data = self.data.as_ref().ok_or_else(|| fault("png.paged-uri-missing"))?;
            return Ok(Some(if data.output.cold_free_slots() == 0 { Turn::Reserve } else { Turn::BeginWrite }));
        }
        Ok(Some(self.reader_turn().unwrap_or(Turn::BeginRead)))
    }

    fn quote(&self, turn: Turn) -> Result<(RetirementDemand, usize), ValueError> {
        let (mut demand, extra) = match turn {
            Turn::Reserve => (self.data.as_ref().ok_or_else(|| fault("png.paged-uri-missing"))?.output.byte_backing_demand()?, 0),
            Turn::BeginWrite => (Writer::birth_demand(), size_of::<Option<Writer>>()),
            Turn::EndWrite => (Writer::take_demand(), size_of::<Option<Writer>>()),
            Turn::BeginRead => (Reader::birth_demand(), size_of::<Option<Reader>>()),
            Turn::EndRead => (Reader::take_demand(), size_of::<Option<Reader>>()),
            Turn::Write => {
                let cursor = self.writer.as_ref().expect("selected output cursor");
                let extra = if cursor.writable()? == 0 { 0 } else { 3 * INDEX + size_of::<bool>() };
                (cursor.demand()?, extra)
            }
            Turn::Read => (self.reader.as_ref().expect("selected input cursor").demand()?, 2 * INDEX),
        };
        demand.copy_bytes = demand.copy_bytes.checked_add(extra)
            .ok_or_else(|| fault("png.paged-uri-copy-overflow"))?;
        Ok((demand, extra))
    }

    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !(1..=32768).contains(&body) || self.closing {
            return Err(fault("png.paged-uri-inactive"));
        }
        let turn = self.next_turn()?.ok_or_else(|| fault("png.paged-uri-inactive"))?;
        self.quote(turn).map(|(demand, _)| demand)
    }

    fn write_step(&mut self, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<RetainedCloneProgress, ValueError>
    {
        let cursor = self.writer.as_mut().expect("selected output cursor");
        let writable = cursor.writable()?;
        if writable == 0 {
            return cursor.step(&[], effect).map(|(progress, _)| progress);
        }
        let minimum = cursor.demand()?.copy_bytes;
        let copy = effect.grant().maximum_copy_bytes - (minimum - 1);
        let work = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
        let limit = writable.min(copy).min(work).min(self.extent - self.at);
        if self.at < PREFIX.len() {
            let count = (PREFIX.len() - self.at).min(limit);
            let (progress, written) = cursor.step(&PREFIX[self.at..self.at + count], effect)?;
            self.at += written;
            if self.at == self.extent { cursor.finish(); }
            return Ok(progress);
        }
        let size = self.input_len.div_ceil(3) * 4;
        let count = (size - self.encoded_at).min(limit);
        let mut ascii = [0; ASCII_WINDOW];
        for (byte, offset) in ascii.iter_mut().zip(self.encoded_at..self.encoded_at + count) {
            let group = offset / 4 * 3;
            let source = &self.input[group..self.input_len.min(group + 3)];
            let number = (usize::from(source[0]) << 16)
                | (usize::from(*source.get(1).unwrap_or(&0)) << 8)
                | usize::from(*source.get(2).unwrap_or(&0));
            *byte = match offset % 4 {
                0 => ALPHABET[number >> 18],
                1 => ALPHABET[(number >> 12) & 63],
                2 if source.len() > 1 => ALPHABET[(number >> 6) & 63],
                3 if source.len() > 2 => ALPHABET[number & 63],
                _ => b'=',
            };
        }
        let (progress, written) = cursor.step(&ascii[..count], effect)?;
        self.at += written;
        self.encoded_at += written;
        if self.encoded_at == size { self.input_len = 0; self.encoded_at = 0; }
        if self.at == self.extent { cursor.finish(); }
        Ok(progress)
    }

    fn one(&mut self, turn: Turn, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<RetainedCloneProgress, ValueError>
    {
        let (demand, extra) = self.quote(turn)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand)
            || effect.remaining_work_units()? == 0 {
            return Ok(Default::default());
        }
        let mut child = effect.nested(RetainedCloneGrant {
            maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant
        });
        let data = self.data.as_mut().ok_or_else(|| fault("png.paged-uri-missing"))?;
        let mut progress = match turn {
            Turn::Reserve => match data.output.retained_bytes_mut().reserve_one_funded(&mut child).result.map_err(reservation_failure)? {
                PagedListReservationOutcome::Denied => Default::default(),
                PagedListReservationOutcome::Ready(progress) => progress,
            },
            Turn::BeginWrite => {
                let (cursor, progress) = Writer::begin(data.output.retained_bytes_mut(), &mut child)?;
                if cursor.is_some() { self.writer = cursor; }
                progress
            }
            Turn::BeginRead => {
                let (cursor, progress) = Reader::begin(data.source.retained_bytes_mut(), &mut child)?;
                if cursor.is_some() { self.reader = cursor; }
                progress
            }
            Turn::EndWrite => {
                let (returned, progress) = self.writer.as_mut().expect("selected output cursor")
                    .return_into(data.output.retained_bytes_mut(), &mut child)?;
                if returned { self.writer = None; }
                progress
            }
            Turn::EndRead => {
                let (returned, progress) = self.reader.as_mut().expect("selected input cursor")
                    .return_into(data.source.retained_bytes_mut(), &mut child)?;
                if returned { self.reader = None; }
                progress
            }
            Turn::Write => self.write_step(&mut child)?,
            Turn::Read => {
                let (progress, copied) = self.reader.as_mut().expect("selected input cursor")
                    .step(&mut self.input[self.input_len..], &mut child)?;
                self.input_len += copied;
                self.read += copied;
                progress
            }
        };
        if progress != RetainedCloneProgress::default() { progress.copied_bytes += extra; }
        Ok(progress)
    }

    pub fn advance(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.demands(body)?;
        let grant = effect.grant();
        let mut total = RetainedCloneProgress::default();
        for _ in 0..body {
            let Some(turn) = self.next_turn()? else { break; };
            let remaining = RetainedCloneGrant {
                maximum_items: grant.maximum_items - total.copied_items,
                maximum_copy_bytes: grant.maximum_copy_bytes - total.copied_bytes,
                maximum_capacity_bytes: grant.maximum_capacity_bytes - total.retained_capacity_bytes,
                maximum_release_bytes: grant.maximum_release_bytes - total.released_bytes,
                maximum_depth: grant.maximum_depth,
            };
            let progress = self.one(turn, &mut effect.nested(remaining)).map_err(|error| {
                let progress = total.saturating_add(error.retained_progress());
                error.with_retained_progress(progress)
            })?;
            if progress == RetainedCloneProgress::default() { break; }
            total = total.checked_add(progress)?;
            if effect.actual().is_some() { break; }
        }
        Ok(if self.output_ready() { RetainedCloneStep::Complete(total) } else { RetainedCloneStep::Progress(total) })
    }

    pub fn take_output(&mut self, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(PagedPngDataUri, RetainedCloneProgress)>> {
        if !self.output_ready() {
            return RetainedWorkOutcome { result: Err(fault("png.paged-uri-output-unavailable")), work: 0 };
        }
        let bytes = size_of::<Bytes>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes {
            return RetainedWorkOutcome { result: Ok(None), work: 0 };
        }
        let bytes = std::mem::take(&mut self.data.as_mut().expect("ready URI owns output").output);
        RetainedWorkOutcome { result: Ok(Some((PagedPngDataUri { bytes }, RetainedCloneProgress {
            copied_items: 1, copied_bytes: size_of::<Bytes>(), ..Default::default()
        }))), work: 1 }
    }

    pub fn cancel(&mut self) {
        self.closing = true;
        if let Some(reader) = self.reader.as_mut() { reader.cancel(); }
        if let Some(writer) = self.writer.as_mut() { writer.finish(); }
    }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(turn) = self.writer_turn().or_else(|| self.reader_turn()) {
            return self.quote(turn).map(|(demand, _)| demand);
        }
        self.close.next_owner_demands::<UriData>(self.data.is_some(), &None, body)
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: Err(fault("png.paged-uri-close-intent-required").into()), work: 0
            });
        }
        if let Some(turn) = self.writer_turn().or_else(|| self.reader_turn()) {
            let before = effect.performed_work();
            let result = self.one(turn, effect).map(RetainedCloneStep::Progress).map_err(Into::into);
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() - before });
        }
        if !self.close.is_empty() { return self.close.step_granted(body, effect); }
        let turn = self.close.begin_granted(&mut self.data, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome {
            result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            work: turn.work,
        })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.reader.is_none() && self.writer.is_none() && self.data.is_none() && self.close.is_empty()
    }
}

impl Drop for PagedPngUriWork {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "paged PNG URI roots require funded close");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.data); } }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
