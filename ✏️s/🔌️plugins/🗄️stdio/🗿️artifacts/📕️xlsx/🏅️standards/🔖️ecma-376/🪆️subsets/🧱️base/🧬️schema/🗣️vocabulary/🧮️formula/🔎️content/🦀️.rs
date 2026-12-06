//! 🔎️ Budgeted formula content inspection.

/// 🧮️ Incrementally checks whether an unchanged formula contains a non-whitespace character.
#[derive(Default)]
pub struct FormulaContentCursor { offset: usize, result: Option<bool> }

impl FormulaContentCursor {
    /// 🔎️ Examines at most the granted Unicode characters and reports the units spent.
    pub fn advance(&mut self, formula: &str, maximum_work: usize) -> (usize, Option<bool>) {
        if self.result.is_some() { return (0, self.result); }
        let mut work = 0;
        while work < maximum_work {
            let Some(ch) = formula[self.offset..].chars().next() else { self.result = Some(false); break };
            self.offset += ch.len_utf8();
            work += 1;
            if !ch.is_whitespace() { self.result = Some(true); break; }
        }
        if self.offset == formula.len() && self.result.is_none() { self.result = Some(false); }
        (work, self.result)
    }
}

/// 🔎️ Checks formula content by draining the same cursor used by retained callers.
pub fn has_formula_content(formula: &str) -> bool {
    let mut cursor = FormulaContentCursor::default();
    loop { if let (_, Some(result)) = cursor.advance(formula, 1024) { return result; } }
}
