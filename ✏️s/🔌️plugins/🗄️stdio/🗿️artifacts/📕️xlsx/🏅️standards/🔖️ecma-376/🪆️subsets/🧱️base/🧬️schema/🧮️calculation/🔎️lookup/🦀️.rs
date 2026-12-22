//! 🔎️ Exact spreadsheet lookup over positional references.

use super::*;

fn matches_lookup(needle: &Val, value: &Val) -> bool {
    match (needle, value) {
        (Val::Text(pattern), Val::Text(value)) => {
            let mut tokens = Vec::new();
            let folded = pattern.to_lowercase();
            let mut chars = folded.chars().peekable();
            while let Some(c) = chars.next() {
                tokens.push(match c {
                    '~' if matches!(chars.peek(), Some('*' | '?' | '~')) => (0, chars.next().unwrap()),
                    '*' => (1, c),
                    '?' => (2, c),
                    _ => (0, c),
                });
            }
            let text: Vec<char> = value.to_lowercase().chars().collect();
            let (mut i, mut j, mut star, mut resume) = (0, 0, None, 0);
            while j < text.len() {
                match tokens.get(i) {
                    Some((1, _)) => { i += 1; star = Some(i); resume = j; }
                    Some((2, _)) => { i += 1; j += 1; }
                    Some((0, c)) if *c == text[j] => { i += 1; j += 1; }
                    _ if star.is_some() => { resume += 1; j = resume; i = star.unwrap(); }
                    _ => return false,
                }
            }
            while matches!(tokens.get(i), Some((1, _))) { i += 1; }
            i == tokens.len()
        }
        (Val::Num(a), Val::Num(b)) => a == b,
        (Val::Bool(a), Val::Bool(b)) => a == b,
        _ => false,
    }
}

impl Calc<'_> {
    fn lookup_offsets(&self, area: &Area, vertical: bool) -> Eval<Vec<u32>> {
        let rows = if vertical { area.rows } else { (area.rows.0, area.rows.0) };
        let cols = if vertical { (area.cols.0, area.cols.0) } else { area.cols };
        if self.arrays.iter().any(|group| group.sheet == self.workbook.sheets[area.first_sheet].name && group.first_row <= rows.1 && rows.0 <= group.last_row && group.first_col <= cols.1 && cols.0 <= group.last_col) { return Err(Fail::Unsupported); }
        Ok(Self::area_entries(&self.cells[area.first_sheet], rows, cols).map(|((row, col), _)| if vertical { row - rows.0 } else { col - cols.0 }).collect())
    }

    pub(super) fn index_lookup(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(2..=3).contains(&arguments.len()) { return Err(VALUE); }
        let expression = arguments.first().and_then(Option::as_ref).ok_or(VALUE)?;
        let Operand::Area(area) = self.operand(home, expression)? else { return Err(VALUE) };
        if area.first_sheet != area.last_sheet { return Err(Fail::Unsupported); }
        let mut row = self.argument(home, arguments, 1)?.number()?.trunc();
        let col = if arguments.get(2).is_some_and(Option::is_some) { self.argument(home, arguments, 2)?.number()?.trunc() } else if area.rows.0 == area.rows.1 { let column = row; row = 1.0; column } else { 1.0 };
        if row < 0.0 || col < 0.0 { return Err(VALUE); }
        if row == 0.0 || col == 0.0 { return Err(Fail::Unsupported); }
        if row > f64::from(area.rows.1 - area.rows.0 + 1) || col > f64::from(area.cols.1 - area.cols.0 + 1) { return Err(REF); }
        self.cell_value(area.first_sheet, area.rows.0 + row as u32 - 1, area.cols.0 + col as u32 - 1)
    }

    pub(super) fn modern_lookup(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let xlookup = name == "XLOOKUP";
        if !(if xlookup { 3..=6 } else { 2..=4 }).contains(&arguments.len()) { return Err(VALUE); }
        let needle = self.argument(home, arguments, 0)?;
        let needle = if matches!(needle, Val::Empty) { Val::Num(0.0) } else { needle };
        let expression = arguments.get(1).and_then(Option::as_ref).ok_or(VALUE)?;
        let Operand::Area(area) = self.operand(home, expression)? else { return Err(VALUE) };
        if area.first_sheet != area.last_sheet || (area.rows.0 != area.rows.1 && area.cols.0 != area.cols.1) { return Err(VALUE); }
        let vertical = area.cols.0 == area.cols.1;
        let length = if vertical { area.rows.1 - area.rows.0 + 1 } else { area.cols.1 - area.cols.0 + 1 };
        let offsets = self.lookup_offsets(&area, vertical)?;
        let output = if xlookup {
            let expr = arguments.get(2).and_then(Option::as_ref).ok_or(VALUE)?;
            let Operand::Area(output) = self.operand(home, expr)? else { return Err(VALUE) };
            if output.first_sheet != output.last_sheet || (vertical && (output.rows.1 - output.rows.0 + 1 != length || output.cols.0 != output.cols.1)) || (!vertical && (output.cols.1 - output.cols.0 + 1 != length || output.rows.0 != output.rows.1)) { return Err(Fail::Unsupported); }
            Some(output)
        } else { None };
        let mode_index = if xlookup { 4 } else { 2 };
        let search_index = mode_index + 1;
        let mode = if arguments.get(mode_index).is_some_and(Option::is_some) { self.argument(home, arguments, mode_index)?.number()?.trunc() as i32 } else { 0 };
        let search = if arguments.get(search_index).is_some_and(Option::is_some) { self.argument(home, arguments, search_index)?.number()?.trunc() as i32 } else { 1 };
        if !matches!(mode, -1..=2) || !matches!(search, -2 | -1 | 1 | 2) { return Err(Fail::Unsupported); }
        let mut candidate: Option<(u32, Val)> = None;
        if search.abs() == 2 {
            if mode == 2 { return Err(Fail::Unsupported); }
            let mut values = Vec::new();
            for &offset in &offsets {
                let value = self.cell_value(area.first_sheet, area.rows.0 + if vertical { offset } else { 0 }, area.cols.0 + if vertical { 0 } else { offset })?;
                if matches!((&needle, &value), (Val::Num(_), Val::Num(_)) | (Val::Text(_), Val::Text(_)) | (Val::Bool(_), Val::Bool(_))) { values.push((offset, value)); }
            }
            if search == -2 { values.reverse(); }
            let position = values.partition_point(|(_, value)| compare(value, &needle) == Ordering::Less);
            let equal = values.get(position).is_some_and(|(_, value)| compare(value, &needle) == Ordering::Equal);
            let selected = if equal { Some(position) } else if mode == -1 { position.checked_sub(1) } else if mode == 1 && position < values.len() { Some(position) } else { None };
            if let Some(index) = selected { candidate = Some(values[index].clone()); }
        }
        for step in 0..if search.abs() == 2 { 0 } else { offsets.len() } {
            let offset = if search == 1 { offsets[step] } else { offsets[offsets.len() - step - 1] };
            let row = area.rows.0 + if vertical { offset } else { 0 };
            let col = area.cols.0 + if vertical { 0 } else { offset };
            let value = match self.cell_value(area.first_sheet, row, col) { Ok(value) => value, Err(Fail::Excel(_)) => continue, Err(error) => return Err(error) };
            let compatible = matches!((&needle, &value), (Val::Num(_), Val::Num(_)) | (Val::Text(_), Val::Text(_)) | (Val::Bool(_), Val::Bool(_)));
            if !compatible { continue; }
            let order = compare(&value, &needle);
            let equal = if mode == 2 { matches_lookup(&needle, &value) } else { order == Ordering::Equal };
            if equal { candidate = Some((offset, value)); break; }
            if (mode == -1 && order == Ordering::Less) || (mode == 1 && order == Ordering::Greater) {
                if candidate.as_ref().is_none_or(|(_, previous)| if mode == -1 { compare(&value, previous) == Ordering::Greater } else { compare(&value, previous) == Ordering::Less }) { candidate = Some((offset, value)); }
            }
        }
        if let Some((offset, _)) = candidate {
            if let Some(output) = output { return self.cell_value(output.first_sheet, output.rows.0 + if vertical { offset } else { 0 }, output.cols.0 + if vertical { 0 } else { offset }); }
            return Ok(Val::Num(f64::from(offset + 1)));
        }
        if xlookup && arguments.get(3).is_some_and(Option::is_some) { return self.argument(home, arguments, 3); }
        Err(NA)
    }

    pub(super) fn legacy_lookup(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(2..=3).contains(&arguments.len()) { return Err(VALUE); }
        let needle = self.argument(home, arguments, 0)?;
        let needle = if matches!(needle, Val::Empty) { Val::Num(0.0) } else { needle };
        let single_sheet = |expression: &Expr| match self.operand(home, expression)? {
            Operand::Area(area) if area.first_sheet == area.last_sheet => Ok(area),
            Operand::Area(_) => Err(Fail::Unsupported),
            _ => Err(NA),
        };
        let lookup = single_sheet(arguments[1].as_ref().ok_or(VALUE)?)?;
        let rows = lookup.rows.1 - lookup.rows.0 + 1;
        let columns = lookup.cols.1 - lookup.cols.0 + 1;
        let vertical = rows >= columns;
        let result = if let Some(expression) = arguments.get(2).and_then(Option::as_ref) {
            let result = single_sheet(expression)?;
            let result_rows = result.rows.1 - result.rows.0 + 1;
            let result_columns = result.cols.1 - result.cols.0 + 1;
            if rows.min(columns) != 1 || result_rows.min(result_columns) != 1
                || rows.max(columns) != result_rows.max(result_columns)
            {
                return Err(NA);
            }
            result
        } else if vertical {
            Area { cols: (lookup.cols.1, lookup.cols.1), ..lookup }
        } else {
            Area { rows: (lookup.rows.1, lookup.rows.1), ..lookup }
        };
        let offset = self.lookup_position(&lookup, vertical, &needle, 1)?.ok_or(NA)?;
        let result_vertical = result.cols.0 == result.cols.1;
        let row = result.rows.0 + if result_vertical { offset } else { 0 };
        let col = result.cols.0 + if result_vertical { 0 } else { offset };
        self.cell_value(result.first_sheet, row, col)
    }

    fn lookup_position(&self, area: &Area, vertical: bool, needle: &Val, mode: i32) -> Eval<Option<u32>> {
        let offsets = self.lookup_offsets(area, vertical)?;
        let mut candidate = None;
        for offset in offsets {
            let row = area.rows.0 + if vertical { offset } else { 0 };
            let col = area.cols.0 + if vertical { 0 } else { offset };
            let value = match self.cell_value(area.first_sheet, row, col) {
                Ok(value) => value,
                Err(Fail::Excel(_)) => continue,
                Err(error) => return Err(error),
            };
            if mode == 0 {
                if matches_lookup(needle, &value) { candidate = Some(offset); break; }
            } else {
                let compatible = matches!((needle, &value), (Val::Num(_), Val::Num(_)) | (Val::Text(_), Val::Text(_)) | (Val::Bool(_), Val::Bool(_)));
                if !compatible { continue; }
                let order = compare(&value, needle);
                if (mode == 1 && order == Ordering::Greater) || (mode == -1 && order == Ordering::Less) { break; }
                candidate = Some(offset);
            }
        }
        Ok(candidate)
    }

    pub(super) fn exact_lookup(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let match_fn = name == "MATCH";
        if !(if match_fn { 2..=3 } else { 3..=4 }).contains(&arguments.len()) { return Err(VALUE); }
        let needle = self.argument(home, arguments, 0)?;
        let needle = if matches!(needle, Val::Empty) { Val::Num(0.0) } else { needle };
        let expression = arguments.get(1).and_then(Option::as_ref).ok_or(VALUE)?;
        let Operand::Area(area) = self.operand(home, expression)? else { return Err(VALUE) };
        if area.first_sheet != area.last_sheet { return Err(Fail::Unsupported); }
        let vertical = name != "HLOOKUP";
        if match_fn && area.rows.0 != area.rows.1 && area.cols.0 != area.cols.1 { return Err(NA); }
        let vertical = if match_fn { area.cols.0 == area.cols.1 } else { vertical };
        let index = if match_fn { 1 } else {
            let number = self.argument(home, arguments, 2)?.number()?.trunc();
            if number < 1.0 { return Err(VALUE); }
            let extent = if vertical { area.cols.1 - area.cols.0 + 1 } else { area.rows.1 - area.rows.0 + 1 };
            if number > f64::from(extent) { return Err(REF); }
            number as u32
        };
        let mode_index = if match_fn { 2 } else { 3 };
        let mode = if arguments.get(mode_index).is_some_and(Option::is_some) {
            let number = self.argument(home, arguments, mode_index)?.number()?.trunc();
            if match_fn { if number > 0.0 { 1 } else if number < 0.0 { -1 } else { 0 } } else if number == 0.0 { 0 } else { 1 }
        } else { 1 };
        let candidate = self.lookup_position(&area, vertical, &needle, mode)?;
        if let Some(offset) = candidate {
            if match_fn { return Ok(Val::Num(f64::from(offset + 1))); }
            let row = area.rows.0 + if vertical { offset } else { index - 1 };
            let col = area.cols.0 + if vertical { index - 1 } else { offset };
            return self.cell_value(area.first_sheet, row, col);
        }
        Err(NA)
    }
}
