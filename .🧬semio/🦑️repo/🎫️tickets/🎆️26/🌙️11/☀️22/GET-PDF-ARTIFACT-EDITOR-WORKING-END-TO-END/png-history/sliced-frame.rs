#[derive(Debug, PartialEq, Eq)]
enum SliceError { Allocation, Extent, Busy, Finished, Cancelled }

enum BlockPhase {
    Checksum(usize),
    Header,
    Prime,
    Token,
    Match(MatchSearch),
    Emit(usize, usize),
    Insert(usize),
    Footer,
    Commit(usize),
}

struct OwnedBlock {
    bytes: Vec<u8>,
    base: usize,
    end: usize,
    final_block: bool,
    position: usize,
    next_insert: usize,
    cur: u8,
    nbits: u8,
    a: u32,
    b: u32,
    phase: BlockPhase,
}

struct SlicedCompact {
    history: Option<CompactCursor>,
    active: Option<OwnedBlock>,
    compressed: Vec<u8>,
}

impl SlicedCompact {
    fn new(extent: usize) -> Result<Self, SliceError> {
        let history = CompactCursor::new(extent).map_err(|error| match error {
            HistoryError::Extent => SliceError::Extent,
            HistoryError::Allocation => SliceError::Allocation,
            HistoryError::Finished => SliceError::Finished,
        })?;
        Ok(Self { history: Some(history), active: None, compressed: Vec::new() })
    }

    /// 📥 Admits one block before taking its raw bytes from the caller.
    fn offer(&mut self, input: &mut Option<Vec<u8>>, final_block: bool) -> Result<(), SliceError> {
        let history = self.history.as_ref().ok_or(SliceError::Cancelled)?;
        if self.active.is_some() { return Err(SliceError::Busy); }
        if history.finished { return Err(SliceError::Finished); }
        let length = input.as_ref().ok_or(SliceError::Extent)?.len();
        let end = history.total.checked_add(length).ok_or(SliceError::Extent)?;
        if length > ZLIB_ENCODE_BLOCK || end > history.expected || (final_block && end != history.expected) {
            return Err(SliceError::Extent);
        }
        let reserve = (length * 9 + 24) / 8 + 6;
        self.compressed.try_reserve(reserve).map_err(|_| SliceError::Allocation)?;
        let bytes = input.take().ok_or(SliceError::Extent)?;
        self.active = Some(OwnedBlock {
            bytes, base: history.total, end, final_block, position: history.total, next_insert: history.next_insert,
            cur: history.cur, nbits: history.nbits, a: history.a, b: history.b, phase: BlockPhase::Checksum(0),
        });
        Ok(())
    }

    /// ⏱ Advances a bounded number of block steps without publishing partial output.
    fn advance(&mut self, budget: usize) -> Result<(usize, bool), SliceError> {
        let history = self.history.as_mut().ok_or(SliceError::Cancelled)?;
        let mut spent = 0;
        while spent < budget {
            let Some(block) = self.active.as_mut() else { break };
            spent += 1;
            match block.step(history, &mut self.compressed) {
                Ok(true) => { self.active = None; }
                Ok(false) => {}
                Err(_) => {
                    self.cancel();
                    return Err(SliceError::Allocation);
                }
            }
        }
        Ok((spent, self.active.is_none()))
    }

    fn finished_output(&self) -> Option<&[u8]> {
        self.history.as_ref().filter(|history| history.finished).map(|_| self.compressed.as_slice())
    }

    fn cancel(&mut self) {
        self.active = None;
        self.history = None;
        self.compressed = Vec::new();
    }
}

impl OwnedBlock {
    fn byte(&self, history: &CompactCursor, position: usize) -> u8 {
        if position >= self.base { self.bytes[position - self.base] }
        else { history.bytes[position & (WINDOW - 1)] }
    }

    fn hash(&self, history: &CompactCursor, position: usize) -> usize {
        let value = u32::from(self.byte(history, position)) |
            (u32::from(self.byte(history, position + 1)) << 8) | (u32::from(self.byte(history, position + 2)) << 16);
        (value.wrapping_mul(0x9E3779B1) >> (32 - HASH_BITS)) as usize
    }

    fn insert_before(&mut self, history: &mut CompactCursor, boundary: usize) -> bool {
        let position = self.next_insert;
        if position >= boundary || !position.checked_add(MIN_MATCH).is_some_and(|end| end <= self.end) {
            return false;
        }
        let hash = self.hash(history, position);
        let slot = position & (WINDOW - 1);
        let stored = u32::try_from(position).expect("position bounded by the admitted extent");
        history.prev[slot] = history.head[hash];
        history.tag[slot] = stored;
        history.head[hash] = stored;
        history.insertions += 1;
        self.next_insert += 1;
        true
    }

    fn emit(&mut self, output: &mut Vec<u8>, bits: impl FnOnce(&mut BitWriter<'_>) -> Result<(), TryReserveError>)
        -> Result<(), TryReserveError>
    {
        let mut writer = BitWriter { out: output, cur: self.cur, nbits: self.nbits };
        bits(&mut writer)?;
        self.cur = writer.cur;
        self.nbits = writer.nbits;
        Ok(())
    }

    fn step(&mut self, history: &mut CompactCursor, output: &mut Vec<u8>) -> Result<bool, TryReserveError> {
        self.phase = match std::mem::replace(&mut self.phase, BlockPhase::Footer) {
            BlockPhase::Checksum(at) => {
                if let Some(&byte) = self.bytes.get(at) {
                    self.a = (self.a + u32::from(byte)) % 65521;
                    self.b = (self.b + self.a) % 65521;
                    BlockPhase::Checksum(at + 1)
                } else {
                    BlockPhase::Header
                }
            }
            BlockPhase::Header => {
                if !history.started { output.extend_from_slice(&[0x78, 0x01]); }
                let bits = if self.final_block { 0b011 } else { 0b010 };
                self.emit(output, |writer| writer.write_bits(bits, 3))?;
                BlockPhase::Prime
            }
            BlockPhase::Prime => {
                if self.insert_before(history, self.base) { BlockPhase::Prime } else { BlockPhase::Token }
            }
            BlockPhase::Token => {
                if self.position == self.end {
                    BlockPhase::Footer
                } else if self.end - self.position < MIN_MATCH {
                    BlockPhase::Emit(0, 0)
                } else {
                    let head = history.head[self.hash(history, self.position)];
                    BlockPhase::Match(MatchSearch::new(self.position, self.end, head))
                }
            }
            BlockPhase::Match(mut search) => {
                let (_, matched) = search.advance(1, &history.prev, &history.tag, |at| self.byte(history, at));
                if let Some((length, distance)) = matched { BlockPhase::Emit(length, distance) }
                else { BlockPhase::Match(search) }
            }
            BlockPhase::Emit(length, distance) => {
                if length >= MIN_MATCH {
                    self.emit(output, |writer| {
                        let (symbol, extra, bits) = length_symbol(length);
                        let (code, size) = LITERAL_CODES[symbol];
                        writer.write_bits(code, size)?;
                        writer.write_bits(extra, bits)?;
                        let (symbol, extra, bits) = distance_symbol(distance);
                        writer.write_bits(reverse_bits(symbol as u32, 5), 5)?;
                        writer.write_bits(extra, bits)
                    })?;
                } else {
                    let (code, size) = LITERAL_CODES[usize::from(self.byte(history, self.position))];
                    self.emit(output, |writer| writer.write_bits(code, size))?;
                }
                BlockPhase::Insert(self.position + if length >= MIN_MATCH { length } else { 1 })
            }
            BlockPhase::Insert(until) => {
                if self.insert_before(history, until) { BlockPhase::Insert(until) }
                else { self.position = until; BlockPhase::Token }
            }
            BlockPhase::Footer => {
                let final_block = self.final_block;
                let checksum = ((self.b << 16) | self.a).to_be_bytes();
                self.emit(output, |writer| {
                    let (code, size) = LITERAL_CODES[256];
                    writer.write_bits(code, size)?;
                    if final_block {
                        writer.align_byte()?;
                        writer.out.extend_from_slice(&checksum);
                    }
                    Ok(())
                })?;
                BlockPhase::Commit(0)
            }
            BlockPhase::Commit(at) => {
                if let Some(&byte) = self.bytes.get(at) {
                    history.bytes[(self.base + at) & (WINDOW - 1)] = byte;
                    BlockPhase::Commit(at + 1)
                } else {
                    history.total = self.end;
                    history.next_insert = self.next_insert;
                    history.cur = self.cur;
                    history.nbits = self.nbits;
                    history.a = self.a;
                    history.b = self.b;
                    history.started = true;
                    history.finished = self.final_block;
                    return Ok(true);
                }
            }
        };
        Ok(false)
    }
}
