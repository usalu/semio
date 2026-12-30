//! ✍️ Text writer: compact and pretty serialization of values, strings and numbers. See [`super`].

use super::*;

/// 📏️ Counts compact JSON bytes without allocating, stopping when the limit or nesting bound is exceeded.
pub fn bounded_json_len(value: &Value, maximum: usize) -> Option<usize> {
    #[derive(Clone, Copy)]
    struct Frame<'a> { value: &'a Value, next: usize }
    fn add(total: &mut usize, amount: usize, maximum: usize) -> Option<()> {
        *total = total.checked_add(amount).filter(|size| *size <= maximum)?;
        Some(())
    }
    fn string(total: &mut usize, text: &str, maximum: usize) -> Option<()> {
        add(total, text.len().checked_add(2)?, maximum)?;
        for byte in text.bytes() {
            let extra = match byte { b'"' | b'\\' | 8 | 12 | 10 | 13 | 9 => 1, 0..=31 => 5, _ => 0 };
            add(total, extra, maximum)?;
        }
        Some(())
    }
    let mut total = 0;
    let mut frames: [Option<Frame<'_>>; MAX_DEPTH as usize] = [None; MAX_DEPTH as usize];
    let mut depth = 0;
    let mut next = Some(value);
    loop {
        if let Some(value) = next.take() {
            match value {
                Value::Null => add(&mut total, 4, maximum)?,
                Value::Bool(value) => add(&mut total, if *value { 4 } else { 5 }, maximum)?,
                Value::Number(number) => {
                    let node = match number { Number::UInt(value) => ArtifactCanonicalJsonNode::U64(*value), Number::Int(value) => ArtifactCanonicalJsonNode::I64(*value), Number::Float(value) => ArtifactCanonicalJsonNode::F64(*value) };
                    add(&mut total, ArtifactCanonicalJsonScalarBytes::from_node(node).ok()?.length, maximum)?;
                }
                Value::String(text) => string(&mut total, text, maximum)?,
                Value::Array(items) => {
                    if depth >= MAX_DEPTH as usize { return None; }
                    add(&mut total, 2usize.checked_add(items.len().saturating_sub(1))?, maximum)?;
                    if !items.is_empty() { *frames.get_mut(depth)? = Some(Frame { value, next: 0 }); depth += 1; }
                }
                Value::Object(object) => {
                    if depth >= MAX_DEPTH as usize { return None; }
                    add(&mut total, 2usize.checked_add(object.len().saturating_sub(1))?, maximum)?;
                    if !object.is_empty() { *frames.get_mut(depth)? = Some(Frame { value, next: 0 }); depth += 1; }
                }
            }
        }
        loop {
            if depth == 0 { return Some(total); }
            let frame = frames[depth - 1].as_mut()?;
            match frame.value {
                Value::Array(items) if frame.next < items.len() => { next = Some(&items[frame.next]); frame.next += 1; break; }
                Value::Object(object) if frame.next < object.len() => {
                    let (key, value) = &object.0[frame.next];
                    string(&mut total, key, maximum)?;
                    add(&mut total, 1, maximum)?;
                    next = Some(value); frame.next += 1; break;
                }
                _ => { depth -= 1; frames[depth] = None; }
            }
        }
    }
}

pub fn to_string(value: &Value) -> String {
    let mut out = String::new();
    write_value(value, &mut out).expect("String accepts formatted JSON");
    out
}

/// 🧺️ Serializes borrowed values as one compact JSON array without cloning them.
pub fn to_string_array<'a>(values: impl IntoIterator<Item = &'a Value>) -> String {
    let mut out = String::new();
    out.push('[');
    for (index, value) in values.into_iter().enumerate() {
        if index != 0 { out.push(','); }
        write_value(value, &mut out).expect("String accepts formatted JSON");
    }
    out.push(']');
    out
}

pub fn to_string_pretty(value: &Value) -> String {
    let mut out = String::new();
    write_value_pretty(value, &mut out, 0).expect("String accepts formatted JSON");
    out
}

/// 🚧️ Prints exactly the normal pretty source, stopping before a write would exceed the UTF-8 limit.
pub fn to_string_pretty_bounded(value: &Value, maximum_bytes: usize) -> Option<String> {
    let mut out = BoundedText { text: String::new(), remaining: maximum_bytes };
    write_value_pretty(value, &mut out, 0).ok()?;
    Some(out.text)
}

struct BoundedText {
    text: String,
    remaining: usize,
}

impl fmt::Write for BoundedText {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.remaining = self.remaining.checked_sub(text.len()).ok_or(fmt::Error)?;
        self.text.push_str(text);
        Ok(())
    }
}

fn write_indent(out: &mut impl fmt::Write, depth: usize) -> fmt::Result {
    for _ in 0..depth {
        out.write_str("  ")?;
    }
    Ok(())
}

fn write_value_pretty(value: &Value, out: &mut impl fmt::Write, depth: usize) -> fmt::Result {
    match value {
        Value::Array(items) if !items.is_empty() => {
            out.write_str("[\n")?;
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.write_str(",\n")?;
                }
                write_indent(out, depth + 1)?;
                write_value_pretty(item, out, depth + 1)?;
            }
            out.write_char('\n')?;
            write_indent(out, depth)?;
            out.write_char(']')
        }
        Value::Object(object) if !object.is_empty() => {
            out.write_str("{\n")?;
            for (index, (key, value)) in object.iter().enumerate() {
                if index > 0 {
                    out.write_str(",\n")?;
                }
                write_indent(out, depth + 1)?;
                write_string(key, out)?;
                out.write_str(": ")?;
                write_value_pretty(value, out, depth + 1)?;
            }
            out.write_char('\n')?;
            write_indent(out, depth)?;
            out.write_char('}')
        }
        other => write_value(other, out),
    }
}

impl fmt::Display for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&to_string(self))
    }
}

fn write_value(value: &Value, out: &mut impl fmt::Write) -> fmt::Result {
    match value {
        Value::Null => out.write_str("null"),
        Value::Bool(true) => out.write_str("true"),
        Value::Bool(false) => out.write_str("false"),
        Value::Number(number) => write_number(*number, out),
        Value::String(text) => write_string(text, out),
        Value::Array(items) => {
            out.write_char('[')?;
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.write_char(',')?;
                }
                write_value(item, out)?;
            }
            out.write_char(']')
        }
        Value::Object(object) => {
            out.write_char('{')?;
            for (index, (key, value)) in object.iter().enumerate() {
                if index > 0 {
                    out.write_char(',')?;
                }
                write_string(key, out)?;
                out.write_char(':')?;
                write_value(value, out)?;
            }
            out.write_char('}')
        }
    }
}

fn write_string(text: &str, out: &mut impl fmt::Write) -> fmt::Result {
    out.write_char('"')?;
    for ch in text.chars() {
        match ch {
            '"' => out.write_str("\\\""),
            '\\' => out.write_str("\\\\"),
            '\u{0008}' => out.write_str("\\b"),
            '\u{000C}' => out.write_str("\\f"),
            '\n' => out.write_str("\\n"),
            '\r' => out.write_str("\\r"),
            '\t' => out.write_str("\\t"),
            control if (control as u32) < 0x20 => write!(out, "\\u{:04x}", control as u32),
            other => out.write_char(other),
        }?;
    }
    out.write_char('"')
}

fn write_number(number: Number, out: &mut impl fmt::Write) -> fmt::Result {
    match number {
        Number::UInt(value) => write!(out, "{value}"),
        Number::Int(value) => write!(out, "{value}"),
        Number::Float(value) => write_float_to(value, out),
    }
}

pub(super) fn write_float(value: f64, out: &mut String) {
    write_float_to(value, out).expect("String accepts formatted JSON floats");
}

#[cfg(test)]
mod borrowed_array_tests {
    use super::*;

    #[test]
    fn borrowed_array_matches_existing_owned_array_writer() {
        let values = vec![Value::Null, Value::Bool(true), Value::String("line\n\"β\"".to_owned()), Value::Array(vec![Value::Bool(false)])];
        for slice in [&values[..], &values[1..3], &values[0..0]] {
            assert_eq!(to_string_array(slice.iter()), to_string(&Value::Array(slice.to_vec())));
        }
    }
}
