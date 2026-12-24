//! 📝️ The IDF text syntax: `Class, field, …;` objects with `!` line comments and no quoting.
//!
//! <https://bigladdersoftware.com/epx/docs/25-2/input-output-reference/input-for-output.html>
use crate::schema::snapshot::{IdfField, IdfObject, IdfSnapshot, DOCUMENT_SCHEMA};

/// 📏️ The largest accepted file.
pub const MAX_BYTES: usize = 32 << 20;
/// 📏️ The largest accepted object count.
pub const MAX_OBJECTS: usize = 1 << 20;
/// 📏️ The largest accepted field count of one object.
pub const MAX_FIELDS: usize = 1 << 16;
/// 📏️ The largest accepted field in bytes.
pub const MAX_FIELD_BYTES: usize = 8 << 10;
const CHECKPOINT_STRIDE: usize = 1024;

/// ⚠️ A refusal with its stable code and the one-based line it was found on (zero for a whole-document refusal).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdfError {
    pub code: &'static str,
    pub line: usize,
}

impl std::fmt::Display for IdfError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} at line {}", self.code, self.line)
    }
}

fn refuse<T>(code: &'static str, line: usize) -> Result<T, IdfError> {
    Err(IdfError { code, line })
}

/// 📥️ Parses a whole IDF text, calling `checkpoint` regularly so the caller can cancel.
pub fn parse(text: &str, checkpoint: &mut dyn FnMut() -> bool) -> Result<IdfSnapshot, IdfError> {
    if text.len() > MAX_BYTES {
        return refuse("stdio.idf.byte-limit", 0);
    }
    if text.contains('\0') {
        return refuse("stdio.idf.nul", 0);
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut snapshot = IdfSnapshot::default();
    let mut tokens: Vec<IdfField> = Vec::new();
    let mut value = String::new();
    let mut pending: Vec<String> = Vec::new();
    let lines = text.split('\n').flat_map(|line| line.strip_suffix('\r').unwrap_or(line).split('\r'));
    for (index, line) in lines.enumerate() {
        let number = index + 1;
        if index % CHECKPOINT_STRIDE == 0 && !checkpoint() {
            return refuse("stdio.idf.cancelled", number);
        }
        let (code, comment) = match line.split_once('!') {
            Some((code, comment)) => (code, Some(comment.trim_end().to_string())),
            None => (line, None),
        };
        let mut rest = code;
        let mut inline: Option<(usize, usize)> = None;
        while let Some(at) = rest.find([',', ';']) {
            append(&mut value, &rest[..at], number)?;
            if tokens.len() > MAX_FIELDS {
                return refuse("stdio.idf.field-limit", number);
            }
            tokens.push(IdfField { value: std::mem::take(&mut value), leading_comments: std::mem::take(&mut pending), comment: None });
            inline = Some((snapshot.objects.len(), tokens.len() - 1));
            if rest.as_bytes()[at] == b';' {
                let mut fields = std::mem::take(&mut tokens).into_iter();
                let class = fields.next().unwrap_or_default();
                if class.value.is_empty() {
                    return refuse("stdio.idf.empty-class", number);
                }
                if snapshot.objects.len() == MAX_OBJECTS {
                    return refuse("stdio.idf.object-limit", number);
                }
                snapshot.objects.push(IdfObject { class, fields: fields.collect() });
            }
            rest = &rest[at + 1..];
        }
        let dangling = !rest.trim().is_empty();
        append(&mut value, rest, number)?;
        if let Some(comment) = comment {
            match inline.filter(|_| !dangling) {
                Some((object, field)) => match snapshot.objects.get_mut(object) {
                    Some(object) if field == 0 => object.class.comment = Some(comment),
                    Some(object) => object.fields[field - 1].comment = Some(comment),
                    None => tokens[field].comment = Some(comment),
                },
                None => pending.push(comment),
            }
        }
    }
    if !value.is_empty() || !tokens.is_empty() {
        return refuse("stdio.idf.unterminated-object", 0);
    }
    snapshot.trailing_comments = pending;
    Ok(snapshot)
}

fn append(value: &mut String, segment: &str, line: usize) -> Result<(), IdfError> {
    let segment = segment.trim();
    if segment.is_empty() {
        return Ok(());
    }
    if !value.is_empty() {
        return refuse("stdio.idf.field-line-break", line);
    }
    if segment.len() > MAX_FIELD_BYTES {
        return refuse("stdio.idf.field-byte-limit", line);
    }
    value.push_str(segment);
    Ok(())
}

/// 📤️ Writes the canonical layout, refusing any value or comment the syntax cannot hold.
pub fn write(snapshot: &IdfSnapshot, checkpoint: &mut dyn FnMut() -> bool) -> Result<String, IdfError> {
    if snapshot.schema != DOCUMENT_SCHEMA {
        return refuse("stdio.idf.schema", 0);
    }
    if snapshot.objects.len() > MAX_OBJECTS {
        return refuse("stdio.idf.object-limit", 0);
    }
    let mut output = String::new();
    for (index, object) in snapshot.objects.iter().enumerate() {
        if index % CHECKPOINT_STRIDE == 0 && !checkpoint() {
            return refuse("stdio.idf.cancelled", 0);
        }
        if object.class.value.is_empty() {
            return refuse("stdio.idf.empty-class", 0);
        }
        if object.fields.len() > MAX_FIELDS {
            return refuse("stdio.idf.field-limit", 0);
        }
        for (position, field) in std::iter::once(&object.class).chain(&object.fields).enumerate() {
            if field.value.len() > MAX_FIELD_BYTES || field.value.trim() != field.value || field.value.contains([',', ';', '!', '\n', '\r', '\0']) {
                return refuse("stdio.idf.unrepresentable-value", 0);
            }
            let indent = if position == 0 { "" } else { "  " };
            write_comments(&mut output, indent, &field.leading_comments)?;
            output.push_str(indent);
            output.push_str(&field.value);
            output.push(if position == object.fields.len() { ';' } else { ',' });
            if let Some(comment) = &field.comment {
                output.push_str("  !");
                push_comment(&mut output, comment)?;
            }
            output.push('\n');
            if output.len() > MAX_BYTES {
                return refuse("stdio.idf.byte-limit", 0);
            }
        }
        output.push('\n');
    }
    write_comments(&mut output, "", &snapshot.trailing_comments)?;
    if output.len() > MAX_BYTES {
        return refuse("stdio.idf.byte-limit", 0);
    }
    Ok(output)
}

fn write_comments(output: &mut String, indent: &str, comments: &[String]) -> Result<(), IdfError> {
    for comment in comments {
        output.push_str(indent);
        output.push('!');
        push_comment(output, comment)?;
        output.push('\n');
    }
    Ok(())
}

fn push_comment(output: &mut String, comment: &str) -> Result<(), IdfError> {
    if comment.trim_end() != comment || comment.contains(['\n', '\r', '\0']) {
        return refuse("stdio.idf.unrepresentable-comment", 0);
    }
    output.push_str(comment);
    Ok(())
}
