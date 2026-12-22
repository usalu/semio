//! 🧪️ Calculates bounded two-sample variance hypothesis tests.

use super::{distributions, finite, paired_statistics::Series, Calc, Eval, Expr, Fail, Val, DIV0, NA, NUM, VALUE};

#[derive(Default)]
struct Moments { count: u64, origin: f64, mean_delta: f64, squares: f64 }
impl Moments {
    fn add(&mut self, value: f64, scale: f64) {
        if self.count == 0 { self.origin = value; }
        let delta = value - self.origin;
        let shifted = if delta.is_finite() { delta / scale } else { value / scale - self.origin / scale };
        self.count += 1;
        let delta = shifted - self.mean_delta; self.mean_delta += delta / self.count as f64;
        self.squares += delta * (shifted - self.mean_delta);
    }
    fn mean(&self, scale: f64) -> f64 { self.origin / scale + self.mean_delta }
    fn variance(&self) -> f64 { self.squares / (self.count - 1) as f64 }
}

fn extent(series: &Series<'_>) -> Eval<(u32, u32, u64)> {
    let (rows, cols) = series.shape(); let size = u64::from(rows) * u64::from(cols);
    if size > 100_000 { return Err(Fail::Unsupported); }
    Ok((rows, cols, size))
}

impl Calc<'_> {
    fn variance_scale(&self, series: &Series<'_>, cols: u32, size: u64) -> Eval<f64> {
        let mut scale = 0.0_f64;
        for index in 0..size as u32 {
            if let Val::Num(value) = series.at(self, index / cols, index % cols)? {
                if !value.is_finite() { return Err(NUM); }
                scale = scale.max(value.abs());
            }
        }
        Ok(scale)
    }

    fn variance_moments(&self, series: &Series<'_>, cols: u32, size: u64, scale: f64) -> Eval<Moments> {
        let mut moments = Moments::default(); let scale = if scale == 0.0 { 1.0 } else { scale };
        for index in 0..size as u32 {
            if let Val::Num(value) = series.at(self, index / cols, index % cols)? { moments.add(value, scale); }
        }
        Ok(moments)
    }

    pub(super) fn variance_test(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let t_test = matches!(name, "T.TEST" | "TTEST");
        if arguments.len() != if t_test { 4 } else { 2 } { return Err(VALUE); }
        let (tails, kind) = if t_test {
            let tails = self.argument(home, arguments, 2)?.number()?.trunc();
            let kind = self.argument(home, arguments, 3)?.number()?.trunc();
            if !matches!(tails, 1.0 | 2.0) || !matches!(kind, 1.0 | 2.0 | 3.0) { return Err(NUM); }
            (tails, kind)
        } else { (2.0, 0.0) };
        let left = self.paired_series(home, arguments.first())?;
        let right = self.paired_series(home, arguments.get(1))?;
        let (left_rows, left_cols, left_size) = extent(&left)?;
        let (right_rows, right_cols, right_size) = extent(&right)?;
        if t_test && kind == 1.0 && left_size != right_size { return Err(NA); }
        if t_test && kind == 1.0 && (left_rows, left_cols) != (right_rows, right_cols) { return Err(Fail::Unsupported); }
        if left_size + right_size > 100_000 { return Err(Fail::Unsupported); }
        self.spend(((left_size + right_size) * 2) as usize + 128)?;
        if t_test && kind == 1.0 {
            let mut scale = 0.0_f64;
            for index in 0..left_size as u32 {
                let a = left.at(self, index / left_cols, index % left_cols)?;
                let b = right.at(self, index / right_cols, index % right_cols)?;
                if let (Val::Num(a), Val::Num(b)) = (a, b) { if !a.is_finite() || !b.is_finite() { return Err(NUM); } scale = scale.max(a.abs()).max(b.abs()); }
            }
            let mut differences = Moments::default(); let scale = if scale == 0.0 { 1.0 } else { scale };
            for index in 0..left_size as u32 {
                let a = left.at(self, index / left_cols, index % left_cols)?;
                let b = right.at(self, index / right_cols, index % right_cols)?;
                if let (Val::Num(a), Val::Num(b)) = (a, b) { let delta = a - b; if !delta.is_finite() { return Err(Fail::Unsupported); } differences.add(delta, scale); }
            }
            if differences.count < 2 { return Err(DIV0); }
            let variance = differences.variance(); if variance <= 0.0 { return Err(DIV0); }
            let statistic = differences.mean(scale) / (variance / differences.count as f64).sqrt();
            return finite(distributions::student_two_tail_raw(statistic, (differences.count - 1) as f64)? / if tails == 1.0 { 2.0 } else { 1.0 });
        }
        let left_scale = self.variance_scale(&left, left_cols, left_size)?;
        let right_scale = self.variance_scale(&right, right_cols, right_size)?;
        let (left_normalizer, right_normalizer) = if t_test { let shared = left_scale.max(right_scale); (shared, shared) } else { (left_scale, right_scale) };
        let a = self.variance_moments(&left, left_cols, left_size, left_normalizer)?;
        let b = self.variance_moments(&right, right_cols, right_size, right_normalizer)?;
        if a.count < 2 || b.count < 2 { return Err(DIV0); }
        let (v1, v2) = (a.variance(), b.variance());
        if !v1.is_finite() || !v2.is_finite() { return Err(NUM); }
        if !t_test {
            if v1 <= 0.0 || v2 <= 0.0 { return Err(DIV0); }
            let log_ratio = v1.ln() - v2.ln() + 2.0 * (left_scale.ln() - right_scale.ln());
            return finite(distributions::fisher_two_tail_raw(log_ratio, (a.count - 1) as f64, (b.count - 1) as f64)?);
        }
        let (n1, n2) = (a.count as f64, b.count as f64);
        let (error, degrees) = if kind == 2.0 {
            let degrees = n1 + n2 - 2.0;
            let pooled = ((n1 - 1.0) * v1 + (n2 - 1.0) * v2) / degrees;
            (pooled * (1.0 / n1 + 1.0 / n2), degrees)
        } else {
            let (left_part, right_part) = (v1 / n1, v2 / n2); let total = left_part + right_part;
            if total <= 0.0 { return Err(DIV0); }
            let (left_weight, right_weight) = (left_part / total, right_part / total);
            let degrees = 1.0 / (left_weight * left_weight / (n1 - 1.0) + right_weight * right_weight / (n2 - 1.0));
            (total, degrees)
        };
        if error <= 0.0 { return Err(DIV0); }
        let shared = if left_normalizer == 0.0 { 1.0 } else { left_normalizer };
        let origin_delta = a.origin - b.origin;
        let normalized_delta = if origin_delta.is_finite() { origin_delta / shared } else { a.origin / shared - b.origin / shared };
        let statistic = (normalized_delta + a.mean_delta - b.mean_delta) / error.sqrt();
        finite(distributions::student_two_tail_raw(statistic, degrees)? / if tails == 1.0 { 2.0 } else { 1.0 })
    }
}
