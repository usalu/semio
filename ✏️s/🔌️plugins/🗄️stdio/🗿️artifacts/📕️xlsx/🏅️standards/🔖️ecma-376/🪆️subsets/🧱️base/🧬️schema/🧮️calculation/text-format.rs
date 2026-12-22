//! 🔢 Workbook formula TEXT evaluation.
use super::{Calc, Eval, Expr, Fail, Val, VALUE};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::number_format::format_canonical_number;

impl Calc<'_> {
    pub(super) fn format_text_function(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() != 2 { return Err(VALUE); }
        let number = self.argument(home, arguments, 0)?.number()?;
        let code = self.argument(home, arguments, 1)?.text();
        format_canonical_number(number, &code, self.workbook.date_1904).map(Val::Text).ok_or(Fail::Unsupported)
    }
    pub(super) fn fixed_function(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(1..=3).contains(&arguments.len()) { return Err(VALUE); }
        let number = self.argument(home, arguments, 0)?.number()?;
        let digits = if arguments.get(1).is_some_and(Option::is_some) { self.argument(home, arguments, 1)?.number()?.trunc() } else { 2.0 };
        if !(-308.0..=9.0).contains(&digits) { return Err(Fail::Unsupported); }
        let ungrouped = if arguments.get(2).is_some_and(Option::is_some) { self.argument(home, arguments, 2)?.boolean()? } else { false };
        let rounded = if digits < 0.0 { super::numeric::decimal_round(number, digits, super::numeric::Rounding::Nearest) } else { number };
        let mut mask = if ungrouped { "0".to_owned() } else { "#,##0".to_owned() };
        if digits > 0.0 { mask.push('.'); mask.push_str(&"0".repeat(digits as usize)); }
        format_canonical_number(rounded, &mask, self.workbook.date_1904).map(Val::Text).ok_or(Fail::Unsupported)
    }
}
