//! 📈️ Calculates worksheet statistics using the calculator's sparse numeric traversal.

#[path = "aggregate-options.rs"]
mod aggregate_options;
#[path = "subtotal-scalar.rs"]
mod subtotal_scalar;

use super::{finite, Calc, Eval, Expr, Operand, Val, DIV0, NA, NUM, VALUE};
use std::collections::BTreeMap;

mod probability;
mod hypothesis;
mod discrete;

impl Calc<'_> {
    pub(super) fn statistic(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.is_empty() || arguments.len() > 255 {
            return Err(VALUE);
        }
        let numbers = || {
            self.fold_numbers(home, arguments, Vec::new(), |mut values, value| {
                values.push(value);
                values
            })
        };
        match name {
            "SUMSQ" => finite(self.fold_numbers(home, arguments, 0.0, super::sumsq_step)?),
            "GEOMEAN" | "HARMEAN" => {
                let (sum, count, valid) = self.fold_numbers(home, arguments, (0.0, 0usize, true), |(sum, count, valid), value| {
                    let term = if name == "GEOMEAN" { value.ln() } else { value.recip() };
                    (sum + term, count + 1, valid && value > 0.0)
                })?;
                if !valid || count == 0 {
                    return Err(NUM);
                }
                finite(if name == "GEOMEAN" { (sum / count as f64).exp() } else { count as f64 / sum })
            }
            "MODE" | "MODE.SNGL" => self.mode(home, arguments),
            "FISHER" | "FISHERINV" if arguments.len() == 1 => {
                let value = self.argument(home, arguments, 0)?.number()?;
                finite(if name == "FISHER" { value.atanh() } else { value.tanh() })
            }
            "FISHER" | "FISHERINV" => Err(VALUE),
            "PERCENTRANK" | "PERCENTRANK.INC" | "PERCENTRANK.EXC" => self.percent_rank(home, name, arguments),
            "TRIMMEAN" if arguments.len() == 2 && arguments[0].is_some() => {
                let fraction = self.argument(home, arguments, 1)?.number()?;
                if !(0.0..1.0).contains(&fraction) { return Err(NUM); }
                let values = self.fold_numbers(home, &arguments[..1], Vec::new(), |mut values, value| {
                    values.push(value);
                    values
                })?;
                trimmed_mean(values, fraction)
            }
            "STANDARDIZE" if arguments.len() == 3 => {
                let value = self.argument(home, arguments, 0)?.number()?;
                let mean = self.argument(home, arguments, 1)?.number()?;
                let deviation = self.argument(home, arguments, 2)?.number()?;
                if deviation <= 0.0 { return Err(NUM); }
                let delta = value - mean;
                finite(if delta.is_finite() { delta / deviation } else { value / deviation - mean / deviation })
            }
            "TRIMMEAN" | "STANDARDIZE" => Err(VALUE),
            "MAXA" | "MINA" => {
                let select: fn(f64, f64) -> f64 = if name == "MAXA" { f64::max } else { f64::min };
                let result = self.fold_including_text(home, arguments, None, |extreme, value| {
                    Some(extreme.map_or(value, |previous| select(previous, value)))
                })?;
                finite(result.unwrap_or(0.0))
            }
            "AVERAGEA" | "STDEVA" | "STDEVPA" | "VARA" | "VARPA" => {
                let values = self.fold_including_text(home, arguments, Vec::new(), |mut values, value| {
                    values.push(value);
                    values
                })?;
                moments(name, &values)
            }
            "PERCENTILE" | "PERCENTILE.INC" | "PERCENTILE.EXC" | "QUARTILE" | "QUARTILE.INC" | "QUARTILE.EXC" => {
                if arguments.len() != 2 || arguments[0].is_none() {
                    return Err(VALUE);
                }
                let mut fraction = self.argument(home, arguments, 1)?.number()?;
                if name.starts_with("QUARTILE") {
                    fraction = fraction.trunc() / 4.0;
                }
                let numbers = self.fold_numbers(home, &arguments[..1], Vec::new(), |mut values, value| {
                    values.push(value);
                    values
                })?;
                percentile(numbers, fraction, name.ends_with(".EXC"))
            }
            "RANK" | "RANK.EQ" | "RANK.AVG" => self.rank(home, name, arguments),
            _ => moments(name, &numbers()?),
        }
    }

    fn fold_including_text<T>(
        &self,
        home: usize,
        arguments: &[Option<Expr>],
        mut result: T,
        mut fold: impl FnMut(T, f64) -> T,
    ) -> Eval<T> {
        for argument in arguments {
            let operand = argument.as_ref().map(|expr| self.operand(home, expr)).transpose()?;
            match operand {
                None => result = fold(result, 0.0),
                Some(Operand::Value(Val::Text(text))) if text.is_empty() => result = fold(result, 0.0),
                Some(Operand::Value(value)) => result = fold(result, value.number()?),
                Some(Operand::Area(area)) => {
                    for value in self.area_values(area) {
                        match value? {
                            Val::Empty => {}
                            Val::Text(_) => result = fold(result, 0.0),
                            value => result = fold(result, value.number()?),
                        }
                    }
                }
            }
        }
        Ok(result)
    }

    fn percent_rank(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(2..=3).contains(&arguments.len()) || arguments[0].is_none() {
            return Err(VALUE);
        }
        let target = self.argument(home, arguments, 1)?.number()?;
        let digits = if arguments.get(2).is_some_and(Option::is_some) {
            self.argument(home, arguments, 2)?.number()?.trunc()
        } else {
            3.0
        };
        if digits < 1.0 { return Err(NUM); }
        let (count, below, equal, lower, upper) = self.fold_numbers(
            home, &arguments[..1], (0, 0, false, f64::NEG_INFINITY, f64::INFINITY),
            |(count, below, equal, lower, upper), value| {
                if value < target {
                    (count + 1, below + 1, equal, value.max(lower), upper)
                } else if value > target {
                    (count + 1, below, equal, lower, value.min(upper))
                } else {
                    (count + 1, below, true, lower, upper)
                }
            },
        )?;
        if count == 0 { return Err(NUM); }
        let position = if equal {
            below as f64
        } else {
            if !lower.is_finite() || !upper.is_finite() { return Err(NA); }
            let width = upper - lower;
            let fraction = if width.is_finite() {
                (target - lower) / width
            } else {
                (target * 0.5 - lower * 0.5) / (upper * 0.5 - lower * 0.5)
            };
            (below - 1) as f64 + fraction
        };
        let exclusive = name == "PERCENTRANK.EXC";
        let ratio = if exclusive { (position + 1.0) / (count + 1) as f64 }
            else if count == 1 { 0.0 }
            else { position / (count - 1) as f64 };
        finite(super::numeric::decimal_round(ratio, digits, super::numeric::Rounding::TowardZero))
    }

    fn rank(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(2..=3).contains(&arguments.len()) {
            return Err(VALUE);
        }
        let target = self.argument(home, arguments, 0)?.number()?;
        let ascending = arguments.len() == 3 && self.argument(home, arguments, 2)?.number()? != 0.0;
        let reference = arguments[1].as_ref().ok_or(VALUE)?;
        let Operand::Area(area) = self.operand(home, reference)? else { return Err(VALUE) };
        let mut ahead = 0;
        let mut equal = 0;
        for value in self.area_values(area) {
            if let Val::Num(value) = value? {
                equal += usize::from(value == target);
                ahead += usize::from(if ascending { value < target } else { value > target });
            }
        }
        if equal == 0 {
            return Err(NA);
        }
        let rank = (ahead + 1) as f64;
        finite(if name == "RANK.AVG" { rank + (equal - 1) as f64 / 2.0 } else { rank })
    }

    fn mode_frequencies(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<BTreeMap<u64, (usize, usize)>> {
        let mut frequencies = BTreeMap::<u64, (usize, usize)>::new();
        let mut index = 0;
        self.fold_numbers(home, arguments, (), |(), value| {
            let key = if value == 0.0 { 0 } else { value.to_bits() };
            frequencies.entry(key).or_insert((0, index)).0 += 1;
            index += 1;
        })?;
        Ok(frequencies)
    }

    fn mode(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        self.mode_frequencies(home, arguments)?.into_iter().filter(|(_, (count, _))| *count > 1)
            .max_by_key(|(_, (count, first))| (*count, std::cmp::Reverse(*first)))
            .map(|(value, _)| Val::Num(f64::from_bits(value))).ok_or(NA)
    }

    pub(super) fn modes(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Vec<f64>> {
        let frequencies = self.mode_frequencies(home, arguments)?;
        let highest = frequencies.values().map(|(count, _)| *count).max().filter(|count| *count > 1).ok_or(NA)?;
        let mut result = Vec::new();
        for (value, (count, first)) in frequencies {
            if count == highest {
                if result.len() >= super::MAX_ARRAY_FORMULA_CELLS { return Err(super::Fail::Unsupported); }
                result.push((first, f64::from_bits(value)));
            }
        }
        result.sort_unstable_by_key(|(first, _)| *first);
        Ok(result.into_iter().map(|(_, value)| value).collect())
    }
}

fn trimmed_mean(mut values: Vec<f64>, fraction: f64) -> Eval<Val> {
    if values.is_empty() { return Err(DIV0); }
    let discard = (values.len() as f64 * fraction / 2.0).floor() as usize;
    let retained = values.len() - discard * 2;
    if discard != 0 {
        values.select_nth_unstable_by(discard, f64::total_cmp);
        values[discard..].select_nth_unstable_by(retained, f64::total_cmp);
    }
    let middle = &values[discard..discard + retained];
    let scale = middle.iter().map(|value| value.abs()).fold(0.0, f64::max);
    if scale == 0.0 { return finite(0.0); }
    finite((middle.iter().map(|value| value / scale).sum::<f64>() / retained as f64) * scale)
}

fn percentile(mut values: Vec<f64>, fraction: f64, exclusive: bool) -> Eval<Val> {
    if values.is_empty() || !(0.0..=1.0).contains(&fraction) {
        return Err(NUM);
    }
    let last = (values.len() - 1) as f64;
    let offset = if exclusive { fraction * (last + 2.0) - 1.0 } else { fraction * last };
    if !(0.0..=last).contains(&offset) {
        return Err(NUM);
    }
    let index = offset.floor() as usize;
    let weight = offset.fract();
    let (_, left, higher) = values.select_nth_unstable_by(index, f64::total_cmp);
    if weight == 0.0 {
        return finite(*left);
    }
    let right = higher.iter().copied().min_by(f64::total_cmp).ok_or(NUM)?;
    finite(if left.signum() == right.signum() {
        (right - *left).mul_add(weight, *left)
    } else {
        (*left * (1.0 - weight)) + (right * weight)
    })
}

fn moments(name: &str, values: &[f64]) -> Eval<Val> {
    let minimum = match name {
        "VAR" | "VAR.S" | "VARA" | "STDEV" | "STDEV.S" | "STDEVA" | "SKEW.P" => 2,
        "SKEW" => 3,
        "KURT" => 4,
        _ => 1,
    };
    if values.len() < minimum {
        return Err(DIV0);
    }
    let count = values.len() as f64;
    let scale = values.iter().map(|value| value.abs()).fold(0.0, f64::max);
    if scale == 0.0 {
        return if matches!(name, "SKEW" | "SKEW.P" | "KURT") { Err(DIV0) } else { Ok(Val::Num(0.0)) };
    }
    let origin = values[0] / scale;
    let mean_delta = values.iter().map(|value| value / scale - origin).sum::<f64>() / count;
    if name == "AVERAGEA" {
        return finite((origin + mean_delta) * scale);
    }
    let deviations = values.iter().map(|value| (value / scale - origin) - mean_delta);
    if name == "AVEDEV" {
        return finite((deviations.map(f64::abs).sum::<f64>() / count) * scale);
    }
    let squares = deviations.clone().map(|delta| delta * delta).sum::<f64>();
    match name {
        "DEVSQ" => finite((squares.sqrt() * scale).powi(2)),
        "STDEV.P" | "STDEVP" | "STDEVPA" => finite((squares / count).sqrt() * scale),
        "STDEV.S" | "STDEV" | "STDEVA" => finite((squares / (count - 1.0)).sqrt() * scale),
        "VAR.P" | "VARP" | "VARPA" => finite(((squares / count).sqrt() * scale).powi(2)),
        "VAR.S" | "VAR" | "VARA" => finite(((squares / (count - 1.0)).sqrt() * scale).powi(2)),
        "KURT" | "SKEW" | "SKEW.P" if squares == 0.0 => Err(DIV0),
        "SKEW" | "SKEW.P" => {
            let denominator = if name == "SKEW.P" { count } else { count - 1.0 };
            let deviation = (squares / denominator).sqrt();
            let cubes = deviations.map(|delta| (delta / deviation).powi(3)).sum::<f64>();
            finite(if name == "SKEW.P" { cubes / count } else { cubes * count / ((count - 1.0) * (count - 2.0)) })
        }
        "KURT" => {
            let deviation = (squares / (count - 1.0)).sqrt();
            let fourth = deviations.map(|delta| (delta / deviation).powi(4)).sum::<f64>();
            finite((count * (count + 1.0) * fourth / (count - 1.0) - 3.0 * (count - 1.0).powi(2)) / ((count - 2.0) * (count - 3.0)))
        }
        _ => unreachable!("recognized statistic"),
    }
}
