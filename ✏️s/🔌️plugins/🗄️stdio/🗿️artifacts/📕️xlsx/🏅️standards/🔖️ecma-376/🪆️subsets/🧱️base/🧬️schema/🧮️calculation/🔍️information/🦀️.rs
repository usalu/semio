//! 🔍️ Reference and scalar worksheet information functions.

use super::*;

impl Calc<'_> {
    pub(super) fn cell_information(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(1..=2).contains(&arguments.len()) { return Err(VALUE); }
        let kind = self.argument(home, arguments, 0)?.text().to_ascii_lowercase();
        match kind.as_str() {
            "address" | "col" | "contents" | "row" | "type" => {}
            "color" | "filename" | "format" | "parentheses" | "prefix" | "protect" | "width" => return Err(Fail::Unsupported),
            _ => return Err(VALUE),
        }
        let Some(reference) = arguments.get(1).and_then(Option::as_ref) else { return Err(Fail::Unsupported); };
        let Operand::Area(area) = self.operand(home, reference)? else { return Err(VALUE); };
        if area.first_sheet != area.last_sheet { return Err(Fail::Unsupported); }
        let (sheet, row, col) = (area.first_sheet, area.rows.0, area.cols.0);
        match kind.as_str() {
            "address" if sheet == home => Ok(Val::Text(reference::a1_address(row, col + 1, true, true))),
            "address" => Err(Fail::Unsupported),
            "col" => Ok(Val::Num(f64::from(col + 1))),
            "row" => Ok(Val::Num(f64::from(row))),
            "contents" => self.cell_value(sheet, row, col).map(|value| match value { Val::Empty => Val::Num(0.0), other => other }),
            "type" => {
                if self.array_at(sheet, row, col).is_some() { return Err(Fail::Unsupported); }
                let code = match self.cells[sheet].get(&(row, col)) {
                    None | Some(XlsxCellValue::Empty) => "b",
                    Some(XlsxCellValue::SharedString(_) | XlsxCellValue::InlineString(_)) => "l",
                    _ => "v",
                };
                Ok(Val::Text(code.into()))
            }
            _ => Err(Fail::Unsupported),
        }
    }

    pub(super) fn extra_information(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() != 1 { return Err(VALUE); }
        let expr = arguments[0].as_ref();
        if name == "ISREF" {
            let Some(expr) = expr else { return Ok(Val::Bool(false)); };
            return match expr {
                Expr::Cell(_) | Expr::Range(..) | Expr::SheetSpan { .. } | Expr::Name(_) => match self.operand(home, expr) {
                    Ok(Operand::Area(_)) => Ok(Val::Bool(true)),
                    Ok(Operand::Value(_)) => Ok(Val::Bool(false)),
                    Err(Fail::Excel("#REF!")) => Ok(Val::Bool(false)),
                    Err(error) => Err(error),
                },
                Expr::Call(..) => Err(Fail::Unsupported),
                _ => Ok(Val::Bool(false)),
            };
        }
        if name == "ISFORMULA" || name == "FORMULATEXT" {
            let Some(expr) = expr else { return Err(VALUE); };
            if matches!(expr, Expr::Call(..)) { return Err(Fail::Unsupported); }
            let Operand::Area(area) = self.operand(home, expr)? else { return Err(VALUE); };
            if area.first_sheet != area.last_sheet { return Err(Fail::Unsupported); }
            let (sheet, row, col) = (area.first_sheet, area.rows.0, area.cols.0);
            if self.array_at(sheet, row, col).is_some() { return Err(Fail::Unsupported); }
            let formula = match self.cells[sheet].get(&(row, col)).copied() { Some(XlsxCellValue::Formula { expr, .. }) => Some(expr), _ => None };
            if name == "ISFORMULA" { return Ok(Val::Bool(formula.is_some())); }
            let expr = formula.ok_or(NA)?;
            let editor = semio_s_artifact_stdio_xlsx_base_vocabulary::formula::formula_editor_expression(expr.trim_start_matches('='));
            let text = format!("={editor}");
            if text.chars().count() > 8192 { return Err(NA); }
            return Ok(Val::Text(text));
        }
        let value = self.argument(home, arguments, 0);
        if name == "TYPE" {
            return match value {
                Ok(Val::Num(_) | Val::Empty) => Ok(Val::Num(1.0)),
                Ok(Val::Text(_)) => Ok(Val::Num(2.0)),
                Ok(Val::Bool(_)) => Ok(Val::Num(4.0)),
                Err(Fail::Excel(_)) => Ok(Val::Num(16.0)),
                Err(error) => Err(error),
            };
        }
        if name == "ERROR.TYPE" {
            return match value {
                Err(Fail::Excel(error)) => match error {
                    "#NULL!" => Ok(Val::Num(1.0)), "#DIV/0!" => Ok(Val::Num(2.0)),
                    "#VALUE!" => Ok(Val::Num(3.0)), "#REF!" => Ok(Val::Num(4.0)),
                    "#NAME?" => Ok(Val::Num(5.0)), "#NUM!" => Ok(Val::Num(6.0)),
                    "#N/A" => Ok(Val::Num(7.0)), _ => Err(Fail::Unsupported),
                },
                Err(error) => Err(error),
                Ok(_) => Err(NA),
            };
        }
        let value = value?;
        match name {
            "N" => Ok(Val::Num(match value { Val::Num(value) => value, Val::Bool(flag) => f64::from(u8::from(flag)), _ => 0.0 })),
            "ISODD" | "ISEVEN" => {
                if matches!(value, Val::Bool(_)) { return Err(VALUE); }
                let number = value.number()?.trunc().abs();
                let odd = number % 2.0 == 1.0;
                Ok(Val::Bool(if name == "ISODD" { odd } else { !odd }))
            }
            _ => Err(Fail::Unsupported),
        }
    }
}
