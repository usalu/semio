//! 🏃️ The hot actions of the PNG decoder. One action moves a run of at most [`RUN`] bytes or pixels,
//! less when the turn's work runs short; a turn performs as many as its grant and time allow. See
//! [`super`].

use super::*;

/// 📏️ The most bytes or pixels one action moves: a few microseconds, so the actions a turn grants
/// move whole images and the time between two cancellation checks stays short.
const RUN: usize = 32_768;

/// 🧾️ What one batch performed; `copy_bytes` and `work` are the sums over its actions.
#[derive(Default)]
pub(super) struct Batch {
    pub(super) items: usize,
    pub(super) copy_bytes: usize,
    pub(super) work: u64,
    pub(super) failure: Option<PngDecodeError>,
}

impl<S: ByteReadSource + RetireOwned> PngDecodeJob<S> {
    /// ⏩️ Runs the current step as a batch where it is a hot one; `None` leaves it to the single step.
    pub(super) fn batch(&mut self, left: InflateRunBudget, maximum_depth: usize, continue_work: &mut dyn FnMut() -> bool) -> Result<Option<Batch>, PngDecodeError> {
        if !matches!(self.phase, "chunks" | "inflating" | "filtering" | "pixels") || self.pending_range_allocation() || self.pending_paged_output_allocation() || self.next_depth_demand()? > maximum_depth {
            return Ok(None);
        }
        let batch = match self.phase {
            "chunks" => self.checksum_batch(left, continue_work),
            "pixels" if self.paged_output.is_none() => self.pixel_batch(left, continue_work),
            "filtering" => self.filter_batch(left, continue_work),
            "inflating" => self.inflate_batch(left, continue_work),
            _ => Batch::default(),
        };
        Ok((batch.items != 0).then_some(batch))
    }

    fn checksum_batch(&mut self, left: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> Batch {
        let mut batch = Batch::default();
        let Some(chunk) = self.chunk.as_mut() else { return batch };
        let (copy_bytes, price) = (32 + size_of::<Chunk>(), 1 + self.source_work);
        while chunk.at < chunk.end && batch.items < left.actions && copy_bytes <= left.copy_bytes - batch.copy_bytes {
            let Some(fragment) = self.source.contiguous_fragment(chunk.at) else { break };
            let count = fragment.len().min(chunk.end - chunk.at).min(RUN).min(usize::try_from((left.work - batch.work) / price).unwrap_or(usize::MAX));
            if count == 0 || !continue_work() {
                break;
            }
            chunk.crc = crc32_update(chunk.crc, &fragment[..count]);
            chunk.at += count;
            self.bytes = chunk.at;
            batch.items += 1;
            batch.copy_bytes += copy_bytes;
            batch.work += count as u64 * price;
        }
        batch
    }

    fn filter_batch(&mut self, left: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> Batch {
        let mut batch = Batch::default();
        while self.phase == "filtering" && batch.items < left.actions && 32 <= left.copy_bytes - batch.copy_bytes {
            let count = (self.row_bytes - self.column).min(RUN).min(usize::try_from(left.work - batch.work).unwrap_or(usize::MAX));
            if count == 0 || !continue_work() { break; }
            self.filter_span(count);
            batch.items += 1;
            batch.copy_bytes += 32;
            batch.work += count as u64;
        }
        batch
    }

    pub(super) fn filter_span(&mut self, count: usize) {
        let end = self.column + count;
        let previous = (self.row != 0).then(|| &self.previous[..self.row_bytes]);
        unfilter_range(self.filter, &mut self.current[..self.row_bytes], previous, self.bpp, self.column, end);
        self.column = end;
        if end == self.row_bytes { self.phase = "pixels"; self.column = 0; }
    }

    fn pixel_batch(&mut self, left: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> Batch {
        let mut batch = Batch::default();
        while self.phase == "pixels" && batch.items < left.actions && 32 <= left.copy_bytes - batch.copy_bytes {
            let count = (self.pass_width - self.column).min(RUN).min(usize::try_from(left.work - batch.work).unwrap_or(usize::MAX));
            if count == 0 || !continue_work() {
                break;
            }
            batch.items += 1;
            batch.copy_bytes += 32;
            batch.work += count as u64;
            if let Err((_, error)) = self.pixel_span(count) {
                batch.failure = Some(error);
                break;
            }
        }
        batch
    }

    /// 🎨️ Converts `count` pixels of the current row into the dense output; a failure names the
    /// pixel within the span.
    fn pixel_span(&mut self, count: usize) -> Result<(), (usize, PngDecodeError)> {
        let header = self.header.as_ref().expect("a row has a header");
        let row = self.sy as usize + self.row * self.dy as usize;
        let start = (row * header.width as usize + self.sx as usize + self.column * self.dx as usize) * 4;
        let direct = header.bit_depth == 8 && self.dx == 1 && (header.color_type == 6 || header.color_type == 2 && self.rgb_trans.is_none());
        if direct && header.color_type == 6 {
            self.output.pixels[start..start + count * 4].copy_from_slice(&self.current[self.column * 4..(self.column + count) * 4]);
        } else if direct {
            for (output, input) in self.output.pixels[start..start + count * 4].chunks_exact_mut(4).zip(self.current[self.column * 3..(self.column + count) * 3].chunks_exact(3)) {
                output.copy_from_slice(&[input[0], input[1], input[2], 255]);
            }
        } else {
            for offset in 0..count {
                let rgba = self.pixel_at(self.column + offset).map_err(|error| (offset, error))?;
                let at = start + offset * self.dx as usize * 4;
                self.output.pixels[at..at + 4].copy_from_slice(&rgba);
                self.pixels += 1;
            }
        }
        if direct {
            self.pixels += count;
        }
        self.finish_pixels(count);
        Ok(())
    }

    fn inflate_batch(&mut self, left: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> Batch {
        let dense = self.paged_output.is_none();
        let raster_ready = if dense { self.output.pixels.len() >= self.total_pixels * 4 } else { self.paged_output.as_ref().is_some_and(|output| output.samples.len() >= self.total_pixels) };
        if !raster_ready {
            return if dense { self.clear_batch(left, continue_work) } else { Batch::default() };
        }
        if self.current.len() < self.stride || self.previous.len() < self.stride || self.z_header_length < 2 || self.pass_width == 0 {
            return Batch::default();
        }
        let mut batch = Batch::default();
        while self.phase == "inflating" && !self.stream_done && batch.items < left.actions {
            let Some(row_at) = self.row_at else { break };
            let Some(inflater) = self.inflater.as_mut() else { break };
            if inflater.next_retained_allocation_bytes().is_some() {
                break;
            }
            let Some(&(_, end)) = self.ranges.get(self.range) else { break };
            let copy_bytes = 32 + inflater.0.next_advance_copy_byte_demand();
            if copy_bytes > left.copy_bytes - batch.copy_bytes || !continue_work() {
                break;
            }
            let compressed = self.z_length - 4 - self.z_at;
            let available = compressed.min(end - self.range_at);
            let fragment = if available == 0 { &[] as &[u8] } else { self.source.contiguous_fragment(self.range_at).map_or(&[] as &[u8], |bytes| &bytes[..bytes.len().min(available).min(RUN)]) };
            let read_work = self.source_work + self.ranges.get_source_work_demand(self.range).unwrap_or(0) + self.ranges.get_source_work_demand(self.range + 1).unwrap_or(0);
            let output = &mut self.current[row_at..self.row_bytes.min(row_at + RUN)];
            let budget = InflateRunBudget { actions: usize::MAX, copy_bytes: usize::MAX, copy_overhead: 0, work: left.work - batch.work, read_work };
            let (run, result) = inflater.0.advance_run(&mut self.pending, fragment, fragment.len() == compressed, output, budget, &mut || true);
            if run.actions == 0 {
                break;
            }
            self.range_at += run.read;
            self.z_at += run.read;
            batch.items += 1;
            batch.copy_bytes += copy_bytes;
            batch.work += run.work;
            if run.written != 0 {
                self.row_arrived(run.written);
            }
            if result.is_err() {
                batch.failure = Some(invalid("Invalid PNG DEFLATE stream"));
                break;
            } else if run.done {
                batch.failure = self.finish_stream().err();
                break;
            }
        }
        batch
    }

    /// 🧽️ Clears the dense output in runs.
    fn clear_batch(&mut self, left: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> Batch {
        let mut batch = Batch::default();
        while self.output.pixels.len() < self.total_pixels * 4 && batch.items < left.actions && 64 <= left.copy_bytes - batch.copy_bytes {
            let count = (self.total_pixels * 4 - self.output.pixels.len()).min(RUN).min(usize::try_from((left.work - batch.work).saturating_sub(1)).unwrap_or(usize::MAX));
            if count == 0 || !continue_work() {
                break;
            }
            self.output.pixels.resize(self.output.pixels.len() + count, 0);
            batch.items += 1;
            batch.copy_bytes += 64;
            batch.work += count as u64 + 1;
        }
        batch
    }

    /// 🧵️ Takes `count` bytes just written at the row cursor into the checksum and, when the row is
    /// whole, reverses its filter.
    pub(super) fn row_arrived(&mut self, count: usize) {
        let at = self.row_at.expect("a row is open");
        self.raw_bytes += count;
        self.checksum(&[], at..at + count);
        self.row_at = Some(at + count);
        if at + count == self.row_bytes {
            self.phase = "filtering";
            self.column = 0;
        }
    }

    pub(super) fn checksum(&mut self, bytes: &[u8], row: std::ops::Range<usize>) {
        let adler = adler32_update(adler32_update(self.adler_b << 16 | self.adler_a, bytes), &self.current[row]);
        self.adler_a = adler & 0xffff;
        self.adler_b = adler >> 16;
    }
}

/// 🪄️ Reverses one scanline filter in place; `previous` is absent on the first row of a pass.
/// ⏭️ Reconstructs one bounded interval while retaining already decoded left neighbours.
fn unfilter_range(filter:u8,row:&mut[u8],previous:Option<&[u8]>,bpp:usize,start:usize,end:usize){
 match bpp{1=>unfilter_range_by::<1>(filter,row,previous,start,end),2=>unfilter_range_by::<2>(filter,row,previous,start,end),3=>unfilter_range_by::<3>(filter,row,previous,start,end),4=>unfilter_range_by::<4>(filter,row,previous,start,end),6=>unfilter_range_by::<6>(filter,row,previous,start,end),_=>unfilter_range_by::<8>(filter,row,previous,start,end)}
}
fn unfilter_range_by<const BPP:usize>(filter:u8,row:&mut[u8],previous:Option<&[u8]>,start:usize,end:usize){
 match (filter,previous){
  (0,_)|(2,None)=>{},
  (1,_)|(4,None)=>for at in start.max(BPP)..end{row[at]=row[at].wrapping_add(row[at-BPP]);},
  (2,Some(previous))=>for at in start..end{row[at]=row[at].wrapping_add(previous[at]);},
  (3,None)=>for at in start.max(BPP)..end{row[at]=row[at].wrapping_add(row[at-BPP]/2);},
  (3,Some(previous))=>for at in start..end{let left=if at>=BPP{row[at-BPP]}else{0};row[at]=row[at].wrapping_add(((u16::from(left)+u16::from(previous[at]))/2) as u8);},
  (_,Some(previous))=>for at in start..end{let predictor=if at<BPP{previous[at]}else{paeth(row[at-BPP],previous[at],previous[at-BPP])};row[at]=row[at].wrapping_add(predictor);},
  _=>{}
 }
}

#[cfg(test)]
fn unfilter(filter: u8, row: &mut [u8], previous: Option<&[u8]>, bpp: usize) {
    match bpp {
        1 => unfilter_by::<1>(filter, row, previous),
        2 => unfilter_by::<2>(filter, row, previous),
        3 => unfilter_by::<3>(filter, row, previous),
        4 => unfilter_by::<4>(filter, row, previous),
        6 => unfilter_by::<6>(filter, row, previous),
        _ => unfilter_by::<8>(filter, row, previous),
    }
}

#[cfg(test)]
fn unfilter_by<const BPP: usize>(filter: u8, row: &mut [u8], previous: Option<&[u8]>) {
    let length = row.len();
    match (filter, previous) {
        (0, _) | (2, None) => {}
        (1, _) | (4, None) => {
            for at in BPP..length {
                row[at] = row[at].wrapping_add(row[at - BPP]);
            }
        }
        (2, Some(previous)) => {
            for (byte, up) in row.iter_mut().zip(previous) {
                *byte = byte.wrapping_add(*up);
            }
        }
        (3, None) => {
            for at in BPP..length {
                row[at] = row[at].wrapping_add(row[at - BPP] / 2);
            }
        }
        (3, Some(previous)) => {
            let previous = &previous[..length];
            for at in 0..length {
                let left = if at >= BPP { row[at - BPP] } else { 0 };
                row[at] = row[at].wrapping_add(((u16::from(left) + u16::from(previous[at])) / 2) as u8);
            }
        }
        (_, Some(previous)) => {
            let previous = &previous[..length];
            for at in 0..BPP.min(length) {
                row[at] = row[at].wrapping_add(previous[at]);
            }
            for at in BPP..length {
                row[at] = row[at].wrapping_add(paeth(row[at - BPP], previous[at], previous[at - BPP]));
            }
        }
        _ => {}
    }
}

#[cfg(test)] #[path="🧪️tests/🦀️.rs"] mod tests;
