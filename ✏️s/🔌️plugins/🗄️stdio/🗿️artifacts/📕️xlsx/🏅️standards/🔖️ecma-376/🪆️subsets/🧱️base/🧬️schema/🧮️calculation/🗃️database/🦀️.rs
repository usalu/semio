//! 🗃️ Database aggregations over worksheet records and criteria rows.

use super::*;
use super::criteria::Criterion;

impl Calc<'_> {
    fn database_area(&self, home: usize, argument: Option<&Option<Expr>>) -> Eval<Area> {
        let expression = argument.and_then(Option::as_ref).ok_or(VALUE)?;
        let Operand::Area(area) = self.operand(home, expression)? else { return Err(VALUE) };
        if area.first_sheet != area.last_sheet { return Err(Fail::Unsupported); }
        Ok(area)
    }

    fn database_column(&self, area: &Area, field: &Val) -> Eval<u32> {
        let width = area.cols.1 - area.cols.0 + 1;
        if let Val::Num(value) = field {
            let index = value.trunc();
            if index < 1.0 || index > f64::from(width) { return Err(VALUE); }
            return Ok(area.cols.0 + index as u32 - 1);
        }
        let Val::Text(name) = field else { return Err(VALUE) };
        for col in area.cols.0..=area.cols.1 {
            if let Val::Text(header) = self.cell_value(area.first_sheet, area.rows.0, col)? {
                if header.eq_ignore_ascii_case(name) || header.to_lowercase() == name.to_lowercase() { return Ok(col); }
            }
        }
        Err(VALUE)
    }

    pub(super) fn database(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() != 3 { return Err(VALUE); }
        let database = self.database_area(home, arguments.first())?;
        let criteria = self.database_area(home, arguments.get(2))?;
        for area in [&database, &criteria] {
            if self.arrays.iter().any(|group| group.sheet == self.workbook.sheets[area.first_sheet].name && group.first_row <= area.rows.1 && area.rows.0 <= group.last_row && group.first_col <= area.cols.1 && area.cols.0 <= group.last_col) { return Err(Fail::Unsupported); }
        }
        let extent = u64::from(database.rows.1 - database.rows.0 + 1) * u64::from(criteria.rows.1 - criteria.rows.0 + 1) * u64::from(criteria.cols.1 - criteria.cols.0 + 1);
        if extent > 1_000_000 || criteria.rows.0 == criteria.rows.1 { return Err(Fail::Unsupported); }
        self.spend(extent as usize)?;
        let field = if arguments[1].is_none() {
            if !matches!(name, "DCOUNT" | "DCOUNTA") { return Err(VALUE); }
            None
        } else { Some(self.database_column(&database, &self.argument(home, arguments, 1)?)?) };
        let mut rows = Vec::new();
        for row in criteria.rows.0 + 1..=criteria.rows.1 {
            let mut terms = Vec::new();
            for col in criteria.cols.0..=criteria.cols.1 {
                let stored = self.cells[criteria.first_sheet].get(&(row, col)).copied();
                if matches!(stored, None | Some(XlsxCellValue::Empty)) { continue; }
                let header = self.cell_value(criteria.first_sheet, criteria.rows.0, col)?;
                let database_col = self.database_column(&database, &header).map_err(|error| if error == VALUE { Fail::Unsupported } else { error })?;
                let mut value = self.cell_value(criteria.first_sheet, row, col)?;
                if let Val::Text(text) = &mut value {
                    if !text.is_empty() && !text.starts_with('=') && !text.starts_with('<') && !text.starts_with('>') && !text.contains(['*', '?', '~']) && parse_number(text).is_none() && !text.eq_ignore_ascii_case("TRUE") && !text.eq_ignore_ascii_case("FALSE") { text.push('*'); }
                }
                terms.push((database_col, Criterion::from_value(value)?));
            }
            rows.push(terms);
        }
        let mut matched = 0u64;
        let mut count = 0u64;
        let (mut sum, mut product, mut minimum, mut maximum) = (0.0, 1.0, f64::INFINITY, f64::NEG_INFINITY);
        let (mut origin, mut mean, mut squared) = (None, 0.0, 0.0);
        let mut single = None;
        for row in database.rows.0 + 1..=database.rows.1 {
            let mut matches = false;
            for terms in &rows {
                let mut all = true;
                for (col, condition) in terms {
                    if !condition.matches(self.cell_value(database.first_sheet, row, *col))? { all = false; break; }
                }
                if all { matches = true; break; }
            }
            if !matches { continue; }
            matched += 1;
            let Some(col) = field else { continue; };
            let value = self.cell_value(database.first_sheet, row, col);
            if name == "DGET" { if matched == 1 { single = Some(value); } continue; }
            match value {
                Ok(Val::Num(number)) => {
                    count += 1;
                    sum += number;
                    product *= number;
                    minimum = minimum.min(number);
                    maximum = maximum.max(number);
                    let centered = number - *origin.get_or_insert(number);
                    let delta = centered - mean;
                    mean += delta / count as f64;
                    squared += delta * (centered - mean);
                }
                Ok(Val::Empty) => {},
                Ok(_) | Err(Fail::Excel(_)) if name == "DCOUNTA" => count += 1,
                Ok(_) | Err(Fail::Excel(_)) if name == "DCOUNT" => {},
                Ok(_) => {},
                Err(error) => return Err(error),
            }
        }
        match name {
            "DCOUNT" | "DCOUNTA" => Ok(Val::Num((if field.is_none() { matched } else { count }) as f64)),
            "DSUM" => finite(sum),
            "DAVERAGE" if count == 0 => Err(DIV0),
            "DAVERAGE" => finite(sum / count as f64),
            "DMIN" => finite(if count == 0 { 0.0 } else { minimum }),
            "DMAX" => finite(if count == 0 { 0.0 } else { maximum }),
            "DPRODUCT" => finite(if count == 0 { 0.0 } else { product }),
            "DVAR" | "DSTDEV" if count < 2 => Err(DIV0),
            "DVARP" | "DSTDEVP" if count == 0 => Err(DIV0),
            "DVAR" | "DVARP" | "DSTDEV" | "DSTDEVP" => {
                let divisor = if matches!(name, "DVAR" | "DSTDEV") { count - 1 } else { count };
                if !squared.is_finite() { return Err(NUM); }
                let variance = squared.max(0.0) / divisor as f64;
                finite(if matches!(name, "DSTDEV" | "DSTDEVP") { variance.sqrt() } else { variance })
            }
            "DGET" if matched == 0 => Err(VALUE),
            "DGET" if matched > 1 => Err(NUM),
            "DGET" => single.unwrap_or(Err(VALUE)),
            _ => Err(Fail::Unsupported),
        }
    }
}
