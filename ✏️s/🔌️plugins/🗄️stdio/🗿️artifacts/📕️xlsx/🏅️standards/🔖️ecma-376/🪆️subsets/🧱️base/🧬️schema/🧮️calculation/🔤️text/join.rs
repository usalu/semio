//! 🧵️ Joins worksheet values in positional order and extracts text around delimiters.

use super::{Calc, Eval, Expr, Val, MAX_TEXT, VALUE};
use super::super::{Area, Fail, Operand, NA};

impl<'a> Calc<'a> {
    pub(in super::super) fn join_text(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(3..=254).contains(&arguments.len()) {
            return Err(VALUE);
        }
        let delimiter = self.operand(home, arguments[0].as_ref().ok_or(VALUE)?)?;
        let delimiters = match delimiter {
            Operand::Value(value) => vec![value.text()],
            Operand::Area(area) => self.dense_text_area(area)?.map(|value| value.map(|item| item.text())).collect::<Eval<Vec<_>>>()?,
        };
        let lengths = delimiters.iter().map(|text| text.chars().count()).collect::<Vec<_>>();
        let skip_empty = self.argument(home, arguments, 1)?.boolean()?;
        let harmless_gaps = delimiters.len() == 1 && delimiters[0].is_empty();
        let mut output = String::new();
        let mut length = 0usize;
        let mut written = 0usize;
        let mut append = |value: Val| {
            let item = value.text();
            if skip_empty && item.is_empty() {
                return Ok(());
            }
            if written != 0 {
                let separator = (written - 1) % delimiters.len();
                length += lengths[separator];
                if length > MAX_TEXT {
                    return Err(VALUE);
                }
                output.push_str(&delimiters[separator]);
            }
            length += item.chars().count();
            if length > MAX_TEXT {
                return Err(VALUE);
            }
            self.spend(1 + item.len().div_ceil(32))?;
            output.push_str(&item);
            written += 1;
            Ok(())
        };
        for argument in &arguments[2..] {
            match argument.as_ref().map(|expr| self.operand(home, expr)).transpose()? {
                Some(Operand::Value(value)) => append(value)?,
                Some(Operand::Area(area)) if skip_empty || harmless_gaps => {
                    for value in self.area_values(area) {
                        append(value?)?;
                    }
                }
                Some(Operand::Area(area)) => {
                    for value in self.dense_text_area(area)? {
                        append(value?)?;
                    }
                }
                None => append(Val::Empty)?,
            }
        }
        Ok(Val::Text(output))
    }

    fn dense_text_area(&self, area: Area) -> Eval<impl Iterator<Item = Eval<Val>> + use<'_, 'a>> {
        if area.first_sheet != area.last_sheet {
            return Err(Fail::Unsupported);
        }
        let rows = area.rows.1 - area.rows.0 + 1;
        let cols = area.cols.1 - area.cols.0 + 1;
        let cells = u64::from(rows) * u64::from(cols);
        if cells > 131_072 {
            return Err(Fail::Unsupported);
        }
        self.spend(cells as usize)?;
        Ok((area.rows.0..=area.rows.1).flat_map(move |row| (area.cols.0..=area.cols.1).map(move |col| self.cell_value(area.first_sheet, row, col))))
    }

    pub(in super::super) fn split_text(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(2..=6).contains(&arguments.len()) {
            return Err(VALUE);
        }
        let text = self.argument(home, arguments, 0)?.text();
        let delimiter = self.argument(home, arguments, 1)?.text();
        let optional = |position: usize, default| arguments.get(position).and_then(Option::as_ref).map_or(Ok(default), |expression| self.scalar(home, expression)?.number());
        let instance = optional(2, 1.0)?.trunc();
        let insensitive = flag(optional(3, 0.0)?)?;
        let match_end = flag(optional(4, 0.0)?)?;
        let from_end = instance < 0.0;
        if !instance.is_finite() || instance == 0.0 {
            return Err(VALUE);
        }
        if text.is_empty() {
            return Ok(Val::Text(text));
        }
        let count = instance.abs() as usize;
        if count > text.chars().count() {
            return Err(VALUE);
        }
        self.spend((text.len() + delimiter.len()).div_ceil(32))?;
        let position = if delimiter.is_empty() {
            let edge = if from_end { text.len() } else { 0 };
            Some((edge, edge))
        } else if insensitive {
            folded_match(&text, &delimiter, count, from_end, match_end)
        } else {
            delimiter_match(&text, &delimiter, count, from_end, match_end)
        };
        match position {
            Some((start, _)) if name == "TEXTBEFORE" => Ok(Val::Text(text[..start].to_owned())),
            Some((_, end)) => Ok(Val::Text(text[end..].to_owned())),
            None => arguments.get(5).and_then(Option::as_ref).map_or(Err(NA), |fallback| self.scalar(home, fallback)),
        }
    }
}

fn flag(value: f64) -> Eval<bool> {
    match value {
        0.0 => Ok(false),
        1.0 => Ok(true),
        _ => Err(VALUE),
    }
}

fn delimiter_match(input: &str, needle: &str, count: usize, from_end: bool, match_end: bool) -> Option<(usize, usize)> {
    let edge = if from_end { 0 } else { input.len() };
    if from_end {
        input.rmatch_indices(needle).map(|(start, occurrence)| (start, start + occurrence.len())).chain(match_end.then_some((edge, edge))).nth(count - 1)
    } else {
        input.match_indices(needle).map(|(start, occurrence)| (start, start + occurrence.len())).chain(match_end.then_some((edge, edge))).nth(count - 1)
    }
}

fn folded_match(input: &str, needle: &str, count: usize, from_end: bool, match_end: bool) -> Option<(usize, usize)> {
    let mut folded = String::with_capacity(input.len());
    let mut boundaries = Vec::new();
    for (offset, character) in input.char_indices() {
        boundaries.push((folded.len(), offset));
        folded.extend(character.to_lowercase());
    }
    boundaries.push((folded.len(), input.len()));
    let needle = needle.chars().flat_map(char::to_lowercase).collect::<String>();
    let original = |offset| boundaries.binary_search_by_key(&offset, |(folded, _)| *folded).ok().map(|index| boundaries[index].1);
    let convert = |(offset, matched): (usize, &str)| Some((original(offset)?, original(offset + matched.len())?));
    if from_end {
        folded.rmatch_indices(&needle).filter_map(convert).chain(match_end.then_some((0, 0))).nth(count - 1)
    } else {
        folded.match_indices(&needle).filter_map(convert).chain(match_end.then_some((input.len(), input.len()))).nth(count - 1)
    }
}
