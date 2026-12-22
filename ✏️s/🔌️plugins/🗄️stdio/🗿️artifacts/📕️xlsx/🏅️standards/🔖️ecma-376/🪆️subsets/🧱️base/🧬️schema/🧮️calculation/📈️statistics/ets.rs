//! 📉️ Evaluates the verified regular-timeline ETS statistic subset.

use super::{Calc, Eval, Expr, Fail, Val, NA, NUM, VALUE};

const MAX_SAMPLES: usize = 1024;

fn regular_step(timeline: &mut [f64]) -> Option<f64> {
    if !(5..=MAX_SAMPLES).contains(&timeline.len()) || timeline.iter().any(|value| !value.is_finite() || *value < 1.0 || *value > 1_000_000.0 || value.fract() != 0.0) { return None; }
    timeline.sort_unstable_by(f64::total_cmp);
    let step = timeline[1] - timeline[0];
    (step > 0.0 && timeline.windows(2).all(|pair| pair[1] - pair[0] == step)).then_some(step)
}

impl Calc<'_> {
    pub(in super::super) fn ets_stat(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(3..=6).contains(&arguments.len()) { return Err(VALUE); }
        let statistic = self.argument(home, arguments, 2)?.number()?;
        if !(1.0..=8.0).contains(&statistic) { return Err(NUM); }
        if statistic.fract() != 0.0 { return Err(Fail::Unsupported); }
        if statistic != 8.0 || arguments.get(3).and_then(Option::as_ref).is_none() || arguments.get(4).and_then(Option::as_ref).is_some() || arguments.get(5).and_then(Option::as_ref).is_some() { return Err(Fail::Unsupported); }
        if self.argument(home, arguments, 3)?.number()? != 0.0 { return Err(Fail::Unsupported); }
        let values = self.paired_series(home, arguments.first())?;
        let timeline = self.paired_series(home, arguments.get(1))?;
        let (value_rows, value_cols) = values.shape();
        let (time_rows, time_cols) = timeline.shape();
        let size = u64::from(value_rows) * u64::from(value_cols);
        if size != u64::from(time_rows) * u64::from(time_cols) { return Err(NA); }
        if !(5..=MAX_SAMPLES as u64).contains(&size) { return Err(Fail::Unsupported); }
        self.spend(size as usize * 32)?;
        let mut points = [0.0; MAX_SAMPLES];
        for index in 0..size as u32 {
            let (Val::Num(value), Val::Num(time)) = (values.at(self, index / value_cols, index % value_cols)?, timeline.at(self, index / time_cols, index % time_cols)?) else { return Err(Fail::Unsupported); };
            if !value.is_finite() { return Err(Fail::Unsupported); }
            points[index as usize] = time;
        }
        regular_step(&mut points[..size as usize]).map(Val::Num).ok_or(Fail::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::regular_step;
    #[test]
    fn complete_numeric_timeline() {
        assert_eq!(regular_step(&mut [1.0, 2.0, 3.0, 4.0, 5.0]), Some(1.0));
        assert_eq!(regular_step(&mut [5.0, 1.0, 4.0, 3.0, 2.0]), Some(1.0));
        assert_eq!(regular_step(&mut [1.0, 2.0, 3.0, 4.0, 6.0]), None);
        assert_eq!(regular_step(&mut [1.0, 2.0, 3.0, 4.0, 4.0]), None);
    }
}
