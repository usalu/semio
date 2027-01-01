//! 🔤️ EnergyPlus IDF lexical records, independent of physical-model semantics.

/// 🧾️ One IDF object with positional fields, including explicit empty fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdfRecord {
    pub kind: String,
    pub fields: Vec<String>,
}

/// 📜️ Retains positional IDF records and an incomplete field between UTF-8 input slices.
#[derive(Default)]
pub struct IdfRecordLexer {
    records: Vec<IdfRecord>,
    kind: Option<String>,
    fields: Vec<String>,
    field: String,
    field_end: usize,
    offset: usize,
    started: bool,
    comment: bool,
}

impl IdfRecordLexer {
    /// 📥️ Reads another slice of valid UTF-8 and preserves the absolute byte offset after the leading BOMs.
    pub fn push(&mut self, text: &str) -> Result<(), String> {
        let text = if self.started { text } else { text.trim_start_matches('\u{feff}') };
        self.started |= !text.is_empty();
        for ch in text.chars() {
            let offset = self.offset;
            self.offset += ch.len_utf8();
            if self.comment {
                if ch == '\n' || ch == '\r' { self.comment = false; }
                continue;
            }
            match ch {
                '!' => self.comment = true,
                ',' | ';' => self.delimiter(ch, offset)?,
                '\0' => return Err(format!("IDF: NUL at byte {offset}")),
                _ if !ch.is_whitespace() => {
                    self.field.push(ch);
                    self.field_end = self.field.len();
                }
                _ if self.field_end != 0 => self.field.push(ch),
                _ => {}
            }
        }
        Ok(())
    }

    fn delimiter(&mut self, delimiter: char, offset: usize) -> Result<(), String> {
        self.field.truncate(std::mem::take(&mut self.field_end));
        let field = std::mem::take(&mut self.field);
        if delimiter == ';' {
            let kind = if let Some(kind) = self.kind.take() {
                self.fields.push(field);
                kind
            } else {
                field
            };
            if kind.is_empty() { return Err(format!("IDF: empty object type at byte {offset}")); }
            self.records.push(IdfRecord { kind, fields: std::mem::take(&mut self.fields) });
        } else if self.kind.is_some() {
            self.fields.push(field);
        } else {
            self.kind = Some(field);
        }
        Ok(())
    }

    /// ✅️ Returns complete records or reports an unterminated object at end of input.
    pub fn finish(self) -> Result<Vec<IdfRecord>, String> {
        if self.field_end != 0 || self.kind.is_some() {
            return Err("IDF: object is missing its terminating semicolon".into());
        }
        Ok(self.records)
    }
}

/// 🔤️ Reads EnergyPlus delimiters and line comments without discarding empty positions.
pub fn parse_records(text: &str) -> Result<Vec<IdfRecord>, String> {
    let mut lexer = IdfRecordLexer::default();
    lexer.push(text)?;
    lexer.finish()
}

/// 🖨️ Writes canonical records and refuses values which IDF cannot represent losslessly.
pub fn write_records(records: &[IdfRecord]) -> Result<String, String> {
    let mut output = String::new();
    for record in records {
        for field in std::iter::once(&record.kind).chain(record.fields.iter()) {
            if field.chars().any(|ch| matches!(ch, ',' | ';' | '!' | '\n' | '\r' | '\0')) || field.trim() != field {
                return Err(format!("IDF: unrepresentable field {field:?} in {}", record.kind));
            }
        }
        if record.kind.is_empty() { return Err("IDF: empty object type".into()); }
        output.push_str(&record.kind);
        for field in &record.fields {
            output.push_str(",\n  ");
            output.push_str(field);
        }
        output.push_str(";\n\n");
    }
    Ok(output)
}

