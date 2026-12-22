//! 🧮️ Bounded two-axis worksheet grouping.

use super::{Eval, Expr, Fail, Matrix, ShapeContext, Val, NUM, VALUE};
use std::cmp::Ordering;

#[derive(Clone)]
enum Key { Number(f64), Text(String) }
impl Key {
    fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Number(a), Self::Number(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            (Self::Text(a), Self::Text(b)) => a.cmp(b),
            (Self::Number(_), Self::Text(_)) => Ordering::Less,
            (Self::Text(_), Self::Number(_)) => Ordering::Greater,
        }
    }
}

#[derive(Clone)]
struct Aggregate { sum: f64, correction: f64, count: usize, minimum: f64, maximum: f64 }

impl ShapeContext<'_, '_> {
    fn pivot_key(&self, value: Val) -> Eval<(Key, Val)> {
        let key = match &value {
            Val::Num(n) if n.is_finite() => Key::Number(*n),
            Val::Text(text) => { self.calc.spend(text.len())?; Key::Text(text.to_lowercase()) },
            Val::Num(_) => return Err(NUM),
            _ => return Err(Fail::Unsupported),
        };
        Ok((key, value))
    }

    pub(super) fn pivotby(&self, arguments: &[Option<Expr>], remaining: &mut usize) -> Eval<Matrix> {
        let arg = |index: usize| arguments.get(index).and_then(Option::as_ref);
        if !(8..=11).contains(&arguments.len()) { return Err(VALUE); }
        if arg(4).is_none() || arg(5).is_none() || arg(7).is_none() || self.number(arg(4), 0.0, remaining)? != 0.0 || self.number(arg(5), 0.0, remaining)? != 0.0 || self.number(arg(7), 0.0, remaining)? != 0.0 || arg(9).is_some() || arg(10).is_some() { return Err(Fail::Unsupported); }
        let row_order = self.number(arg(6), 1.0, remaining)?.trunc();
        let col_order = self.number(arg(8), 1.0, remaining)?.trunc();
        if !matches!(row_order, 1.0 | -1.0) || !matches!(col_order, 1.0 | -1.0) { return Err(Fail::Unsupported); }
        let Some(Expr::Name(function)) = arg(3) else { return Err(Fail::Unsupported) };
        let function = function.to_ascii_uppercase();
        if !matches!(function.as_str(), "SUM" | "COUNT" | "AVERAGE" | "MIN" | "MAX") { return Err(Fail::Unsupported); }
        let rows = self.input(arg(0).ok_or(VALUE)?, remaining)?;
        let cols = self.input(arg(1).ok_or(VALUE)?, remaining)?;
        let values = self.input(arg(2).ok_or(VALUE)?, remaining)?;
        if rows.cols != 1 || cols.cols != 1 || values.cols != 1 || rows.rows != cols.rows || rows.rows != values.rows { return Err(VALUE); }
        let mut entries = Vec::with_capacity(rows.rows);
        let mut row_axis = Vec::with_capacity(rows.rows);
        let mut col_axis = Vec::with_capacity(rows.rows);
        for index in 0..rows.rows {
            let (row_key, row_value) = self.pivot_key(rows.at(index, 0)?)?;
            let (col_key, col_value) = self.pivot_key(cols.at(index, 0)?)?;
            let Val::Num(number) = values.at(index, 0)? else { return Err(Fail::Unsupported) };
            if !number.is_finite() { return Err(NUM); }
            row_axis.push((row_key.clone(), row_value)); col_axis.push((col_key.clone(), col_value));
            entries.push((row_key, col_key, number));
        }
        self.calc.spend(rows.rows.saturating_mul((usize::BITS - rows.rows.leading_zeros()) as usize + 1).saturating_mul(2))?;
        row_axis.sort_by(|a, b| a.0.compare(&b.0)); row_axis.dedup_by(|a, b| a.0.compare(&b.0).is_eq());
        col_axis.sort_by(|a, b| a.0.compare(&b.0)); col_axis.dedup_by(|a, b| a.0.compare(&b.0).is_eq());
        let (height, width) = (row_axis.len() + 1, col_axis.len() + 1);
        Matrix::check_size(height, width)?;
        self.calc.spend(height.saturating_mul(width))?;
        let mut grid: Vec<Option<Aggregate>> = vec![None; row_axis.len() * col_axis.len()];
        for (row, col, value) in entries {
            let r = row_axis.binary_search_by(|item| item.0.compare(&row)).map_err(|_| Fail::Unsupported)?;
            let c = col_axis.binary_search_by(|item| item.0.compare(&col)).map_err(|_| Fail::Unsupported)?;
            let aggregate = grid[r * col_axis.len() + c].get_or_insert(Aggregate { sum: 0.0, correction: 0.0, count: 0, minimum: value, maximum: value });
            let adjusted = value - aggregate.correction; let next = aggregate.sum + adjusted;
            aggregate.correction = (next - aggregate.sum) - adjusted; aggregate.sum = next; aggregate.count += 1;
            aggregate.minimum = aggregate.minimum.min(value); aggregate.maximum = aggregate.maximum.max(value);
        }
        if function != "SUM" && grid.iter().any(Option::is_none) { return Err(Fail::Unsupported); }
        Matrix::new(height, width, |row, col| {
            if row == 0 && col == 0 { return Ok(Val::Text(String::new())); }
            let r = if row_order < 0.0 && row > 0 { height - 1 - row } else { row.saturating_sub(1) };
            let c = if col_order < 0.0 && col > 0 { width - 1 - col } else { col.saturating_sub(1) };
            if row == 0 { return Ok(col_axis[c].1.clone()); }
            if col == 0 { return Ok(row_axis[r].1.clone()); }
            let Some(group) = &grid[r * col_axis.len() + c] else { return Ok(Val::Text(String::new())) };
            let n = match function.as_str() { "SUM" => group.sum, "COUNT" => group.count as f64, "AVERAGE" => group.sum / group.count as f64, "MIN" => group.minimum, "MAX" => group.maximum, _ => return Err(Fail::Unsupported) };
            if !n.is_finite() { Err(NUM) } else { Ok(Val::Num(n)) }
        })
    }
}
