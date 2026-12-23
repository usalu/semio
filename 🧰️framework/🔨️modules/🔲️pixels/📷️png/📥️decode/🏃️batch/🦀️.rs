//! 🏃️ Batched hot actions of the PNG decoder. A batch performs many steps of one kind in one tight
//! loop and charges exactly what the same steps cost one at a time, so grants, receipts, progress,
//! cancellation and output do not depend on whether a step ran alone or in a batch. See [`super`].

use super::*;

/// 🧾️ What one batch performed; `copy_bytes` and `work` are the sums over its actions.
#[derive(Default)]
pub(super) struct Batch {
    pub(super) items: usize,
    pub(super) copy_bytes: usize,
    pub(super) work: u64,
    pub(super) failure: Option<PngDecodeError>,
}

impl Batch {
    fn uniform(items: usize, copy_bytes: usize, work: u64) -> Self {
        Self { items, copy_bytes: items * copy_bytes, work: items as u64 * work, failure: None }
    }
}

/// 🎫️ The most equal actions that fit the turn, asking `continue_work` once for each.
fn admitted(limit: usize, copy_bytes: usize, work: u64, left: &InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> usize {
    let limit = limit.min(left.actions).min(left.copy_bytes / copy_bytes).min(usize::try_from(left.work / work).unwrap_or(usize::MAX));
    let mut count = 0;
    while count < limit && continue_work() {
        count += 1;
    }
    count
}

impl<S: ByteReadSource + RetireOwned> PngDecodeJob<S> {
    /// ⏩️ Runs the current step as a batch where it is a hot one; `None` leaves it to the single step.
    pub(super) fn batch(&mut self, left: InflateRunBudget, maximum_depth: usize, continue_work: &mut dyn FnMut() -> bool) -> Result<Option<Batch>, PngDecodeError> {
        if !matches!(self.phase, "chunks" | "inflating" | "pixels") || self.pending_range_allocation() || self.pending_paged_output_allocation() || self.next_depth_demand()? > maximum_depth {
            return Ok(None);
        }
        let batch = match self.phase {
            "chunks" => self.checksum_batch(left, continue_work),
            "pixels" if self.paged_output.is_none() => self.pixel_batch(left, continue_work),
            "inflating" => self.inflate_batch(left, continue_work),
            _ => Batch::default(),
        };
        Ok((batch.items != 0).then_some(batch))
    }

    fn checksum_batch(&mut self, left: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> Batch {
        let Some(chunk) = self.chunk.as_mut() else { return Batch::default() };
        let Some(fragment) = (chunk.at < chunk.end).then(|| self.source.contiguous_fragment(chunk.at)).flatten() else { return Batch::default() };
        let (copy_bytes, work) = (32 + size_of::<Chunk>(), 1 + self.source_work);
        let count = admitted(fragment.len().min(chunk.end - chunk.at), copy_bytes, work, &left, continue_work);
        chunk.crc = crc32_update(chunk.crc, &fragment[..count]);
        chunk.at += count;
        if count != 0 {
            self.bytes = chunk.at;
        }
        Batch::uniform(count, copy_bytes, work)
    }

    fn pixel_batch(&mut self, left: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> Batch {
        let count = admitted(self.pass_width - self.column, 32, 1, &left, continue_work);
        if count == 0 {
            return Batch::default();
        }
        let mut batch = Batch::uniform(count, 32, 1);
        if let Err((failed, error)) = self.pixel_span(count) {
            batch = Batch::uniform(failed + 1, 32, 1);
            batch.failure = Some(error);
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
        let Some(row_at) = self.row_at else { return Batch::default() };
        if self.current.len() < self.stride || self.previous.len() < self.stride || self.z_header_length < 2 || self.stream_done || self.pass_width == 0 {
            return Batch::default();
        }
        let Some(inflater) = self.inflater.as_mut() else { return Batch::default() };
        if inflater.next_retained_allocation_bytes().is_some() {
            return Batch::default();
        }
        let Some(&(_, end)) = self.ranges.get(self.range) else { return Batch::default() };
        let compressed = self.z_length - 4 - self.z_at;
        let available = compressed.min(end - self.range_at);
        let fragment = if available == 0 { &[] as &[u8] } else { self.source.contiguous_fragment(self.range_at).map_or(&[] as &[u8], |bytes| &bytes[..bytes.len().min(available)]) };
        let read_work = self.source_work + self.ranges.get_source_work_demand(self.range).unwrap_or(0) + self.ranges.get_source_work_demand(self.range + 1).unwrap_or(0);
        let output = &mut self.current[row_at..self.row_bytes];
        let (run, result) = inflater.0.advance_run(&mut self.pending, fragment, fragment.len() == compressed, output, InflateRunBudget { read_work, ..left }, continue_work);
        self.range_at += run.read;
        self.z_at += run.read;
        let mut batch = Batch { items: run.actions, copy_bytes: run.copy_bytes, work: run.work, failure: None };
        if run.written != 0 {
            self.row_arrived(run.written);
        }
        if result.is_err() {
            batch.failure = Some(invalid("Invalid PNG DEFLATE stream"));
        } else if run.done {
            batch.failure = self.finish_stream().err();
        }
        batch
    }

    /// 🧽️ Clears the dense output in the 32-byte pieces of the single step.
    fn clear_batch(&mut self, left: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> Batch {
        let missing = self.total_pixels * 4 - self.output.pixels.len();
        let count = admitted(missing / 32, 64, 33, &left, continue_work);
        self.output.pixels.resize(self.output.pixels.len() + count * 32, 0);
        Batch::uniform(count, 64, 33)
    }

    /// 🧵️ Takes `count` bytes just written at the row cursor into the checksum and, when the row is
    /// whole, reverses its filter.
    pub(super) fn row_arrived(&mut self, count: usize) {
        let at = self.row_at.expect("a row is open");
        self.raw_bytes += count;
        self.checksum(&[], at..at + count);
        self.row_at = Some(at + count);
        if at + count == self.row_bytes {
            let previous = (self.row != 0).then(|| &self.previous[..self.row_bytes]);
            unfilter(self.filter, &mut self.current[..self.row_bytes], previous, self.bpp);
            self.phase = "pixels";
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
