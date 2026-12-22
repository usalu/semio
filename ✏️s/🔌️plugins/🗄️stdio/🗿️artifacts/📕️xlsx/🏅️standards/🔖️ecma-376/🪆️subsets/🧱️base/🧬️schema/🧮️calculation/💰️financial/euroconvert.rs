//! 💶️ Fixed euro conversion with currency-specific rounding.

use super::super::{finite, Calc, Eval, Expr, Val, VALUE};

fn currency(code: &str) -> Option<(f64, i32)> {
    include_str!("💶️euro-currencies.tsv").lines().find_map(|line| {
        let mut fields = line.split('\t');
        let name = fields.next()?;
        let rate = fields.next()?.parse().ok()?;
        let precision = fields.next()?.parse().ok()?;
        name.eq_ignore_ascii_case(code).then_some((rate, precision))
    })
}

fn round_places(value: f64, places: i32) -> f64 {
    if places > 308 { return value; }
    if places < -308 { return 0.0; }
    let scale = 10.0_f64.powi(places);
    let scaled = value * scale;
    if !scaled.is_finite() { return value; }
    scaled.round() / scale
}

impl Calc<'_> {
    pub(in super::super) fn euroconvert(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(3..=5).contains(&arguments.len()) { return Err(VALUE); }
        let amount = self.argument(home, arguments, 0)?.number()?;
        let source = self.argument(home, arguments, 1)?.text();
        let target = self.argument(home, arguments, 2)?.text();
        let full = if arguments.get(3).is_some_and(Option::is_some) { self.argument(home, arguments, 3)?.boolean()? } else { false };
        let triangulation = if arguments.get(4).is_some_and(Option::is_some) {
            let digits = self.argument(home, arguments, 4)?.number()?.trunc();
            if !digits.is_finite() || digits < 3.0 { return Err(VALUE); }
            Some(digits.min(308.0) as i32)
        } else { None };
        let (source_rate, _) = currency(&source).ok_or(VALUE)?;
        let (target_rate, precision) = currency(&target).ok_or(VALUE)?;
        if source.eq_ignore_ascii_case(&target) { return finite(amount); }
        let mut euros = amount / source_rate;
        if !source.eq_ignore_ascii_case("EUR") {
            if let Some(digits) = triangulation {
                if euros != 0.0 {
                    let magnitude = euros.abs().log10().floor() as i32;
                    euros = round_places(euros, digits.saturating_sub(1).saturating_sub(magnitude));
                }
            }
        }
        let result = euros * target_rate;
        finite(if full { result } else { round_places(result, precision) })
    }
}
