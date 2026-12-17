//! 📃 Locates complete Canvas layer objects without copying their source bytes.

use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{RetainedAllocationEffect, ValueError};

const CHUNK_BYTES: usize = 1024;
const MAX_NESTING: u8 = u128::BITS as u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasRecordLayout {
    LayerArray,
    SnapshotPage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanvasRecordSpan {
    source_epoch: u64,
    source_len: usize,
    start: usize,
    end: usize,
}

impl CanvasRecordSpan {
    pub fn from_source(self, source_epoch: u64, bytes: &[u8]) -> Option<&[u8]> {
        if source_epoch != self.source_epoch || bytes.len() != self.source_len { return None; }
        bytes.get(self.start..self.end)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasRecordFault {
    ChangedSource,
    InvalidFraming(usize),
    Truncated(usize),
    Depth(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasRecordStep {
    Pending,
    Record(CanvasRecordSpan),
    Complete,
    Fault(CanvasRecordFault),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    ArrayOpen,
    ItemOrEnd,
    RequiredItem,
    Object,
    ArraySeparator,
    ArrayTail,
    Done,
    Fault(CanvasRecordFault),
}

/// 🧮 Drives one original source revision and returns borrowed input spans for the grammar decoder.
#[derive(Clone, Copy)]
pub struct CanvasRecordCursor {
    layout: CanvasRecordLayout,
    source_epoch: u64,
    source_len: usize,
    position: usize,
    start: usize,
    arrays: u128,
    depth: u8,
    maximum_depth: u8,
    array_root_allowed: bool,
    quoted: bool,
    escape: bool,
    phase: Phase,
}

impl CanvasRecordCursor {
    pub fn new(layout: CanvasRecordLayout, source_epoch: u64, source_len: usize, maximum_depth: u8) -> Self {
        Self {
            layout, source_epoch, source_len, position: 0, start: 0,
            arrays: 0, depth: 0, maximum_depth: maximum_depth.min(MAX_NESTING).saturating_sub(u8::from(layout == CanvasRecordLayout::LayerArray)),
            array_root_allowed: maximum_depth > 0, quoted: false, escape: false,
            phase: match layout {
                CanvasRecordLayout::LayerArray => Phase::ArrayOpen,
                CanvasRecordLayout::SnapshotPage => Phase::ItemOrEnd,
            },
        }
    }

    /// 📏 Runs one bounded source scan and returns a receipt for its retained cursor update.
    pub fn step(
        &mut self,
        source_epoch: u64,
        bytes: &[u8],
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(CanvasRecordStep, RetainedCloneProgress), ValueError> {
        use CanvasRecordStep::{Complete, Fault, Pending};
        if self.source_epoch != source_epoch || self.source_len != bytes.len() {
            return Ok((Fault(CanvasRecordFault::ChangedSource), Default::default()));
        }
        match self.phase {
            Phase::Fault(fault) => return Ok((Fault(fault), Default::default())),
            Phase::Done => return Ok((Complete, Default::default())),
            _ => {}
        }
        let grant = effect.grant();
        let copy = std::mem::size_of::<Self>() + std::mem::size_of::<CanvasRecordSpan>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy {
            return Ok((Pending, Default::default()));
        }
        let limit = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX).min(CHUNK_BYTES);
        if limit == 0 { return Ok((Pending, Default::default())); }

        let mut next = *self;
        let result = next.scan(bytes, limit);
        let work = (next.position - self.position).max(1);
        if !effect.performed(work as u64)? {
            return Ok((Pending, Default::default()));
        }
        *self = next;
        Ok((result, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    fn scan(&mut self, bytes: &[u8], limit: usize) -> CanvasRecordStep {
        let end = self.position.saturating_add(limit).min(bytes.len());
        while self.position < end {
            let at = self.position;
            let byte = bytes[at];
            self.position += 1;
            match self.byte(at, byte) {
                Ok(Some(span)) => return CanvasRecordStep::Record(span),
                Ok(None) => {}
                Err(fault) => {
                    self.phase = Phase::Fault(fault);
                    return CanvasRecordStep::Fault(fault);
                }
            }
        }
        if self.position != bytes.len() {
            return CanvasRecordStep::Pending;
        }
        if self.phase == Phase::ArrayTail || self.layout == CanvasRecordLayout::SnapshotPage && self.phase == Phase::ItemOrEnd {
            self.phase = Phase::Done;
            CanvasRecordStep::Complete
        } else {
            let fault = CanvasRecordFault::Truncated(self.position);
            self.phase = Phase::Fault(fault);
            CanvasRecordStep::Fault(fault)
        }
    }

    fn byte(&mut self, at: usize, byte: u8) -> Result<Option<CanvasRecordSpan>, CanvasRecordFault> {
        use CanvasRecordFault::{Depth, InvalidFraming};
        if self.phase != Phase::Object && matches!(byte, b' ' | b'\t' | b'\r' | b'\n') {
            return Ok(None);
        }
        match self.phase {
            Phase::ArrayOpen if byte == b'[' => {
                if !self.array_root_allowed { return Err(Depth(at)); }
                self.phase = Phase::ItemOrEnd;
            }
            Phase::ItemOrEnd if self.layout == CanvasRecordLayout::LayerArray && byte == b']' => self.phase = Phase::ArrayTail,
            Phase::ItemOrEnd | Phase::RequiredItem if byte == b'{' => {
                if self.maximum_depth == 0 { return Err(Depth(at)); }
                self.start = at;
                self.depth = 1;
                self.arrays = 0;
                self.phase = Phase::Object;
            }
            Phase::ArraySeparator if byte == b',' => self.phase = Phase::RequiredItem,
            Phase::ArraySeparator if byte == b']' => self.phase = Phase::ArrayTail,
            Phase::Object if self.quoted => {
                if byte < 0x20 { return Err(InvalidFraming(at)); }
                if self.escape {
                    self.escape = false;
                } else if byte == b'\\' {
                    self.escape = true;
                } else if byte == b'"' {
                    self.quoted = false;
                }
            }
            Phase::Object => match byte {
                b'"' => self.quoted = true,
                b'{' | b'[' => {
                    if self.depth == self.maximum_depth { return Err(Depth(at)); }
                    if byte == b'[' { self.arrays |= 1 << self.depth; }
                    self.depth += 1;
                }
                b'}' | b']' => {
                    let top = 1 << (self.depth - 1);
                    if (self.arrays & top != 0) != (byte == b']') { return Err(InvalidFraming(at)); }
                    self.arrays &= !top;
                    self.depth -= 1;
                    if self.depth == 0 {
                        self.phase = match self.layout {
                            CanvasRecordLayout::LayerArray => Phase::ArraySeparator,
                            CanvasRecordLayout::SnapshotPage => Phase::ItemOrEnd,
                        };
                        return Ok(Some(CanvasRecordSpan { source_epoch: self.source_epoch, source_len: self.source_len, start: self.start, end: self.position }));
                    }
                }
                _ => {}
            },
            _ => return Err(InvalidFraming(at)),
        }
        Ok(None)
    }
}
