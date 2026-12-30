#[derive(Debug, PartialEq, Eq)]
enum FrameError {
    Extent,
    OutputCapacity,
    Allocation,
    Filter,
    Compress,
    Cancelled,
    Finished,
    Incomplete,
    Transferred,
}

struct IdatOutput {
    bytes: Vec<u8>,
    capacity: usize,
}

impl IdatOutput {
    fn new(width: u32, height: u32, capacity: usize) -> Result<Self, FrameError> {
        if width == 0 || height == 0 || capacity < 33 {
            return Err(FrameError::Extent);
        }
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(33).map_err(|_| FrameError::Allocation)?;
        bytes.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        let mut sink = Self { bytes, capacity };
        let mut header = [0; 13];
        header[..4].copy_from_slice(&width.to_be_bytes());
        header[4..8].copy_from_slice(&height.to_be_bytes());
        header[8..].copy_from_slice(&[8, 6, 0, 0, 0]);
        sink.frame(b"IHDR", &header)?;
        Ok(sink)
    }

    fn frame(&mut self, kind: &[u8; 4], bytes: &[u8]) -> Result<(), FrameError> {
        let length = u32::try_from(bytes.len()).map_err(|_| FrameError::Extent)?;
        let growth = bytes.len().checked_add(12).ok_or(FrameError::Extent)?;
        let end = self.bytes.len().checked_add(growth).ok_or(FrameError::Extent)?;
        if end > self.capacity {
            return Err(FrameError::OutputCapacity);
        }
        self.bytes.try_reserve(growth).map_err(|_| FrameError::Allocation)?;
        let crc = kind.iter().chain(bytes).fold(u32::MAX, |mut state, &byte| {
            state ^= u32::from(byte);
            for _ in 0..8 {
                state = (state >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(state & 1));
            }
            state
        });
        self.bytes.extend_from_slice(&length.to_be_bytes());
        self.bytes.extend_from_slice(kind);
        self.bytes.extend_from_slice(bytes);
        self.bytes.extend_from_slice(&(!crc).to_be_bytes());
        Ok(())
    }
}

struct PagedPng {
    filter: Option<OwnedFilter>,
    compressor: SlicedCompact,
    output: IdatOutput,
    block: Option<Vec<u8>>,
    filled: usize,
    input_done: bool,
    cancelled: bool,
    finished: bool,
    maximum_block: usize,
}

impl PagedPng {
    fn new(
        donor: &mut Option<Vec<u8>>,
        width: u32,
        height: u32,
        maximum_block: usize,
        capacity: usize,
    ) -> Result<Self, FrameError> {
        if !(1..=ZLIB_ENCODE_BLOCK).contains(&maximum_block) {
            return Err(FrameError::Extent);
        }
        let full = (width as usize).checked_mul(4).and_then(|row| row.checked_add(1))
            .and_then(|row| row.checked_mul(height as usize)).ok_or(FrameError::Extent)?;
        let output = IdatOutput::new(width, height, capacity)?;
        let compressor = SlicedCompact::new(full).map_err(|_| FrameError::Compress)?;
        let mut block = Vec::new();
        block.try_reserve_exact(maximum_block).map_err(|_| FrameError::Allocation)?;
        block.resize(maximum_block, 0);
        let filter = OwnedFilter::new(donor, width as usize, height as usize).map_err(|_| FrameError::Extent)?;
        Ok(Self {
            filter: Some(filter), compressor, output, block: Some(block), filled: 0,
            input_done: false, cancelled: false, finished: false, maximum_block,
        })
    }

    fn advance(&mut self, budget: usize) -> Result<(usize, bool), FrameError> {
        if self.cancelled {
            return Err(FrameError::Cancelled);
        }
        if self.finished {
            return Err(FrameError::Finished);
        }
        if budget == 0 {
            return Ok((0, false));
        }
        if self.compressor.active.is_some() {
            let (work, _) = self.compressor.advance(budget).map_err(|_| FrameError::Compress)?;
            return Ok((work, false));
        }
        if !self.compressor.compressed.is_empty() {
            self.output.frame(b"IDAT", &self.compressor.compressed)?;
            self.compressor.compressed.clear();
            return Ok((1, false));
        }
        if self.compressor.history.as_ref().is_some_and(|history| history.finished) {
            self.output.frame(b"IEND", &[])?;
            self.filter = None;
            self.finished = true;
            return Ok((1, true));
        }
        if self.block.is_none() {
            let mut raw = Vec::new();
            raw.try_reserve_exact(self.maximum_block).map_err(|_| FrameError::Allocation)?;
            raw.resize(self.maximum_block, 0);
            self.block = Some(raw);
        }
        let block = self.block.as_mut().ok_or(FrameError::Extent)?;
        if self.input_done || self.filled == self.maximum_block {
            block.truncate(self.filled);
            self.compressor.offer(&mut self.block, self.input_done).map_err(|_| FrameError::Compress)?;
            self.filled = 0;
            return Ok((1, false));
        }
        let report = self.filter.as_mut().ok_or(FrameError::Extent)?
            .advance(budget, &mut block[self.filled..]).map_err(|_| FrameError::Filter)?;
        self.filled += report.output;
        self.input_done = report.done;
        Ok((report.work, false))
    }

    fn advance_budget(&mut self, budget: usize) -> Result<(usize, bool), (FrameError, usize)> {
        if self.cancelled {
            return Err((FrameError::Cancelled, 0));
        }
        if self.finished {
            return Err((FrameError::Finished, 0));
        }
        let mut spent = 0;
        while spent < budget {
            let (work, done) = self.advance(budget - spent).map_err(|error| (error, spent))?;
            spent += work;
            if work == 0 || done {
                return Ok((spent, done));
            }
        }
        Ok((spent, false))
    }

    fn result(&self) -> Option<&[u8]> {
        (self.finished && !self.output.bytes.is_empty()).then_some(self.output.bytes.as_slice())
    }

    fn take_result(&mut self, maximum_output_bytes: usize) -> Result<Option<Vec<u8>>, FrameError> {
        if self.cancelled {
            return Err(FrameError::Cancelled);
        }
        if !self.finished {
            return Err(FrameError::Incomplete);
        }
        let bytes = self.output.bytes.len();
        if bytes == 0 {
            return Err(FrameError::Transferred);
        }
        if bytes > maximum_output_bytes {
            return Ok(None);
        }
        Ok(Some(std::mem::take(&mut self.output.bytes)))
    }

    fn cancel(&mut self) {
        if !self.finished {
            self.cancelled = true;
            self.compressor.cancel();
            self.output.bytes = Vec::new();
            self.block = None;
            self.filter = None;
        }
    }
}
