//! 🧮️ Evaluates aligned conditional ranges over the worksheet's sparse cell index.

use super::{criteria::Criterion, finite, Area, Calc, Eval, Expr, Fail, Operand, Val, XlsxCellValue, VALUE, XLSX_MAX_COLUMN, XLSX_MAX_ROW};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ConditionalAggregate {
    Sum,
    Average,
    AverageIgnoringBooleans,
}

impl Area {
    fn shape(&self) -> (u32, u32) {
        (self.rows.1 - self.rows.0 + 1, self.cols.1 - self.cols.0 + 1)
    }
}

struct ConditionalRange {
    area: Area,
    criterion: Criterion,
    blank_matches: bool,
}

impl ConditionalRange {
    fn offset(&self, (row, column): (u32, u32)) -> (u32, u32) {
        (row - self.area.rows.0, column - self.area.cols.0)
    }

    fn matches(&self, stored: Option<&XlsxCellValue>, value: Eval<Val>) -> Eval<bool> {
        let value = match value {
            Ok(Val::Empty) if matches!(stored, Some(XlsxCellValue::Formula { .. })) => Ok(Val::Num(0.0)),
            value => value,
        };
        self.criterion.matches(value)
    }
}

impl Calc<'_> {
    pub(super) fn count_if(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.is_empty() || arguments.len() % 2 != 0 || arguments.len() > 254 {
            return Err(VALUE);
        }
        let first = self.conditional_range(home, &arguments[..2])?;
        let (height, width) = first.area.shape();
        let extent = u64::from(height) * u64::from(width);
        let mut count;
        if arguments.len() == 2 {
            count = if first.blank_matches { extent } else { 0 };
            let area = &first.area;
            for (stored, value) in self.area_cells(area.first_sheet, area.rows, area.cols) {
                let matches = first.matches(stored, value)?;
                count = count - u64::from(first.blank_matches) + u64::from(matches);
            }
        } else {
            let terms = std::iter::once(Ok(first)).chain(arguments[2..].chunks_exact(2).map(|args| self.conditional_range(home, args))).collect::<Eval<Vec<_>>>()?;
            if terms.iter().any(|term| term.area.shape() != (height, width)) {
                return Err(VALUE);
            }
            count = self.count_aligned_conditions(&terms, extent)?;
        }
        Ok(Val::Num(count as f64))
    }

    pub(super) fn aggregate_if(&self, home: usize, arguments: &[Option<Expr>], aggregate: ConditionalAggregate) -> Eval<Val> {
        let (criteria, values) = self.conditional_value_areas(home, arguments)?;
        let condition = self.make_condition(home, criteria, arguments[1].as_ref().ok_or(VALUE)?)?;
        self.aggregate_aligned_conditions(&values, &[condition], aggregate)
    }

    pub(super) fn conditional_value_areas(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<(Area, Area)> {
        let criteria = self.conditional_area(home, arguments.first().and_then(Option::as_ref).ok_or(VALUE)?)?;
        let mut values = arguments.get(2).and_then(Option::as_ref)
            .map_or(Ok(criteria), |arg| self.conditional_area(home, arg))?;
        let (height, width) = criteria.shape();
        values.rows.1 = values.rows.0.checked_add(height - 1).filter(|row| *row <= XLSX_MAX_ROW).ok_or(super::REF)?;
        values.cols.1 = values.cols.0.checked_add(width - 1).filter(|col| *col <= XLSX_MAX_COLUMN).ok_or(super::REF)?;
        Ok((criteria, values))
    }

    pub(super) fn aggregate_ifs(&self, home: usize, arguments: &[Option<Expr>], aggregate: ConditionalAggregate) -> Eval<Val> {
        if arguments.len() < 3 || arguments.len() % 2 == 0 || arguments.len() > 255 {
            return Err(VALUE);
        }
        let values = self.conditional_area(home, arguments[0].as_ref().ok_or(VALUE)?)?;
        let terms = arguments[1..].chunks_exact(2)
            .map(|pair| self.conditional_range(home, pair))
            .collect::<Eval<Vec<_>>>()?;
        if terms.iter().any(|term| term.area.shape() != values.shape()) {
            return Err(VALUE);
        }
        self.aggregate_aligned_conditions(&values, &terms, aggregate)
    }

    fn conditional_area(&self, home: usize, reference: &Expr) -> Eval<Area> {
        let area = match reference {
            Expr::Cell(_) | Expr::Range(..) | Expr::SheetSpan { .. } => self.reference_area(home, reference)?,
            Expr::Name(name) => {
                let Operand::Area(area) = self.named_operand(home, name)? else { return Err(VALUE) };
                area
            }
            _ => return Err(VALUE),
        };
        if area.first_sheet != area.last_sheet || area.rows.0 == 0 || area.rows.1 > XLSX_MAX_ROW || area.cols.1 > XLSX_MAX_COLUMN {
            return Err(Fail::Unsupported);
        }
        Ok(area)
    }

    fn conditional_range(&self, home: usize, args: &[Option<Expr>]) -> Eval<ConditionalRange> {
        let area = self.conditional_area(home, args[0].as_ref().ok_or(VALUE)?)?;
        self.make_condition(home, area, args[1].as_ref().ok_or(VALUE)?)
    }

    fn make_condition(&self, home: usize, area: Area, expression: &Expr) -> Eval<ConditionalRange> {
        let criterion = Criterion::from_value(self.scalar(home, expression)?)?;
        let blank_matches = criterion.includes_blank_cell();
        Ok(ConditionalRange { area, criterion, blank_matches })
    }

    fn aggregate_aligned_conditions(&self, values: &Area, terms: &[ConditionalRange], aggregate: ConditionalAggregate) -> Eval<Val> {
        let mut sum = 0.0;
        let mut count = 0u64;
        if self.area_has_missing_array_cache(values.first_sheet, values.rows, values.cols) {
            return Err(Fail::Unresolved);
        }
        'values: for ((row, column), stored) in Self::area_entries(&self.cells[values.first_sheet], values.rows, values.cols) {
            let offset = (row - values.rows.0, column - values.cols.0);
            for term in terms {
                let area = &term.area;
                let position = (area.rows.0 + offset.0, area.cols.0 + offset.1);
                let criterion_cell = self.cells[area.first_sheet].get(&position).copied();
                let criterion_value = self.stored_cell_value(area.first_sheet, position.0, position.1, criterion_cell);
                if !term.matches(criterion_cell, criterion_value)? {
                    continue 'values;
                }
            }
            match self.stored_cell_value(values.first_sheet, row, column, Some(stored))? {
                Val::Num(value) => { sum += value; count += 1; }
                Val::Bool(value) if aggregate != ConditionalAggregate::AverageIgnoringBooleans => {
                    sum += f64::from(u8::from(value));
                    count += 1;
                }
                Val::Empty | Val::Text(_) | Val::Bool(_) => {}
            }
        }
        match aggregate {
            ConditionalAggregate::Sum => finite(sum),
            _ if count == 0 => Err(super::DIV0),
            _ => finite(sum / count as f64),
        }
    }

    fn count_aligned_conditions(&self, terms: &[ConditionalRange], extent: u64) -> Eval<u64> {
        let default_matches = terms.iter().filter(|term| term.blank_matches).count();
        let all_blanks_match = default_matches == terms.len();
        let mut count = if all_blanks_match { extent } else { 0 };
        let mut heads = BinaryHeap::with_capacity(terms.len());
        let mut inputs = Vec::with_capacity(terms.len());
        for (index, term) in terms.iter().enumerate() {
            let area = &term.area;
            if self.area_has_missing_array_cache(area.first_sheet, area.rows, area.cols) {
                return Err(Fail::Unresolved);
            }
            let mut cells = Self::area_entries(&self.cells[area.first_sheet], area.rows, area.cols).peekable();
            if let Some((coordinate, _)) = cells.peek() {
                heads.push(Reverse((term.offset(*coordinate), index)));
            }
            inputs.push(cells);
        }
        while let Some(&Reverse((offset, _))) = heads.peek() {
            let mut matched = default_matches;
            while let Some(&Reverse((next, index))) = heads.peek() {
                if next != offset {
                    break;
                }
                heads.pop();
                let term = &terms[index];
                let cells = &mut inputs[index];
                let ((row, column), stored) = cells.next().expect("queued cell");
                let value = self.stored_cell_value(term.area.first_sheet, row, column, Some(stored));
                matched = matched - usize::from(term.blank_matches) + usize::from(term.matches(Some(stored), value)?);
                if let Some((coordinate, _)) = cells.peek() {
                    heads.push(Reverse((term.offset(*coordinate), index)));
                }
            }
            count = count - u64::from(all_blanks_match) + u64::from(matched == terms.len());
        }
        Ok(count)
    }
}
