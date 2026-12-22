//! 🧮️ Evaluates worksheet criteria aggregates over sparse, aligned ranges.

use super::Criterion;
use super::super::{array_calculation::worksheet_array_values, finite, Area, Calc, Eval, Expr, Fail, Operand, Val, DIV0, VALUE, XLSX_MAX_COLUMN, XLSX_MAX_ROW};
use std::collections::BTreeSet;

type Criteria = [(Area, Criterion)];

fn dimensions(area: &Area) -> (u32, u32) {
    (area.rows.1 - area.rows.0 + 1, area.cols.1 - area.cols.0 + 1)
}

fn fit_from_anchor(area: Area, size: (u32, u32)) -> Eval<Area> {
    let last_row = area.rows.0.checked_add(size.0 - 1).filter(|row| *row <= XLSX_MAX_ROW).ok_or(VALUE)?;
    let last_col = area.cols.0.checked_add(size.1 - 1).filter(|col| *col <= XLSX_MAX_COLUMN).ok_or(VALUE)?;
    Ok(Area { rows: (area.rows.0, last_row), cols: (area.cols.0, last_col), ..area })
}

impl Calc<'_> {
    pub(in super::super) fn criteria_aggregate(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let range = |index: usize| {
            let expression = arguments.get(index).and_then(Option::as_ref).ok_or(VALUE)?;
            match self.operand(home, expression)? {
                Operand::Area(area) if area.first_sheet == area.last_sheet => Ok(area),
                Operand::Area(_) => Err(Fail::Unsupported),
                _ => Err(VALUE),
            }
        };
        let single = matches!(name, "COUNTIF" | "SUMIF" | "AVERAGEIF");
        let counting = matches!(name, "COUNTIF" | "COUNTIFS");
        let (output, start, end) = if single {
            let arity = if counting { 2..=2 } else { 2..=3 };
            if !arity.contains(&arguments.len()) { return Err(VALUE); }
            let output = if counting { None } else {
                let source = range(0)?;
                let target = if arguments.get(2).is_some_and(Option::is_some) {
                    fit_from_anchor(range(2)?, dimensions(&source))?
                } else {
                    source
                };
                Some(target)
            };
            (output, 0, 2)
        } else {
            let start = usize::from(!counting);
            let count = arguments.len().saturating_sub(start);
            if !(2..=254).contains(&count) || count % 2 != 0 { return Err(VALUE); }
            (if counting { None } else { Some(range(0)?) }, start, arguments.len())
        };
        let mut criteria = Vec::with_capacity((end - start) / 2);
        let size = match &output { Some(output) => dimensions(output), None => dimensions(&range(start)?) };
        for position in (start..end).step_by(2) {
            let area = range(position)?;
            if dimensions(&area) != size { return Err(VALUE); }
            if self.area_has_uncertain_array(area.first_sheet, area.rows, area.cols) { return Err(Fail::Unresolved); }
            criteria.push((area, Criterion::from_value(self.argument(home, arguments, position + 1)?)?));
        }
        let Some(output) = output else { return self.count_matching(&criteria, size); };
        if self.area_has_uncertain_array(output.first_sheet, output.rows, output.cols) { return Err(Fail::Unresolved); }
        let reduce: fn(f64, f64) -> f64 = match name {
            "MAXIFS" => f64::max,
            "MINIFS" => f64::min,
            _ => |sum, value| sum + value,
        };
        let mut result = None;
        let mut count = 0u64;
        for ((row, col), _) in Calc::area_entries(&self.cells[output.first_sheet], output.rows, output.cols) {
            self.spend(1)?;
            if !self.matches_all(&criteria, row - output.rows.0, col - output.cols.0, name == "AVERAGEIFS")? { continue; }
            let value = match self.cell_value(output.first_sheet, row, col)? {
                Val::Num(value) => value,
                Val::Bool(value) if matches!(name, "SUMIF" | "SUMIFS" | "AVERAGEIFS") => f64::from(u8::from(value)),
                _ => continue,
            };
            result = Some(result.map_or(value, |previous| reduce(previous, value)));
            count += 1;
        }
        if matches!(name, "AVERAGEIF" | "AVERAGEIFS") {
            return if let Some(result) = result { finite(result / count as f64) } else { Err(DIV0) };
        }
        finite(result.unwrap_or(0.0))
    }

    fn matches_all(&self, criteria: &Criteria, row: u32, col: u32, zero_blanks: bool) -> Eval<bool> {
        for (area, criterion) in criteria {
            let value = self.cell_value(area.first_sheet, area.rows.0 + row, area.cols.0 + col);
            let value = if zero_blanks && matches!(value, Ok(Val::Empty)) && !criterion.includes_blank_cell() { Ok(Val::Num(0.0)) } else { value };
            if !criterion.matches(value)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn count_matching(&self, criteria: &Criteria, size: (u32, u32)) -> Eval<Val> {
        if let Some((driver, _)) = criteria.iter().find(|(_, criterion)| !criterion.includes_blank_cell()) {
            let mut count = 0u64;
            for ((row, col), _) in Calc::area_entries(&self.cells[driver.first_sheet], driver.rows, driver.cols) {
                count += u64::from(self.matches_all(criteria, row - driver.rows.0, col - driver.cols.0, false)?);
            }
            return finite(count as f64);
        }
        let mut count = u64::from(size.0) * u64::from(size.1);
        let mut seen = BTreeSet::new();
        for (area, _) in criteria {
            for ((row, col), _) in Calc::area_entries(&self.cells[area.first_sheet], area.rows, area.cols) {
                let relative = (row - area.rows.0, col - area.cols.0);
                self.spend(1)?;
                if seen.insert(relative) && !self.matches_all(criteria, relative.0, relative.1, false)? { count -= 1; }
            }
        }
        finite(count as f64)
    }

    pub(in super::super) fn sum_product(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        let [Some(first), rest @ ..] = arguments else { return Err(VALUE) };
        if arguments.len() > 255 { return Err(VALUE); }
        let numeric = |value: Eval<Val>| Ok(match value? { Val::Num(number) => number, _ => 0.0 });
        let (rows, cols, values) = worksheet_array_values(self, home, first)?;
        let mut products = values.into_iter().map(numeric).collect::<Eval<Vec<_>>>()?;
        for argument in rest {
            let (height, width, values) = worksheet_array_values(self, home, argument.as_ref().ok_or(VALUE)?)?;
            if (height, width) != (rows, cols) { return Err(VALUE); }
            self.spend(values.len())?;
            for (product, value) in products.iter_mut().zip(values) {
                *product *= numeric(value)?;
            }
        }
        finite(products.into_iter().sum())
    }
}
