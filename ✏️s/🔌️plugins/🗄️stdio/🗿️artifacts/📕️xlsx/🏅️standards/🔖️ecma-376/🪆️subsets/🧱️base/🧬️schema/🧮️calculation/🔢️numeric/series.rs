//! 🪜️ Calculates integer factors and bounded worksheet power series.

use super::super::{finite, literal_value, Calc, Eval, Expr, Operand, Val, DIV0, NUM, VALUE};

const EXACT_LIMIT: u64 = 1 << 53;

impl Calc<'_> {
    pub(in super::super) fn series_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        match (name, arguments) {
            ("GCD" | "LCM", [_, ..]) if arguments.len() <= 255 => self.integer_factors(home, name, arguments),
            ("SERIESSUM", [_, _, _, Some(coefficients)]) => {
                let base = self.argument(home, arguments, 0)?.number()?;
                let initial = self.argument(home, arguments, 1)?.number()?;
                let step = self.argument(home, arguments, 2)?.number()?;
                self.power_series(home, base, initial, step, coefficients)
            }
            ("PERCENTOF", [subset, all]) => {
                let sum = |argument| self.fold_numbers(home, std::slice::from_ref(argument), 0.0, |sum, value| sum + value);
                let subset = sum(subset)?;
                let all = sum(all)?;
                if !subset.is_finite() || !all.is_finite() { return Err(NUM); }
                if all == 0.0 { return Err(DIV0); }
                finite(subset / all)
            }
            _ => Err(VALUE),
        }
    }

    fn integer_factors(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let lcm = name == "LCM";
        let result = self.fold_numbers(home, arguments, Ok(u64::from(lcm)), |result, value| {
            let previous = result?;
            if !(0.0..EXACT_LIMIT as f64).contains(&value) { return Err(NUM); }
            let factor = value as u64;
            if lcm && (previous == 0 || factor == 0) { return Ok(0); }
            if lcm && previous >= EXACT_LIMIT { return Ok(EXACT_LIMIT); }
            let divisor = self.common_divisor(previous, factor)?;
            if lcm { Ok((previous / divisor).checked_mul(factor).unwrap_or(EXACT_LIMIT)) }
            else { Ok(divisor) }
        })??;
        if result >= EXACT_LIMIT { return Err(NUM); }
        Ok(Val::Num(result as f64))
    }

    fn common_divisor(&self, mut a: u64, mut b: u64) -> Eval<u64> {
        while b != 0 {
            self.spend(1)?;
            (a, b) = (b, a % b);
        }
        Ok(a)
    }

    fn power_series(&self, home: usize, base: f64, initial: f64, step: f64, coefficients: &Expr) -> Eval<Val> {
        let mut sum = 0.0;
        let mut position = 0.0;
        let mut add = |value: Val| {
            self.spend(2)?;
            let Val::Num(coefficient) = value else { return Err(VALUE) };
            sum += coefficient * base.powf(step.mul_add(position, initial));
            if !sum.is_finite() { return Err(NUM); }
            position += 1.0;
            Ok(())
        };
        if let Expr::Array { values, .. } = coefficients {
            for value in values { add(literal_value(value)?)?; }
        } else {
            match self.operand(home, coefficients)? {
                Operand::Value(value) => add(Val::Num(value.number()?))?,
                Operand::Area(area) => {
                    for value in self.area_values(area) { add(value?)?; }
                }
            }
        }
        finite(sum)
    }
}
