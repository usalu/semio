//! 🧮️ Bounded single-column worksheet grouping.

use super::{Eval, Expr, Fail, Matrix, ShapeContext, Val, NUM, VALUE};
use std::cmp::Ordering;

enum GroupKey { Number(f64), Text(String) }

impl GroupKey {
    fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Number(a), Self::Number(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            (Self::Text(a), Self::Text(b)) => a.cmp(b),
            (Self::Number(_), Self::Text(_)) => Ordering::Less,
            (Self::Text(_), Self::Number(_)) => Ordering::Greater,
        }
    }
}

struct Group { sort_key: GroupKey, key: Val, sum: f64, compensation: f64, count: usize, minimum: f64, maximum: f64 }

impl ShapeContext<'_, '_> {
    pub(super) fn groupby(&self, arguments: &[Option<Expr>], remaining: &mut usize) -> Eval<Matrix> {
        let argument = |index: usize| arguments.get(index).and_then(Option::as_ref);
        if !(3..=8).contains(&arguments.len()) { return Err(VALUE); }
        if argument(3).is_none() || argument(4).is_none() || self.number(argument(3), 0.0, remaining)? != 0.0 || self.number(argument(4), 0.0, remaining)? != 0.0 { return Err(Fail::Unsupported); }
        if argument(6).is_some() || argument(7).is_some() && self.number(argument(7), 0.0, remaining)? != 0.0 { return Err(Fail::Unsupported); }
        let order = self.number(argument(5), 1.0, remaining)?.trunc();
        if !matches!(order, 1.0 | -1.0 | 2.0 | -2.0) { return Err(Fail::Unsupported); }
        let Some(Expr::Name(function)) = argument(2) else { return Err(Fail::Unsupported) };
        let function = function.to_ascii_uppercase();
        if !matches!(function.as_str(), "SUM" | "COUNT" | "AVERAGE" | "MIN" | "MAX") { return Err(Fail::Unsupported); }
        let keys = self.input(argument(0).ok_or(VALUE)?, remaining)?;
        let values = self.input(argument(1).ok_or(VALUE)?, remaining)?;
        if keys.cols != 1 || values.cols != 1 || keys.rows != values.rows { return Err(VALUE); }
        let mut rows = Vec::with_capacity(keys.rows);
        for row in 0..keys.rows {
            let key = keys.at(row, 0)?;
            if !matches!(key, Val::Text(_) | Val::Num(_)) { return Err(Fail::Unsupported); }
            let Val::Num(number) = values.at(row, 0)? else { return Err(Fail::Unsupported) };
            if !number.is_finite() || matches!(key, Val::Num(n) if !n.is_finite()) { return Err(NUM); }
            let sort_key = match &key {
                Val::Num(value) => GroupKey::Number(*value),
                Val::Text(text) => { self.calc.spend(text.len())?; GroupKey::Text(text.to_lowercase()) },
                _ => return Err(Fail::Unsupported),
            };
            rows.push((sort_key, key, number));
        }
        self.calc.spend(rows.len().saturating_mul((usize::BITS - rows.len().leading_zeros()) as usize + 1))?;
        rows.sort_by(|a, b| a.0.compare(&b.0));
        let mut groups: Vec<Group> = Vec::new();
        for (sort_key, key, value) in rows {
            if groups.last().is_none_or(|group| !group.sort_key.compare(&sort_key).is_eq()) {
                groups.push(Group { sort_key, key, sum: 0.0, compensation: 0.0, count: 0, minimum: value, maximum: value });
            }
            let group = groups.last_mut().ok_or(Fail::Unsupported)?;
            let adjusted = value - group.compensation;
            let total = group.sum + adjusted;
            group.compensation = (total - group.sum) - adjusted;
            group.sum = total;
            group.count += 1;
            group.minimum = group.minimum.min(value);
            group.maximum = group.maximum.max(value);
        }
        let mut output = Vec::with_capacity(groups.len());
        for group in groups {
            let value = match function.as_str() { "SUM" => group.sum, "COUNT" => group.count as f64, "AVERAGE" => group.sum / group.count as f64, "MIN" => group.minimum, "MAX" => group.maximum, _ => return Err(Fail::Unsupported) };
            if !value.is_finite() { return Err(NUM); }
            output.push((group.key, value));
        }
        if order.abs() == 2.0 { output.sort_by(|a, b| { let compared = a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal); if order < 0.0 { compared.reverse() } else { compared } }); }
        else if order < 0.0 { output.reverse(); }
        Matrix::new(output.len(), 2, |row, col| Ok(if col == 0 { output[row].0.clone() } else { Val::Num(output[row].1) }))
    }
}
