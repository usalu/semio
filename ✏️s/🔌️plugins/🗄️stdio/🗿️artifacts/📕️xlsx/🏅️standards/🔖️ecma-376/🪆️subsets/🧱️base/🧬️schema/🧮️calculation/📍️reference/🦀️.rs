//! 📍️ Scalar worksheet reference functions.

use super::*;

#[path = "🧭️r1c1/🦀️.rs"]
mod r1c1;

impl Calc<'_> {
    pub(super) fn dynamic_reference(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Area> {
        if self.visiting.borrow().len() >= 128 { return Err(Fail::Unsupported); }
        match name {
            "ANCHORARRAY" => {
                let [Some(anchor)] = arguments else { return Err(REF) };
                let Operand::Area(area) = self.operand(home, anchor)? else { return Err(REF) };
                if area.first_sheet != area.last_sheet || area.rows.0 != area.rows.1 || area.cols.0 != area.cols.1 { return Err(REF); }
                let (sheet, row, col) = (area.first_sheet, area.rows.0, area.cols.0);
                let group = self.array_at(sheet, row, col).filter(|group| group.dynamic && group.first_row == row && group.first_col == col).ok_or(REF)?;
                if !self.array_stable(sheet, group) { return Err(Fail::Unresolved); }
                Ok(Area { rows: (row, group.last_row), cols: (col, group.last_col), ..area })
            }
            "OFFSET" => {
                if !(3..=5).contains(&arguments.len()) { return Err(VALUE); }
                let base = arguments[0].as_ref().ok_or(VALUE)?;
                let Operand::Area(area) = self.operand(home, base)? else { return Err(VALUE) };
                if area.first_sheet != area.last_sheet { return Err(Fail::Unsupported); }
                let integer = |number: f64| {
                    let number = number.trunc();
                    if !number.is_finite() || number < i64::MIN as f64 || number >= i64::MAX as f64 { Err(REF) } else { Ok(number as i64) }
                };
                let row_offset = integer(self.argument(home, arguments, 1)?.number()?)?;
                let col_offset = integer(self.argument(home, arguments, 2)?.number()?)?;
                let height = if arguments.get(3).is_some_and(Option::is_some) { integer(self.argument(home, arguments, 3)?.number()?)? } else { i64::from(area.rows.1 - area.rows.0 + 1) };
                let width = if arguments.get(4).is_some_and(Option::is_some) { integer(self.argument(home, arguments, 4)?.number()?)? } else { i64::from(area.cols.1 - area.cols.0 + 1) };
                if height < 1 || width < 1 { return Err(REF); }
                let row = i64::from(area.rows.0).checked_add(row_offset).ok_or(REF)?;
                let col = i64::from(area.cols.0).checked_add(col_offset).ok_or(REF)?;
                let last_row = row.checked_add(height - 1).ok_or(REF)?;
                let last_col = col.checked_add(width - 1).ok_or(REF)?;
                if row < 1 || col < 0 || last_row > i64::from(XLSX_MAX_ROW) || last_col > i64::from(XLSX_MAX_COLUMN) { return Err(REF); }
                Ok(Area { first_sheet: area.first_sheet, last_sheet: area.last_sheet, rows: (row as u32, last_row as u32), cols: (col as u32, last_col as u32) })
            }
            "INDIRECT" => {
                if !(1..=2).contains(&arguments.len()) { return Err(VALUE); }
                let a1 = if arguments.get(1).is_some_and(Option::is_some) { self.argument(home, arguments, 1)?.boolean()? } else { true };
                let text = self.argument(home, arguments, 0)?.text();
                if text.len() > 131_068 { return Err(Fail::Unsupported); }
                if !a1 { return r1c1::parse(self, home, &text); }
                if text.contains(['[', ']']) { return Err(Fail::Unsupported); }
                let expression = parse_formula(&text).ok_or(REF)?;
                match expression {
                    Expr::Cell(_) | Expr::Range(..) => self.reference_area(home, &expression),
                    Expr::Name(ref name) if self.definition(home, name).is_some() => match self.named_operand(home, name)? { Operand::Area(area) => Ok(area), Operand::Value(_) => Err(REF) },
                    _ => Err(REF),
                }
            }
            _ => Err(Fail::Unsupported),
        }
    }

    pub(super) fn sheet_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() > 1 { return Err(VALUE); }
        let count = name == "SHEETS";
        let Some(expression) = arguments.first().and_then(Option::as_ref) else {
            return finite((if count { self.workbook.sheets.len() } else { home + 1 }) as f64);
        };
        let value = match self.operand(home, expression)? {
            Operand::Area(area) if count => area.last_sheet - area.first_sheet + 1,
            Operand::Area(area) => area.first_sheet + 1,
            Operand::Value(Val::Text(sheet)) if !count => self.sheet_index(&sheet).map_err(|_| NA)? + 1,
            _ => return Err(REF),
        };
        finite(value as f64)
    }

    pub(super) fn reference_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if name == "ADDRESS" { return self.address(home, arguments); }
        if arguments.is_empty() && matches!(name, "ROW" | "COLUMN") {
            let (row, col) = self.origin.borrow().last().copied().ok_or(Fail::Unsupported)?;
            return Ok(Val::Num(f64::from(if name == "ROW" { row } else { col + 1 })));
        }
        if arguments.len() != 1 { return Err(VALUE); }
        let expression = arguments[0].as_ref().ok_or(VALUE)?;
        let Operand::Area(area) = self.operand(home, expression)? else { return Err(VALUE) };
        if area.first_sheet != area.last_sheet { return Err(Fail::Unsupported); }
        Ok(Val::Num(f64::from(match name {
            "ROW" => area.rows.0,
            "COLUMN" => area.cols.0 + 1,
            "ROWS" => area.rows.1 - area.rows.0 + 1,
            "COLUMNS" => area.cols.1 - area.cols.0 + 1,
            "AREAS" => 1,
            _ => return Err(Fail::Unsupported),
        })))
    }

    fn address(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(2..=5).contains(&arguments.len()) { return Err(VALUE); }
        let row = self.argument(home, arguments, 0)?.number()?.trunc();
        let col = self.argument(home, arguments, 1)?.number()?.trunc();
        if row < 1.0 || row > f64::from(XLSX_MAX_ROW) || col < 1.0 || col > f64::from(XLSX_MAX_COLUMN + 1) { return Err(VALUE); }
        let style = if arguments.get(2).is_some_and(Option::is_some) { self.argument(home, arguments, 2)?.number()?.trunc() as i32 } else { 1 };
        if !(1..=4).contains(&style) { return Err(VALUE); }
        let a1 = if arguments.get(3).is_some_and(Option::is_some) { self.argument(home, arguments, 3)?.boolean()? } else { true };
        let (row_absolute, col_absolute) = (style <= 2, style == 1 || style == 3);
        let (row, col) = (row as u32, col as u32);
        let address = if a1 {
            a1_address(row, col, row_absolute, col_absolute)
        } else {
            format!("R{}C{}", if row_absolute { row.to_string() } else { format!("[{row}]") }, if col_absolute { col.to_string() } else { format!("[{col}]") })
        };
        if arguments.get(4).is_some_and(Option::is_some) {
            let sheet = self.argument(home, arguments, 4)?.text();
            if sheet.is_empty() { return Ok(Val::Text(address)); }
            Ok(Val::Text(format!("{}!{address}", semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::shared_formula::sheet_name_token(&sheet))))
        } else { Ok(Val::Text(address)) }
    }
}

pub(super) fn a1_address(row: u32, mut column: u32, row_absolute: bool, column_absolute: bool) -> String {
    let mut reversed = [0; 3];
    let mut len = 0;
    while column > 0 {
        column -= 1;
        reversed[len] = b'A' + (column % 26) as u8;
        len += 1;
        column /= 26;
    }
    let mut result = String::with_capacity(12);
    if column_absolute { result.push('$'); }
    result.extend(reversed[..len].iter().rev().map(|&letter| char::from(letter)));
    if row_absolute { result.push('$'); }
    result.push_str(&row.to_string());
    result
}
