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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_trim_semantics_at_every_budget_boundary() {
        for formula in ["", " ", "\u{2003}\u{a0}", "\u{2003}x  ", "\t=1", "\u{200b}"] {
            for budget in 1..=4 {
                let mut cursor = FormulaContentCursor::default();
                assert_eq!(cursor.advance(formula, 0), (0, if formula.is_empty() { Some(false) } else { None }));
                let mut total = 0;
                let result = loop { let (work, result) = cursor.advance(formula, budget); assert!(work <= budget); total += work; if let Some(result) = result { break result; } };
                assert_eq!(result, !formula.trim().is_empty());
                assert!(total <= formula.chars().count());
                assert_eq!(cursor.advance(formula, budget), (0, Some(result)));
            }
        }
    }
    #[test]
    fn long_whitespace_makes_bounded_progress() {
        let formula = "\u{2003}".repeat(10_000) + "x";
        let mut cursor = FormulaContentCursor::default();
        for _ in 0..10_000 { assert_eq!(cursor.advance(&formula, 1), (1, None)); }
        assert_eq!(cursor.advance(&formula, 1), (1, Some(true)));
    }
}
