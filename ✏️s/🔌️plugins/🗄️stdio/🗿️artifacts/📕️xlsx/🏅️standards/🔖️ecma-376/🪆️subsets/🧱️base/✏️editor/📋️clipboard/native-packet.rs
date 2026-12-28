//! 📦️ The native clipboard range grammar and its bounds, using the owned JSON lexer.

use super::{ArrayPacket, CLIPBOARD_TEXT_MAX_BYTES, ClipboardError, MAX_CELLS, XLSX_MAX_COLUMN, XLSX_MAX_ROW, XlsxCellValue, invalid};
use semio_framework_pack_json::{Lexer, Token};

pub(super) struct NativeRange {
    pub(super) rows: Vec<Vec<XlsxCellValue>>,
    pub(super) origin: (u32, u32),
    pub(super) arrays: Vec<ArrayPacket>,
}

fn malformed() -> ClipboardError {
    invalid("malformed worksheet clipboard packet")
}

fn take(input: &mut Lexer<'_>) -> Result<Token, ClipboardError> {
    input.next_token().map_err(invalid)?.ok_or_else(malformed)
}

fn expect(input: &mut Lexer<'_>, token: Token) -> Result<(), ClipboardError> {
    if take(input)? == token { Ok(()) } else { Err(malformed()) }
}

fn string(token: Token) -> Result<String, ClipboardError> {
    match token {
        Token::String(value) => Ok(value),
        _ => Err(malformed()),
    }
}

fn member(input: &mut Lexer<'_>, key: Token) -> Result<String, ClipboardError> {
    let name = string(key)?;
    expect(input, Token::Colon)?;
    Ok(name)
}

fn coordinate(input: &mut Lexer<'_>, bounds: std::ops::RangeInclusive<u32>, message: &'static str) -> Result<u32, ClipboardError> {
    let Token::Number(value) = take(input)? else {
        return Err(invalid(message));
    };
    value.as_u64().and_then(|value| u32::try_from(value).ok()).filter(|value| bounds.contains(value)).ok_or_else(|| invalid(message))
}

fn entries(input: &mut Lexer<'_>, end: Token, mut entry: impl FnMut(&mut Lexer<'_>, Token) -> Result<(), ClipboardError>) -> Result<(), ClipboardError> {
    let mut first = take(input)?;
    if first == end {
        return Ok(());
    }
    loop {
        entry(input, first)?;
        let separator = take(input)?;
        if separator == end {
            return Ok(());
        }
        if separator != Token::Comma {
            return Err(malformed());
        }
        first = take(input)?;
    }
}

fn cell(input: &mut Lexer<'_>, token: Token) -> Result<XlsxCellValue, ClipboardError> {
    Ok(match token {
        Token::Null => XlsxCellValue::Empty,
        Token::True => XlsxCellValue::Boolean(true),
        Token::False => XlsxCellValue::Boolean(false),
        Token::Number(value) if value.as_f64().is_finite() => XlsxCellValue::Number(value.as_f64()),
        Token::String(value) => XlsxCellValue::InlineString(value),
        Token::ObjectStart => {
            let first = take(input)?;
            let key = member(input, first)?;
            let value = string(take(input)?)?;
            expect(input, Token::ObjectEnd)?;
            match key.as_str() {
                "formula" => XlsxCellValue::Formula { expr: value, cached: None },
                "error" => XlsxCellValue::Error(value),
                "isoDate" => XlsxCellValue::IsoDate(value),
                _ => return Err(invalid("malformed worksheet clipboard cell")),
            }
        }
        _ => return Err(invalid("malformed worksheet clipboard cell")),
    })
}

fn rows(input: &mut Lexer<'_>) -> Result<Vec<Vec<XlsxCellValue>>, ClipboardError> {
    expect(input, Token::ArrayStart)?;
    let mut rows = Vec::<Vec<XlsxCellValue>>::new();
    let mut cells = 0;
    entries(input, Token::ArrayEnd, |input, first| {
        if first != Token::ArrayStart {
            return Err(malformed());
        }
        let width = rows.first().map(Vec::len);
        let mut row = Vec::new();
        entries(input, Token::ArrayEnd, |input, first| {
            if cells == MAX_CELLS {
                return Err(invalid("the clipboard holds more than the paste capacity"));
            }
            if width == Some(row.len()) {
                return Err(invalid("worksheet clipboard rows must form a rectangle"));
            }
            row.push(cell(input, first)?);
            cells += 1;
            Ok(())
        })?;
        if row.is_empty() || width.is_some_and(|width| width != row.len()) {
            return Err(invalid("worksheet clipboard rows must form a nonempty rectangle"));
        }
        rows.push(row);
        Ok(())
    })?;
    if rows.is_empty() {
        return Err(invalid("the clipboard holds no cells"));
    }
    Ok(rows)
}

fn arrays(input: &mut Lexer<'_>) -> Result<Vec<ArrayPacket>, ClipboardError> {
    expect(input, Token::ArrayStart)?;
    let mut arrays = Vec::new();
    entries(input, Token::ArrayEnd, |input, first| {
        if first != Token::ObjectStart {
            return Err(invalid("malformed worksheet clipboard array"));
        }
        if arrays.len() == MAX_CELLS {
            return Err(invalid("the clipboard holds more than the paste capacity"));
        }
        let (mut top, mut left, mut bottom, mut right, mut formula) = (None, None, None, None, None);
        entries(input, Token::ObjectEnd, |input, first| {
            let key = member(input, first)?;
            const ERROR: &str = "malformed worksheet clipboard array";
            let (field, maximum) = match key.as_str() {
                "top" => (&mut top, XLSX_MAX_ROW - 1),
                "left" => (&mut left, XLSX_MAX_COLUMN),
                "bottom" => (&mut bottom, XLSX_MAX_ROW - 1),
                "right" => (&mut right, XLSX_MAX_COLUMN),
                "formula" if formula.is_none() => {
                    let expression = string(take(input)?)?;
                    if expression.trim().is_empty() {
                        return Err(invalid("malformed worksheet clipboard array formula"));
                    }
                    formula = Some(expression);
                    return Ok(());
                }
                _ => return Err(invalid(ERROR)),
            };
            if field.is_some() {
                return Err(invalid(ERROR));
            }
            *field = Some(coordinate(input, 0..=maximum, ERROR)?);
            Ok(())
        })?;
        let (Some(top), Some(left), Some(bottom), Some(right), Some(formula)) = (top, left, bottom, right, formula) else {
            return Err(invalid("malformed worksheet clipboard array"));
        };
        if top > bottom || left > right {
            return Err(invalid("invalid worksheet clipboard array bounds"));
        }
        arrays.push(ArrayPacket { top, left, bottom, right, formula });
        Ok(())
    })?;
    Ok(arrays)
}

fn validate_arrays(rows: &[Vec<XlsxCellValue>], width: usize, arrays: &[ArrayPacket]) -> Result<(), ClipboardError> {
    if arrays.is_empty() {
        return Ok(());
    }
    let mut claimed = vec![false; rows.len() * width];
    for array in arrays {
        let (top, left, bottom, right) = (array.top as usize, array.left as usize, array.bottom as usize, array.right as usize);
        if bottom >= rows.len() || right >= width {
            return Err(invalid("worksheet clipboard array leaves the copied rectangle"));
        }
        if !matches!(&rows[top][left], XlsxCellValue::Formula { expr, .. } if expr == &array.formula) {
            return Err(invalid("worksheet clipboard array formula differs from its anchor cell"));
        }
        for row in top..=bottom {
            for covered in &mut claimed[row * width + left..=row * width + right] {
                if std::mem::replace(covered, true) {
                    return Err(invalid("overlapping worksheet clipboard arrays"));
                }
            }
        }
    }
    Ok(())
}

/// 🛬️ Decodes a closed native clipboard rectangle with bounded row, cell and array storage.
pub(super) fn decode(bytes: &[u8]) -> Result<NativeRange, ClipboardError> {
    if bytes.len() > CLIPBOARD_TEXT_MAX_BYTES {
        return Err(invalid("the clipboard packet exceeds the clipboard capacity"));
    }
    let mut input = Lexer::new(std::str::from_utf8(bytes).map_err(invalid)?);
    let (mut has_sheet, mut row, mut column, mut parsed_rows, mut parsed_arrays) = (false, None, None, None, None);
    expect(&mut input, Token::ObjectStart)?;
    entries(&mut input, Token::ObjectEnd, |input, first| {
        let key = member(input, first)?;
        match key.as_str() {
            "sheet" if !has_sheet => {
                string(take(input)?)?;
                has_sheet = true;
            }
            "row" if row.is_none() => row = Some(coordinate(input, 1..=XLSX_MAX_ROW, "malformed worksheet clipboard origin")?),
            "column" if column.is_none() => column = Some(coordinate(input, 0..=XLSX_MAX_COLUMN, "malformed worksheet clipboard origin")?),
            "cells" if parsed_rows.is_none() => parsed_rows = Some(rows(input)?),
            "arrays" if parsed_arrays.is_none() => parsed_arrays = Some(arrays(input)?),
            _ => return Err(malformed()),
        }
        Ok(())
    })?;
    let (true, Some(row), Some(column), Some(rows), Some(arrays)) = (has_sheet, row, column, parsed_rows, parsed_arrays) else {
        return Err(malformed());
    };
    if input.next_token().map_err(invalid)?.is_some() {
        return Err(malformed());
    }
    let width = rows[0].len();
    if row as usize + rows.len() - 1 > XLSX_MAX_ROW as usize || column as usize + width - 1 > XLSX_MAX_COLUMN as usize {
        return Err(invalid("the source clipboard rectangle leaves the worksheet grid"));
    }
    validate_arrays(&rows, width, &arrays)?;
    Ok(NativeRange { rows, origin: (row, column), arrays })
}
