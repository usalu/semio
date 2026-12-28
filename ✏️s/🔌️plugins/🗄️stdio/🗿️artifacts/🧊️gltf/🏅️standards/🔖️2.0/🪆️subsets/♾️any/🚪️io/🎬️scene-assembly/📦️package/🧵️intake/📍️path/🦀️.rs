//! 📍️ Incremental package-relative path normalization over caller-owned storage.
use semio_framework_value::paged::ByteReadSource;

/// 🚨️ A path is unsafe or its source/scratch ownership changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackagePathError { Unsafe, SourceChanged, ScratchChanged, InvalidBudget }
/// 🎟️ Maximum reads, steps, buffer copies and work for one normalization turn.
#[derive(Clone, Copy, Debug)]
pub struct PackagePathBudget { pub reads: usize, pub items: usize, pub copy_bytes: usize, pub work: usize, pub read_work: usize }
/// 🧾️ Actual path work; backing belongs to the caller.
#[derive(Clone, Copy, Debug, Default)]
pub struct PackagePathProgress { pub reads: usize, pub items: usize, pub copy_bytes: usize, pub work: usize, pub required_capacity: Option<usize>, pub done: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Scan, Finish, Slash, Copy, Pop, Done }

/// 🧭️ A fixed-size path cursor; the source and normalized prefix stay in the caller's ownership.
pub struct PackagePathCursor { start: usize, len: usize, source_len: usize, at: usize, segment: usize, segment_len: usize, dots: bool, copied: usize, out_len: usize, phase: Phase, error: Option<PackagePathError> }
impl PackagePathCursor {
    pub fn new(range: std::ops::Range<usize>, source_len: usize) -> Result<Self, PackagePathError> {
        if range.start > range.end || range.end > source_len { return Err(PackagePathError::SourceChanged); }
        Ok(Self { start: range.start, len: range.end - range.start, source_len, at: 0, segment: 0, segment_len: 0, dots: true, copied: 0, out_len: 0, phase: Phase::Scan, error: None })
    }
    pub fn path_len(&self) -> usize { self.out_len }
    pub fn is_done(&self) -> bool { self.phase == Phase::Done }
    pub const fn next_capacity_byte_demand(&self) -> usize { 0 }
    pub const fn next_close_release_byte_demand(&self) -> usize { 0 }
    /// ⛽️ Quotes one next action, excluding caller-owned scratch capacity.
    pub fn next_step_budget(&self, read_work: usize) -> Option<PackagePathBudget> {
        if self.phase == Phase::Done || self.error.is_some() { return None; }
        let source_read = matches!(self.phase, Phase::Scan if self.at < self.len) || self.phase == Phase::Copy;
        let reads = usize::from(source_read || self.phase == Phase::Pop);
        let copy_bytes = usize::from(matches!(self.phase, Phase::Slash | Phase::Copy));
        Some(PackagePathBudget { reads, items: 1, copy_bytes, work: 1usize.checked_add(if source_read { read_work } else { 0 })?, read_work })
    }
    fn fail(&mut self, error: PackagePathError) -> PackagePathError { self.error = Some(error); error }
    fn next_segment(&mut self) { self.segment = self.at; self.segment_len = 0; self.dots = true; self.copied = 0; self.phase = if self.at == self.len { Phase::Done } else { Phase::Scan }; }

    /// ⏩️ Normalizes into caller-owned scratch; its written prefix must remain unchanged across turns.
    pub fn advance<S: ByteReadSource + ?Sized>(&mut self, source: &S, scratch: &mut [u8], budget: PackagePathBudget, continue_work: &mut dyn FnMut() -> bool) -> (PackagePathProgress, Result<(), PackagePathError>) {
        let mut step = PackagePathProgress::default();
        if let Some(error) = self.error { return (step, Err(error)); }
        if source.byte_len() != self.source_len { let error = self.fail(PackagePathError::SourceChanged); return (step, Err(error)); }
        if scratch.len() < self.out_len { let error = self.fail(PackagePathError::ScratchChanged); return (step, Err(error)); }
        if self.phase == Phase::Done { step.done = true; return (step, Ok(())); }
        if budget.read_work == usize::MAX { let error = self.fail(PackagePathError::InvalidBudget); return (step, Err(error)); }
        while step.items < budget.items && continue_work() {
            let Some(demand) = self.next_step_budget(budget.read_work) else { break };
            if budget.reads - step.reads < demand.reads || budget.copy_bytes - step.copy_bytes < demand.copy_bytes || budget.work - step.work < demand.work { break; }
            if matches!(self.phase, Phase::Slash | Phase::Copy) && self.out_len == scratch.len() { step.required_capacity = self.out_len.checked_add(1); break; }
            step.reads += demand.reads; step.items += 1; step.copy_bytes += demand.copy_bytes; step.work += demand.work;
            match self.phase {
                Phase::Scan if self.at == self.len => self.phase = Phase::Finish,
                Phase::Scan => {
                    let Some(byte) = self.start.checked_add(self.at).and_then(|index| source.byte_at(index)) else { let error = self.fail(PackagePathError::SourceChanged); return (step, Err(error)); };
                    if byte == 0 || byte == b':' || (self.at == 0 && (byte == b'/' || byte == b'\\')) { let error = self.fail(PackagePathError::Unsafe); return (step, Err(error)); }
                    self.at += 1;
                    if byte == b'/' || byte == b'\\' { self.phase = Phase::Finish; } else { self.segment_len += 1; self.dots &= byte == b'.'; }
                }
                Phase::Finish => {
                    if self.segment_len == 0 || (self.dots && self.segment_len == 1) { self.next_segment(); }
                    else if self.dots && self.segment_len == 2 {
                        if self.out_len == 0 { let error = self.fail(PackagePathError::Unsafe); return (step, Err(error)); }
                        self.phase = Phase::Pop;
                    } else { self.copied = 0; self.phase = if self.out_len == 0 { Phase::Copy } else { Phase::Slash }; }
                }
                Phase::Slash => { scratch[self.out_len] = b'/'; self.out_len += 1; self.phase = Phase::Copy; }
                Phase::Copy => {
                    let Some(byte) = self.start.checked_add(self.segment).and_then(|index| index.checked_add(self.copied)).and_then(|index| source.byte_at(index)) else { let error = self.fail(PackagePathError::SourceChanged); return (step, Err(error)); };
                    scratch[self.out_len] = byte; self.out_len += 1; self.copied += 1;
                    if self.copied == self.segment_len { self.next_segment(); }
                }
                Phase::Pop => { self.out_len -= 1; if scratch[self.out_len] == b'/' || self.out_len == 0 { self.next_segment(); } }
                Phase::Done => unreachable!(),
            }
            if self.phase == Phase::Done { step.done = true; return (step, Ok(())); }
        }
        (step, Ok(()))
    }
}
