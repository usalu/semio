//! 🎲️ Validates worksheet probability tables and sums an inclusive outcome interval.

use super::super::{array_calculation::worksheet_array_values, finite, Calc, Eval, Expr, Val, NA, NUM, VALUE};

impl Calc<'_> {
    pub(in super::super) fn probability_table(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        let [Some(outcomes), Some(probabilities), limits @ ..] = arguments else { return Err(VALUE) };
        if limits.len() > 2 { return Err(VALUE); }
        let bound = |index: usize, default| limits.get(index).and_then(Option::as_ref).map_or(Ok(default), |expression| self.scalar(home, expression)?.number());
        let lower = bound(0, 0.0)?;
        let upper = bound(1, lower)?;
        let (lower, upper) = (lower.min(upper), lower.max(upper));
        let (_, _, outcomes) = worksheet_array_values(self, home, outcomes)?;
        let (_, _, probabilities) = worksheet_array_values(self, home, probabilities)?;
        if outcomes.len() != probabilities.len() { return Err(NA); }
        self.spend(outcomes.len())?;
        let mut total = 0.0;
        let mut selected = 0.0;
        for (outcome, probability) in outcomes.into_iter().zip(probabilities) {
            let (Val::Num(outcome), Val::Num(weight)) = (outcome?, probability?) else { return Err(VALUE); };
            if weight <= 0.0 || weight > 1.0 { return Err(NUM); }
            total += weight;
            if (lower..=upper).contains(&outcome) { selected += weight; }
        }
        if (total - 1.0).abs() > 1e-12 { return Err(NUM); }
        finite(selected.min(1.0))
    }
}
