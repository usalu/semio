//! 🔬️ Evaluates bounded worksheet z and chi-square hypothesis tests.

use super::{moments, Calc, Eval, Expr, Val, DIV0, NA, NUM, VALUE};
use super::super::array_calculation::worksheet_array_values;

impl Calc<'_> {
    pub(in super::super) fn z_test(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(2..=3).contains(&arguments.len()) || arguments[0].is_none() { return Err(VALUE); }
        let target = self.argument(home, arguments, 1)?.number()?;
        let values = self.fold_numbers(home, &arguments[..1], Vec::new(), |mut values, value| {
            values.push(value);
            values
        })?;
        if values.is_empty() { return Err(NA); }
        if values.len() == 1 { return Err(DIV0); }
        let deviation = arguments.get(2).and_then(Option::as_ref).map_or_else(
            || moments("STDEV.S", &values)?.number(),
            |argument| self.scalar(home, argument)?.number(),
        )?;
        if deviation == 0.0 { return Err(DIV0); }
        if deviation < 0.0 { return Err(NUM); }
        let n = values.len() as f64;
        self.spend(values.len())?;
        let mean = values.into_iter().map(|value| value / n).sum::<f64>();
        let difference = mean - target;
        let z = n.sqrt() * if difference.is_finite() { difference / deviation } else { mean / deviation - target / deviation };
        if z.is_nan() { return Err(NUM); }
        self.distribution(home, "NORM.S.DIST", &[Some(Expr::Num((-z).clamp(-40.0, 40.0))), Some(Expr::Bool(true))])
    }

    pub(in super::super) fn chi_square_test(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        let [Some(observed), Some(expected)] = arguments else { return Err(VALUE) };
        let (rows, cols, observed) = worksheet_array_values(self, home, observed)?;
        let (expected_rows, expected_cols, expected) = worksheet_array_values(self, home, expected)?;
        if (rows, cols) != (expected_rows, expected_cols) || observed.len() <= 1 { return Err(NA); }
        let freedom = if rows == 1 || cols == 1 { observed.len() - 1 } else { (rows - 1) * (cols - 1) };
        self.spend(observed.len())?;
        let mut statistic = 0.0;
        for (observed, expected) in observed.into_iter().zip(expected) {
            let (Val::Num(observed), Val::Num(expected)) = (observed?, expected?) else { return Err(VALUE); };
            if expected == 0.0 { return Err(DIV0); }
            if expected < 0.0 || observed < 0.0 { return Err(NUM); }
            let delta = (observed - expected) / expected.sqrt();
            statistic = delta.mul_add(delta, statistic);
        }
        if statistic.is_infinite() { return Ok(Val::Num(0.0)); }
        self.distribution(home, "CHISQ.DIST.RT", &[Some(Expr::Num(statistic)), Some(Expr::Num(freedom as f64))])
    }
}
