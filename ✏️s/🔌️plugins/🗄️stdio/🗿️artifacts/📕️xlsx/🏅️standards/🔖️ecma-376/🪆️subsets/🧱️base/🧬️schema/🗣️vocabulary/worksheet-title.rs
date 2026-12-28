//! 🏷️ Allocation-free lexical validation of a worksheet title.

/// 🚦 Lexical validation progress for an authored worksheet title.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorksheetTitleStep {
    #[default]
    Pending,
    Valid,
    Invalid,
}

/// ✍ Reads worksheet title scalars under a caller's work limit.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetTitleCursor {
    offset: usize,
    utf16: usize,
    nonblank: bool,
    state: WorksheetTitleStep,
}

impl WorksheetTitleCursor {
    /// 🔤 Reports whether the fully validated title is entirely ASCII.
    pub fn is_ascii(&self) -> Option<bool> {
        (self.state == WorksheetTitleStep::Valid).then_some(self.offset == self.utf16)
    }

    /// ⏭ Checks the same immutable name without retaining or folding a full copy.
    pub fn advance(&mut self, title: &str, grant: usize) -> (usize, WorksheetTitleStep) {
        use WorksheetTitleStep::{Invalid, Pending, Valid};
        if self.state != Pending || grant == 0 {
            return (0, self.state);
        }
        if title.starts_with('\'') || title.ends_with('\'') {
            self.state = Invalid;
            return (1, self.state);
        }
        let mut used = 0;
        while used < grant && self.offset < title.len() {
            let Some(ch) = title.get(self.offset..).and_then(|remaining| remaining.chars().next()) else {
                self.state = Invalid;
                break;
            };
            used += 1;
            self.offset += ch.len_utf8();
            self.utf16 += ch.len_utf16();
            if self.utf16 > 31 || ch.is_control() || matches!(ch, ':' | '\\' | '/' | '?' | '*' | '[' | ']' | '\u{fffe}' | '\u{ffff}') {
                self.state = Invalid;
                break;
            }
            self.nonblank |= !ch.is_whitespace();
        }
        if self.state == Pending && self.offset == title.len() {
            self.state = if self.nonblank { Valid } else { Invalid };
        }
        (used, self.state)
    }
}
