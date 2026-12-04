//! 📐 Bounded validation of the original array-creation range and expression.
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::array_formula::ArrayRangeCursor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrayFieldStatus {
    Pending,
    Ready((u32, u32, u32, u32)),
    InvalidRange,
    InvalidFormula,
    ChangedSource,
}

enum Phase { Leading, Trailing, Range, FormulaPrefix, FormulaBody, Terminal(ArrayFieldStatus) }

pub struct ArrayFieldValidation {
    source: (usize, usize, usize, usize),
    phase: Phase,
    start: usize,
    end: usize,
    formula_offset: usize,
    range: ArrayRangeCursor,
}

impl ArrayFieldValidation {
    /// 🧷 Binds validation to the unchanged allocations held by the typed command owner.
    pub fn new(range: &str, value: &str) -> Self {
        Self {
            source: Self::identity(range, value), phase: Phase::Leading, start: 0, end: range.len(),
            formula_offset: 0, range: ArrayRangeCursor::default(),
        }
    }

    fn identity(range: &str, value: &str) -> (usize, usize, usize, usize) {
        (range.as_ptr() as usize, range.len(), value.as_ptr() as usize, value.len())
    }

    /// 📏 Reports the next validation state without advancing it.
    pub fn status(&self, range: &str, value: &str) -> ArrayFieldStatus {
        if self.source != Self::identity(range, value) { return ArrayFieldStatus::ChangedSource; }
        match self.phase {
            Phase::Terminal(status) => status,
            _ => ArrayFieldStatus::Pending,
        }
    }

    /// ⏭ Examines at most the granted number of input bytes or Unicode scalars.
    pub fn advance(&mut self, range: &str, value: &str, fuel: usize) -> (usize, ArrayFieldStatus) {
        use ArrayFieldStatus as S;
        let mut status = self.status(range, value);
        let mut work = 0;
        while work < fuel && status == S::Pending {
            let count = match self.phase {
                Phase::Leading => {
                    match range[self.start..self.end].chars().next() {
                        Some(c) if c.is_whitespace() => self.start += c.len_utf8(),
                        _ => self.phase = Phase::Trailing,
                    }
                    1
                }
                Phase::Trailing => {
                    match range[self.start..self.end].chars().next_back() {
                        Some(c) if c.is_whitespace() => self.end -= c.len_utf8(),
                        _ => self.phase = Phase::Range,
                    }
                    1
                }
                Phase::Range => {
                    let (used, done) = self.range.advance(&range[self.start..self.end], fuel - work);
                    if done {
                        self.phase = if self.range.bounds().is_some() { Phase::FormulaPrefix } else { Phase::Terminal(S::InvalidRange) };
                    }
                    used.max(1)
                }
                Phase::FormulaPrefix => {
                    self.formula_offset = 1;
                    self.phase = if value.starts_with('=') { Phase::FormulaBody } else { Phase::Terminal(S::InvalidFormula) };
                    1
                }
                Phase::FormulaBody => {
                    match value[self.formula_offset..].chars().next() {
                        Some(c) if c.is_whitespace() => self.formula_offset += c.len_utf8(),
                        Some(_) => self.phase = Phase::Terminal(S::Ready(self.range.bounds().expect("validated array range"))),
                        None => self.phase = Phase::Terminal(S::InvalidFormula),
                    }
                    1
                }
                Phase::Terminal(_) => unreachable!("checked validation status"),
            };
            work += count;
            if let Phase::Terminal(result) = self.phase { status = result; }
        }
        (work, status)
    }
}
