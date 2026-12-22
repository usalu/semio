use super::super::{numeric_scalar_binary, numeric_scalar_unary, numeric_scalar_round, numeric_scalar_function, numeric_scalar_sumsq, numeric_scalar_median, NumericScalar, NumericScalarFailure};

/// 🔢 A bounded literal-only draft result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum XlsxLiteralDraft { Number(f64), ExcelError(&'static str), Unsupported }

/// 📍️ A bounded worksheet coordinate used by draft evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XlsxDraftCoordinate { pub row: u32, pub column: u32 }

/// 🔢 A verified worksheet cell, distinguishing blank from numeric values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum XlsxDraftCell { Blank, Number(f64) }

fn address(text: &str) -> Option<XlsxDraftCoordinate> {
    if !text.is_ascii() || text.len() > 16 { return None; }
    let bytes = text.as_bytes(); let mut at = usize::from(bytes.first() == Some(&b'$'));
    let start = at; let mut col = 0u32;
    while let Some(&byte) = bytes.get(at) {
        if !byte.is_ascii_alphabetic() { break; }
        col = col.checked_mul(26)?.checked_add(u32::from(byte.to_ascii_uppercase() - b'A' + 1))?; at += 1;
    }
    if at == start || col == 0 || col > 16_384 { return None; }
    if bytes.get(at) == Some(&b'$') { at += 1; }
    let row_text = text.get(at..)?;
    if row_text.is_empty() || row_text.len() > 7 || !row_text.bytes().all(|byte| byte.is_ascii_digit()) || row_text.starts_with('0') { return None; }
    let row: u32 = row_text.parse().ok()?;
    (row <= 1_048_576).then_some(XlsxDraftCoordinate { row, column: col - 1 })
}

fn scan_address(input: &str, at: &mut usize) -> Option<XlsxDraftCoordinate> {
    let bytes = input.as_bytes(); let start = *at;
    if bytes.get(*at) == Some(&b'$') { *at += 1; }
    let letters = *at; while bytes.get(*at).is_some_and(u8::is_ascii_alphabetic) { *at += 1; }
    if *at == letters { *at = start; return None; }
    if bytes.get(*at) == Some(&b'$') { *at += 1; }
    let digits = *at; while bytes.get(*at).is_some_and(u8::is_ascii_digit) { *at += 1; }
    if *at == digits { *at = start; return None; }
    address(input.get(start..*at)?)
}

fn bounds(a: XlsxDraftCoordinate, b: XlsxDraftCoordinate) -> Option<(u32, u32, u32, u32)> {
    let (r1, r2) = (a.row.min(b.row), a.row.max(b.row)); let (c1, c2) = (a.column.min(b.column), a.column.max(b.column));
    if (r2-r1+1).checked_mul(c2-c1+1)? > 16 { return None; }
    Some((r1,r2,c1,c2))
}

type ResultValue = Result<f64, XlsxLiteralDraft>;

fn binary(op: char, left: f64, right: f64) -> ResultValue {
    numeric_scalar_binary(op, NumericScalar::Number(left), NumericScalar::Number(right)).map_err(|error| match error {
        NumericScalarFailure::Excel(error) => XlsxLiteralDraft::ExcelError(error),
        _ => XlsxLiteralDraft::Unsupported,
    })
}

struct Parser<'a, F: Fn(XlsxDraftCoordinate) -> Option<XlsxDraftCell>> { input: &'a str, at: usize, depth: u8, references: u8, resolve: &'a F, error: Option<XlsxLiteralDraft> }

impl<F: Fn(XlsxDraftCoordinate) -> Option<XlsxDraftCell>> Parser<'_, F> {
    fn spaces(&mut self) { while self.input.as_bytes().get(self.at).is_some_and(u8::is_ascii_whitespace) { self.at += 1; } }
    fn take(&mut self, byte: u8) -> bool { self.spaces(); if self.input.as_bytes().get(self.at) == Some(&byte) { self.at += 1; true } else { false } }
    fn value(&mut self, result: ResultValue) -> ResultValue {
        match result { Ok(value) => Ok(value), Err(error @ XlsxLiteralDraft::ExcelError(_)) => { self.error.get_or_insert(error); Ok(0.0) }, Err(error) => Err(error) }
    }
    fn expr(&mut self) -> ResultValue {
        if self.depth >= 32 { return Err(XlsxLiteralDraft::Unsupported); }
        self.depth += 1; let result = self.add(); self.depth -= 1; result
    }
    fn add(&mut self) -> ResultValue {
        let mut value = self.product()?;
        loop { let op = if self.take(b'+') { '+' } else if self.take(b'-') { '-' } else { return Ok(value) }; let right = self.product()?; value = self.value(binary(op, value, right))?; }
    }
    fn product(&mut self) -> ResultValue {
        let mut value = self.power()?;
        loop { let op = if self.take(b'*') { '*' } else if self.take(b'/') { '/' } else { return Ok(value) }; let right = self.power()?; value = self.value(binary(op, value, right))?; }
    }
    fn power(&mut self) -> ResultValue {
        let mut value = self.postfix()?;
        while self.take(b'^') { let right = self.postfix()?; value = self.value(binary('^', value, right))?; }
        Ok(value)
    }
    fn postfix(&mut self) -> ResultValue {
        let mut value = self.atom()?;
        while self.take(b'%') { let result = numeric_scalar_unary(true, NumericScalar::Number(value)).map_err(|error| match error { NumericScalarFailure::Excel(error) => XlsxLiteralDraft::ExcelError(error), _ => XlsxLiteralDraft::Unsupported }); value = self.value(result)?; }
        Ok(value)
    }
    fn atom(&mut self) -> ResultValue {
        if self.take(b'+') { return self.atom_depth(false); }
        if self.take(b'-') { return self.atom_depth(true); }
        if self.take(b'(') { let value = self.expr()?; if !self.take(b')') { return Err(XlsxLiteralDraft::Unsupported); } return Ok(value); }
        self.spaces(); let start = self.at;
        if self.input.as_bytes().get(self.at) == Some(&b'$') { self.at += 1; }
        let letters = self.at;
        while self.input.as_bytes().get(self.at).is_some_and(u8::is_ascii_alphabetic) { self.at += 1; }
        if self.at > letters {
            let letter_end = self.at;
            let mut identifier_end = self.at;
            while self.input.as_bytes().get(identifier_end).is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'.') { identifier_end += 1; }
            let named_function = start == letters && self.input[identifier_end..].trim_start().starts_with('(');
            if named_function { self.at = identifier_end; }
            else if self.input.as_bytes().get(self.at) == Some(&b'$') { self.at += 1; }
            let digits = self.at;
            if !named_function { while self.input.as_bytes().get(self.at).is_some_and(u8::is_ascii_digit) { self.at += 1; } }
            if self.at > digits && !named_function {
                self.references = self.references.checked_add(1).ok_or(XlsxLiteralDraft::Unsupported)?;
                if self.references > 16 { return Err(XlsxLiteralDraft::Unsupported); }
                return match (self.resolve)(address(&self.input[start..self.at]).ok_or(XlsxLiteralDraft::Unsupported)?) { Some(XlsxDraftCell::Number(value)) => Ok(value), Some(XlsxDraftCell::Blank) => Ok(0.0), None => Err(XlsxLiteralDraft::Unsupported) };
            }
            if !named_function && (start != letters || self.at != letter_end) { return Err(XlsxLiteralDraft::Unsupported); }
            let name = &self.input[start..self.at];
            let scalar = ["SQRT", "POWER", "MOD", "QUOTIENT", "SIGN", "INT", "TRUNC", "PI", "EXP", "LN", "LOG10", "LOG", "SIN", "COS", "TAN", "ACOS", "ASIN", "ATAN", "ACOSH", "ASINH", "ATANH", "COSH", "SINH", "TANH", "DEGREES", "RADIANS", "ATAN2", "SEC", "CSC", "COT", "SECH", "CSCH", "COTH", "CEILING.MATH", "FLOOR.MATH", "CEILING.PRECISE", "FLOOR.PRECISE", "ISO.CEILING", "ERF", "ERF.PRECISE", "ERFC", "ERFC.PRECISE", "PHI", "GAUSS"].into_iter().find(|item| name.eq_ignore_ascii_case(item));
            if scalar.is_none() && !["SUM", "SUMSQ", "AVERAGE", "AVERAGEA", "MEDIAN", "MIN", "MAX", "PRODUCT", "COUNT", "ABS", "ROUND", "ROUNDUP", "ROUNDDOWN"].iter().any(|item| name.eq_ignore_ascii_case(item)) || !self.take(b'(') { return Err(XlsxLiteralDraft::Unsupported); }
            let mut aggregate = 0.0; let mut second = 0.0; let mut third = 0.0; let mut count = 0u32; let mut arguments = 0u32; let mut median = [0.0; 16];
            let rounding = name.eq_ignore_ascii_case("ROUND") || name.eq_ignore_ascii_case("ROUNDUP") || name.eq_ignore_ascii_case("ROUNDDOWN");
            let range_function = scalar.is_none() && !rounding && !name.eq_ignore_ascii_case("ABS");
            if !self.take(b')') { loop {
                arguments += 1;
                self.spaces(); let checkpoint = self.at;
                let mut reference_end = self.at;
                let first = if range_function { scan_address(self.input, &mut reference_end) } else { None };
                let mut last = first;
                if first.is_some() {
                    while self.input.as_bytes().get(reference_end).is_some_and(u8::is_ascii_whitespace) { reference_end += 1; }
                    if self.input.as_bytes().get(reference_end) == Some(&b':') {
                        reference_end += 1; while self.input.as_bytes().get(reference_end).is_some_and(u8::is_ascii_whitespace) { reference_end += 1; }
                        last = Some(scan_address(self.input, &mut reference_end).ok_or(XlsxLiteralDraft::Unsupported)?);
                    }
                    while self.input.as_bytes().get(reference_end).is_some_and(u8::is_ascii_whitespace) { reference_end += 1; }
                }
                if let (Some(first), Some(last)) = (first, last) {
                    if matches!(self.input.as_bytes().get(reference_end), Some(b',' | b')')) {
                        let (r1,r2,c1,c2) = bounds(first, last).ok_or(XlsxLiteralDraft::Unsupported)?;
                        self.at = reference_end;
                        for row in r1..=r2 { for column in c1..=c2 {
                            self.references = self.references.checked_add(1).ok_or(XlsxLiteralDraft::Unsupported)?;
                            if self.references > 16 { return Err(XlsxLiteralDraft::Unsupported); }
                            match (self.resolve)(XlsxDraftCoordinate { row, column }) {
                                Some(XlsxDraftCell::Number(item)) => { aggregate = self.aggregate(name, aggregate, count, item, &mut median)?; count += 1; }
                                Some(XlsxDraftCell::Blank) => (), None => return Err(XlsxLiteralDraft::Unsupported),
                            }
                        } }
                    } else { self.at = checkpoint; let item = self.expr()?; aggregate = self.aggregate(name, aggregate, count, item, &mut median)?; count += 1; }
                } else {
                    self.at = checkpoint; let previous_error = self.error; let item = self.expr()?;
                    if scalar.is_some_and(|name| matches!(name, "CEILING.MATH" | "FLOOR.MATH")) && count == 2 && aggregate >= 0.0 { self.error = previous_error; }
                    if rounding || scalar.is_some() { if count == 0 { aggregate = item; } else if count == 1 { second = item; } else { third = item; } }
                    else { aggregate = self.aggregate(name, aggregate, count, item, &mut median)?; }
                    count += 1;
                }
                if self.take(b')') { break; } if !self.take(b',') { return Err(XlsxLiteralDraft::Unsupported); }
            } }
            return if let Some(name) = scalar {
                let multiple = matches!(name, "CEILING.MATH" | "FLOOR.MATH" | "CEILING.PRECISE" | "FLOOR.PRECISE" | "ISO.CEILING");
                let valid = match name { "PI" => count == 0, "POWER" | "MOD" | "QUOTIENT" | "ATAN2" => count == 2, "TRUNC" | "LOG" | "ERF" | "CEILING.PRECISE" | "FLOOR.PRECISE" | "ISO.CEILING" => (1..=2).contains(&count), "CEILING.MATH" | "FLOOR.MATH" => (1..=3).contains(&count), _ => count == 1 };
                if !valid { self.error = Some(XlsxLiteralDraft::ExcelError("#VALUE!")); return Ok(0.0); }
                let args = [aggregate, if multiple && count == 1 { 1.0 } else { second }, third];
                let result = numeric_scalar_function(name, &args[..if multiple { 3 } else { count as usize }]).map_err(|error| match error { NumericScalarFailure::Excel(error) => XlsxLiteralDraft::ExcelError(error), _ => XlsxLiteralDraft::Unsupported });
                self.value(result)
            } else if rounding {
                if count != 2 { return Err(XlsxLiteralDraft::Unsupported); }
                let mode = if name.eq_ignore_ascii_case("ROUND") { "ROUND" } else if name.eq_ignore_ascii_case("ROUNDUP") { "ROUNDUP" } else { "ROUNDDOWN" };
                let result = numeric_scalar_round(mode, aggregate, second).map_err(|error| match error { NumericScalarFailure::Excel(error) => XlsxLiteralDraft::ExcelError(error), _ => XlsxLiteralDraft::Unsupported });
                self.value(result)
            } else if name.eq_ignore_ascii_case("MEDIAN") {
                let result = numeric_scalar_median(&mut median[..count as usize]).map_err(|error| match error { NumericScalarFailure::Excel(error) => XlsxLiteralDraft::ExcelError(error), _ => XlsxLiteralDraft::Unsupported });
                self.value(result)
            } else if (name.eq_ignore_ascii_case("SUMSQ") || name.eq_ignore_ascii_case("AVERAGEA")) && arguments == 0 {
                self.value(Err(XlsxLiteralDraft::ExcelError("#VALUE!")))
            } else if name.eq_ignore_ascii_case("ABS") { if count == 1 { Ok(aggregate.abs()) } else { Err(XlsxLiteralDraft::Unsupported) } }
                else if name.eq_ignore_ascii_case("COUNT") { Ok(f64::from(count)) }
                else if name.eq_ignore_ascii_case("AVERAGE") || name.eq_ignore_ascii_case("AVERAGEA") { if count == 0 { self.value(Err(XlsxLiteralDraft::ExcelError("#DIV/0!"))) } else { self.value(binary('/', aggregate, f64::from(count))) } }
                else { Ok(aggregate) };
        }
        while self.input.as_bytes().get(self.at).is_some_and(|byte| byte.is_ascii_digit() || *byte == b'.') { self.at += 1; }
        if self.at == start { return Err(XlsxLiteralDraft::Unsupported); }
        if self.input.as_bytes().get(self.at).is_some_and(|byte| *byte == b'e' || *byte == b'E') {
            self.at += 1; if self.input.as_bytes().get(self.at).is_some_and(|byte| *byte == b'+' || *byte == b'-') { self.at += 1; }
            let digits = self.at; while self.input.as_bytes().get(self.at).is_some_and(u8::is_ascii_digit) { self.at += 1; }
            if self.at == digits { return Err(XlsxLiteralDraft::Unsupported); }
        }
        let value: f64 = self.input[start..self.at].parse().map_err(|_| XlsxLiteralDraft::Unsupported)?;
        if value.is_finite() { Ok(value) } else { self.value(Err(XlsxLiteralDraft::ExcelError("#NUM!"))) }
    }
    fn aggregate(&mut self, name: &str, aggregate: f64, count: u32, item: f64, median: &mut [f64; 16]) -> ResultValue {
        if name.eq_ignore_ascii_case("MEDIAN") { let slot = median.get_mut(count as usize).ok_or(XlsxLiteralDraft::Unsupported)?; *slot = item; Ok(aggregate) }
        else if name.eq_ignore_ascii_case("SUMSQ") { let result = numeric_scalar_sumsq(aggregate, item).map_err(|error| match error { NumericScalarFailure::Excel(error) => XlsxLiteralDraft::ExcelError(error), _ => XlsxLiteralDraft::Unsupported }); self.value(result) }
        else if name.eq_ignore_ascii_case("PRODUCT") { if count == 0 { Ok(item) } else { self.value(binary('*', aggregate, item)) } }
        else if name.eq_ignore_ascii_case("MIN") { Ok(if count == 0 { item } else { f64::min(aggregate, item) }) }
        else if name.eq_ignore_ascii_case("MAX") { Ok(if count == 0 { item } else { f64::max(aggregate, item) }) }
        else if name.eq_ignore_ascii_case("COUNT") { Ok(aggregate) }
        else if name.eq_ignore_ascii_case("ABS") { Ok(item) }
        else { self.value(binary('+', aggregate, item)) }
    }
    fn atom_depth(&mut self, negative: bool) -> ResultValue {
        if self.depth >= 32 { return Err(XlsxLiteralDraft::Unsupported); }
        self.depth += 1; let value = self.atom(); self.depth -= 1;
        value.map(|value| if negative { -value } else { value })
    }
}

/// 🧮️ Evaluates bounded literal arithmetic through the workbook's scalar arithmetic primitives.
pub fn evaluate_literal_draft(formula: &str) -> XlsxLiteralDraft {
    if formula.len() > 512 || !formula.starts_with('=') || !formula.is_ascii() { return XlsxLiteralDraft::Unsupported; }
    evaluate_draft_with_resolver(formula, &|_| None)
}

/// 🔎️ Evaluates bounded arithmetic using an allocation-free borrowed cell resolver.
pub fn evaluate_draft_with_resolver<F: Fn(&str) -> Option<f64>>(formula: &str, resolve: &F) -> XlsxLiteralDraft {
    evaluate_coordinates(formula, &|coordinate| resolve_address(coordinate, resolve).map(XlsxDraftCell::Number))
}

fn evaluate_coordinates<F: Fn(XlsxDraftCoordinate) -> Option<XlsxDraftCell>>(formula: &str, resolve: &F) -> XlsxLiteralDraft {
    if formula.len() > 512 || !formula.starts_with('=') || !formula.is_ascii() { return XlsxLiteralDraft::Unsupported; }
    let mut parser = Parser { input: &formula[1..], at: 0, depth: 0, references: 0, resolve, error: None };
    let value = parser.expr(); parser.spaces();
    if parser.at != parser.input.len() { return XlsxLiteralDraft::Unsupported; }
    match value { Ok(value) => parser.error.unwrap_or(XlsxLiteralDraft::Number(value)), Err(error) => error }
}


struct Wire<'a> { input: &'a str, at: usize }
impl<'a> Wire<'a> {
    fn spaces(&mut self) { while self.input.as_bytes().get(self.at).is_some_and(u8::is_ascii_whitespace) { self.at += 1; } }
    fn take(&mut self, byte: u8) -> bool { self.spaces(); if self.input.as_bytes().get(self.at) == Some(&byte) { self.at += 1; true } else { false } }
    fn text(&mut self) -> Option<&'a str> {
        if !self.take(b'"') { return None; }
        let start = self.at;
        while let Some(&byte) = self.input.as_bytes().get(self.at) {
            if byte == b'"' { let end = self.at; self.at += 1; return self.input.get(start..end); }
            if byte == b'\\' || byte < 32 { return None; }
            self.at += 1;
        }
        None
    }
    fn number(&mut self) -> Option<u64> {
        self.spaces(); let start = self.at;
        while self.input.as_bytes().get(self.at).is_some_and(u8::is_ascii_digit) { self.at += 1; }
        let text = self.input.get(start..self.at)?;
        if text.is_empty() || text.len() > 1 && text.starts_with('0') { return None; }
        text.parse().ok()
    }
}

struct StackWriter<'a> { output: &'a mut [u8], used: usize }
impl std::fmt::Write for StackWriter<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.used.checked_add(text.len()).ok_or(std::fmt::Error)?;
        let target = self.output.get_mut(self.used..end).ok_or(std::fmt::Error)?;
        target.copy_from_slice(text.as_bytes()); self.used = end; Ok(())
    }
}

fn resolve_address<F: Fn(&str) -> Option<f64>>(coordinate: XlsxDraftCoordinate, resolve: &F) -> Option<f64> {
    use std::fmt::Write;
    let mut bytes = [0u8; 16]; let mut writer = StackWriter { output: &mut bytes, used: 0 };
    let mut column = coordinate.column + 1; let mut letters = [0u8; 3]; let mut at = letters.len();
    while column != 0 { column -= 1; at -= 1; letters[at] = b'A' + (column % 26) as u8; column /= 26; }
    writer.write_str(std::str::from_utf8(&letters[at..]).ok()?).ok()?; write!(writer, "{}", coordinate.row).ok()?;
    let used = writer.used; resolve(std::str::from_utf8(&bytes[..used]).ok()?)
}

/// 📬️ Writes an allocation-free, revision-checked literal preview into caller-owned storage.
pub fn write_literal_draft_answer(payload: &[u8], revision: u64, output: &mut [u8]) -> Option<usize> {
    write_draft_answer_with_resolver(payload, revision, output, &|_, _, _, _| None)
}

/// 📬️ Writes a bounded draft answer using an allocation-free borrowed cell resolver.
pub fn write_draft_answer_with_resolver<F: Fn(&str, &str, u32, u32) -> Option<f64>>(payload: &[u8], revision: u64, output: &mut [u8], resolve: &F) -> Option<usize> {
    write_draft_answer_with_batch(payload, revision, output, &|sheet, refs, row, col, values| {
        for (index, reference) in refs.iter().enumerate() {
            if let Some(reference) = reference { values[index] = resolve_address(*reference, &|text| resolve(sheet, text, row, col)).map(XlsxDraftCell::Number); }
        }
        true
    })
}

/// 📬️ Writes a preview after resolving all borrowed references in one bounded batch.
pub fn write_draft_answer_with_batch<F: Fn(&str, &[Option<XlsxDraftCoordinate>; 16], u32, u32, &mut [Option<XlsxDraftCell>; 16]) -> bool>(payload: &[u8], revision: u64, output: &mut [u8], resolve: &F) -> Option<usize> {
    use std::fmt::Write;
    if payload.len() > 4096 { return None; }
    let input = std::str::from_utf8(payload).ok()?;
    let mut wire = Wire { input, at: 0 };
    if !wire.take(b'{') { return None; }
    let (mut owner, mut window, mut rev, mut sheet, mut formula) = (None, None, None, None, None);
    let (mut sequence, mut row, mut column) = (None, None, None);
    loop {
        let key = wire.text()?;
        if !wire.take(b':') { return None; }
        match key {
            "owner" if owner.is_none() => owner = Some(wire.text()?),
            "window" if window.is_none() => window = Some(wire.text()?),
            "revision" if rev.is_none() => rev = Some(wire.text()?),
            "sheet" if sheet.is_none() => sheet = Some(wire.text()?),
            "formula" if formula.is_none() => formula = Some(wire.text()?),
            "sequence" if sequence.is_none() => sequence = Some(wire.number()?),
            "row" if row.is_none() => row = Some(wire.number()?),
            "column" if column.is_none() => column = Some(wire.number()?),
            _ => return None,
        }
        if wire.take(b'}') { break; }
        if !wire.take(b',') { return None; }
    }
    wire.spaces(); if wire.at != input.len() { return None; }
    let (owner, window, rev, sheet, formula) = (owner?, window?, rev?, sheet?, formula?);
    let (sequence, row, column) = (sequence?, row?, column?);
    if [owner, window, rev, sheet].iter().any(|text| text.is_empty() || text.len() > 512) || sequence == 0 || row == 0 || row > 1_048_576 || column > 16_383 { return None; }
    let valid_revision = rev.parse::<u64>().ok().is_some_and(|value| value == revision) && (rev == "0" || !rev.starts_with('0'));
    let mut references = [None; 16];
    let mut values = [None; 16];
    let collected = collect_references(formula, &mut references);
    let resolved = valid_revision && collected && resolve(sheet, &references, row as u32, column as u32, &mut values);
    let result = if resolved { evaluate_coordinates(formula, &|cell| references.iter().position(|reference| *reference == Some(cell)).and_then(|index| values[index])) } else { XlsxLiteralDraft::Unsupported };
    let mut writer = StackWriter { output, used: 0 };
    write!(writer, "{{\"owner\":\"{}\",\"window\":\"{}\",\"revision\":\"{}\",\"sequence\":{},", owner, window, rev, sequence).ok()?;
    match result {
        XlsxLiteralDraft::Number(value) => write!(writer, "\"status\":\"value\",\"value\":\"{}\"}}", if value == 0.0 { 0.0 } else { value }).ok()?,
        XlsxLiteralDraft::ExcelError(error) => write!(writer, "\"status\":\"value\",\"value\":\"{}\"}}", error).ok()?,
        XlsxLiteralDraft::Unsupported => writer.write_str("\"status\":\"unsupported\"}").ok()?,
    }
    Some(writer.used)
}

fn collect_references(formula: &str, out: &mut [Option<XlsxDraftCoordinate>; 16]) -> bool {
    if formula.len() > 512 || !formula.is_ascii() { return false; }
    let bytes = formula.as_bytes(); let mut at = 0usize; let mut count = 0usize;
    while at < bytes.len() {
        if bytes[at].is_ascii_digit() || bytes[at] == b'.' {
            while at < bytes.len() && (bytes[at].is_ascii_digit() || bytes[at] == b'.') { at += 1; }
            if at < bytes.len() && (bytes[at] == b'e' || bytes[at] == b'E') {
                at += 1; if at < bytes.len() && (bytes[at] == b'+' || bytes[at] == b'-') { at += 1; }
                while at < bytes.len() && bytes[at].is_ascii_digit() { at += 1; }
            }
        } else if bytes[at].is_ascii_alphabetic() || bytes[at] == b'$' {
            let start = at;
            if let Some(first) = scan_address(formula, &mut at) {
                let mut end = at; while bytes.get(end).is_some_and(u8::is_ascii_whitespace) { end += 1; }
                if bytes.get(end) == Some(&b'(') { continue; }
                let last = if bytes.get(end) == Some(&b':') {
                    end += 1; while bytes.get(end).is_some_and(u8::is_ascii_whitespace) { end += 1; }
                    let Some(last) = scan_address(formula, &mut end) else { return false }; at = end; last
                } else { first };
                let Some((r1,r2,c1,c2)) = bounds(first, last) else { return false };
                for row in r1..=r2 { for column in c1..=c2 {
                    if count == out.len() { return false; }
                    out[count] = Some(XlsxDraftCoordinate { row, column }); count += 1;
                } }
            } else { at = start + 1; while bytes.get(at).is_some_and(u8::is_ascii_alphabetic) { at += 1; } }
        } else { at += 1; }
    }
    true
}
