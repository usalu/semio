//! 📂 Reads the numeric ordinal of a canonical worksheet package part name.

pub const STEM_TEXT: &str = "worksheets/sheet";
pub const SUFFIX_TEXT: &str = ".xml";
const STEM: &[u8] = STEM_TEXT.as_bytes();
const SUFFIX: &[u8] = SUFFIX_TEXT.as_bytes();

/// 🔢 A bound lexical read is suspended, names another package part, or occupies an ordinal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorksheetPartOrdinalStatus {
    #[default]
    Pending,
    Other,
    Occupied(usize),
}

#[derive(Clone, Copy, Debug, Default)]
enum Phase {
    #[default]
    RootSlash,
    Prefix(usize),
    Decimal,
    Suffix(usize),
}

/// 📦 Compares one package part name without copying it or allocating a normalized path.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetPartOrdinalCursor {
    offset: usize,
    ordinal: usize,
    phase: Phase,
    status: WorksheetPartOrdinalStatus,
}

impl WorksheetPartOrdinalCursor {
    /// ⏭️ Reads at most the granted bytes against the unchanged workbook parent prefix and part name.
    pub fn advance(&mut self, parent: &[u8], path: &[u8], maximum_work: usize) -> (usize, WorksheetPartOrdinalStatus) {
        if self.status != WorksheetPartOrdinalStatus::Pending || maximum_work == 0 { return (0, self.status); }
        let Some(tail) = path.get(self.offset..) else {
            self.status = WorksheetPartOrdinalStatus::Other;
            return (0, self.status);
        };
        let start = self.offset;
        for &byte in tail.iter().take(maximum_work) {
            self.offset += 1;
            let phase = match self.phase {
                Phase::RootSlash if byte == b'/' => Some(Phase::RootSlash),
                Phase::RootSlash => prefix(parent, 0, byte),
                Phase::Prefix(position) => prefix(parent, position, byte),
                Phase::Decimal => self.decimal(byte),
                Phase::Suffix(position) => SUFFIX.get(position)
                    .filter(|expected| byte.eq_ignore_ascii_case(expected))
                    .map(|_| Phase::Suffix(position + 1)),
            };
            let Some(phase) = phase else {
                self.status = WorksheetPartOrdinalStatus::Other;
                break;
            };
            self.phase = phase;
        }
        if self.status == WorksheetPartOrdinalStatus::Pending && self.offset == path.len() {
            self.status = if matches!(self.phase, Phase::Suffix(position) if position == SUFFIX.len()) {
                WorksheetPartOrdinalStatus::Occupied(self.ordinal)
            } else {
                WorksheetPartOrdinalStatus::Other
            };
        }
        (self.offset - start, self.status)
    }

    fn decimal(&mut self, byte: u8) -> Option<Phase> {
        if byte == SUFFIX[0] && self.ordinal != 0 { return Some(Phase::Suffix(1)); }
        if !byte.is_ascii_digit() || self.ordinal == 0 && byte == b'0' { return None; }
        self.ordinal = self.ordinal.checked_mul(10)?.checked_add(usize::from(byte - b'0'))?;
        Some(Phase::Decimal)
    }
}

fn prefix(parent: &[u8], position: usize, byte: u8) -> Option<Phase> {
    let (expected, ready) = if let Some(position) = position.checked_sub(parent.len()) {
        (STEM.get(position)?, position + 1 == STEM.len())
    } else {
        (parent.get(position)?, false)
    };
    if !byte.eq_ignore_ascii_case(expected) { return None; }
    Some(if ready { Phase::Decimal } else { Phase::Prefix(position + 1) })
}
