//! 🧾️ Prices and yields for securities paying interest at maturity.

use super::super::{date_time::{calendar_serial, financial_days}, finite, Calc, Eval, Expr, Fail, Val, DIV0, NUM, VALUE};

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::xlsx_date_from_serial;

pub(super) fn maturity_days(start: f64, end: f64, epoch: bool, basis: f64) -> Eval<(f64, f64)> {
    let (days, year) = financial_days(start, end, epoch, basis)?;
    if basis != 1.0 { return Ok((days, year)); }
    let first = i64::from(xlsx_date_from_serial(start as u64, epoch).ok_or(NUM)?.0);
    let last = i64::from(xlsx_date_from_serial(end as u64, epoch).ok_or(NUM)?.0);
    let year = (calendar_serial(last + 1, 1, 1, epoch) - calendar_serial(first, 1, 1, epoch)) as f64 / (last - first + 1) as f64;
    Ok((days, year))
}

impl Calc<'_> {
    pub(in super::super) fn accrintm(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(3..=5).contains(&arguments.len()) { return Err(VALUE); }
        let issue = self.argument(home, arguments, 0)?.number()?.trunc();
        let settlement = self.argument(home, arguments, 1)?.number()?.trunc();
        let rate = self.argument(home, arguments, 2)?.number()?;
        let par = if arguments.get(3).is_some_and(Option::is_some) { self.argument(home, arguments, 3)?.number()? } else { 1000.0 };
        let basis = if arguments.get(4).is_some_and(Option::is_some) { self.argument(home, arguments, 4)?.number()?.trunc() } else { 0.0 };
        if !rate.is_finite() || !par.is_finite() || rate <= 0.0 || par <= 0.0 || !(0.0..=4.0).contains(&basis) { return Err(NUM); }
        let (days, year) = maturity_days(issue, settlement, self.workbook.date_1904, basis)?;
        if issue >= settlement { return Err(NUM); }
        if year <= 0.0 { return Err(DIV0); }
        finite(par * rate * (days / year))
    }

    pub(in super::super) fn maturity_security(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(5..=6).contains(&arguments.len()) { return Err(VALUE); }
        let settlement = self.argument(home, arguments, 0)?.number()?.trunc();
        let maturity = self.argument(home, arguments, 1)?.number()?.trunc();
        let issue = self.argument(home, arguments, 2)?.number()?.trunc();
        let rate = self.argument(home, arguments, 3)?.number()?;
        let price_or_yield = self.argument(home, arguments, 4)?.number()?;
        let basis = if arguments.get(5).is_some_and(Option::is_some) { self.argument(home, arguments, 5)?.number()?.trunc() } else { 0.0 };
        if !rate.is_finite() || !price_or_yield.is_finite() || rate < 0.0 || !(0.0..=4.0).contains(&basis) { return Err(NUM); }
        if name == "PRICEMAT" && price_or_yield < 0.0 || name == "YIELDMAT" && price_or_yield <= 0.0 { return Err(NUM); }
        let epoch = self.workbook.date_1904;
        let (remaining, year) = maturity_days(settlement, maturity, epoch, basis)?;
        maturity_days(issue, issue, epoch, basis)?;
        if settlement >= maturity { return Err(NUM); }
        if issue > settlement { return Err(Fail::Unsupported); }
        let (total, total_year) = maturity_days(issue, maturity, epoch, basis)?;
        let (accrued, accrued_year) = maturity_days(issue, settlement, epoch, basis)?;
        if year <= 0.0 || total_year <= 0.0 || accrued_year <= 0.0 { return Err(DIV0); }
        match name {
            "PRICEMAT" => {
                let gross = 100.0 * (1.0 + rate * total / year);
                let denominator = 1.0 + price_or_yield * remaining / year;
                if denominator == 0.0 { return Err(DIV0); }
                finite(gross / denominator - 100.0 * rate * accrued / year)
            }
            "YIELDMAT" => {
                let maturity_value = 1.0 + rate * total / total_year;
                let purchase_value = price_or_yield / 100.0 + rate * accrued / accrued_year;
                let remaining_fraction = remaining / year;
                if purchase_value == 0.0 || remaining_fraction == 0.0 { return Err(DIV0); }
                finite(((maturity_value - purchase_value) / purchase_value) / remaining_fraction)
            }
            _ => Err(Fail::Unsupported),
        }
    }
}
