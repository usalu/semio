//! 🧾️ Calculates simple discount securities and Treasury bills from contract terms.

use super::super::{date_time::security_term, finite, Calc, Eval, Expr, Val, DIV0, NUM, VALUE};

impl Calc<'_> {
    pub(in super::super) fn discount_security(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let treasury = matches!(name, "TBILLEQ" | "TBILLPRICE" | "TBILLYIELD");
        let arity = if treasury { 3..=3 } else { 4..=5 };
        if !arity.contains(&arguments.len()) { return Err(VALUE); }
        let number = |index| self.argument(home, arguments, index)?.number();
        let basis = if treasury { None } else {
            Some(arguments.get(4).and_then(Option::as_ref).map(|arg| self.scalar(home, arg)?.number()).transpose()?.unwrap_or(0.0))
        };
        let term = security_term(number(0)?, number(1)?, self.workbook.date_1904, basis)?;
        let first = number(2)?;
        if first <= 0.0 { return Err(NUM); }
        if treasury { return treasury_bill(name, term, first); }
        let second = number(3)?;
        if second <= 0.0 { return Err(NUM); }
        match name {
            "DISC" | "INTRATE" | "YIELDDISC" if term == 0.0 => Err(DIV0),
            "DISC" => finite((second - first) / second / term),
            "INTRATE" | "YIELDDISC" => finite((second - first) / first / term),
            "PRICEDISC" => finite(second * (-first).mul_add(term, 1.0)),
            "RECEIVED" => {
                let fraction = (-second).mul_add(term, 1.0);
                if fraction <= 0.0 { return Err(NUM); }
                finite(first / fraction)
            }
            _ => Err(VALUE),
        }
    }
}

fn treasury_bill(name: &str, days: f64, amount: f64) -> Eval<Val> {
    if name == "TBILLYIELD" {
        return finite((100.0 - amount) / amount * (360.0 / days));
    }
    let discount = amount * days;
    let price = 360.0 - discount;
    if price <= 0.0 { return Err(NUM); }
    if name == "TBILLPRICE" { return finite(100.0 * price / 360.0); }
    if days <= 182.0 { return finite(365.0 * amount / price); }
    let year_fraction = days / 365.0;
    let premium = discount / price;
    let root = year_fraction.mul_add(year_fraction, (2.0 * year_fraction - 1.0) * premium).sqrt();
    finite(2.0 * premium / (year_fraction + root))
}
