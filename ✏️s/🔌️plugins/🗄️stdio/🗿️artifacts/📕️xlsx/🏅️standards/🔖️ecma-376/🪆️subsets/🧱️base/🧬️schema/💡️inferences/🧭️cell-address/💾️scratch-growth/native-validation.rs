//! 📏 Budgeted text and package path operations for native XLSX validation.
use semio_framework_value::{NativeEncodeControl, ValueError, ValueRefusalKind};
use std::fmt::{Arguments, Write};

/// 🟰 Compares text while paying the native encoding work.
pub fn equal(left: &str, right: &str, control: &mut NativeEncodeControl<'_>) -> Result<bool, ValueError> {
    if left.len() != right.len() {
        return Ok(false);
    }
    control.scoped_stage(|control| {
        control.begin_stage(left.len())?;
        for (a, b) in left.as_bytes().chunks(256).zip(right.as_bytes().chunks(256)) {
            let same = a == b;
            control.advance(a.len())?;
            if !same {
                return Ok(false);
            }
        }
        Ok(true)
    })
}
fn scan(text: &str, control: &mut NativeEncodeControl<'_>) -> Result<Option<usize>, ValueError> {
    control.scoped_stage(|control| {
        control.begin_stage(text.len())?;
        let mut slash = None;
        for (position, byte) in text.bytes().enumerate() {
            if byte == b'/' {
                slash = Some(position)
            }
            control.step()?;
        }
        Ok(slash)
    })
}
/// 🧭 Resolves a package-relative path under the native encoding budget.
pub fn path(owner: &str, target: &str, control: &mut NativeEncodeControl<'_>) -> Result<String, ValueError> {
    if let Some(target) = target.strip_prefix('/') {
        return control.copy_text(target);
    }
    let base = scan(owner, control)?.map_or("", |position| &owner[..=position]);
    let mut parts: Vec<&str> = Vec::new();
    for text in [base, target] {
        control.scoped_stage(|control| -> Result<(), ValueError> {
            control.begin_stage(text.len())?;
            let mut start = 0;
            for (position, byte) in text.bytes().enumerate() {
                if byte == b'/' {
                    segment(&text[start..position], &mut parts, control)?;
                    start = position + 1;
                }
                control.step()?;
            }
            segment(&text[start..], &mut parts, control)
        })?;
    }
    let length = control.scoped_stage(|control| -> Result<usize, ValueError> {
        control.begin_stage(parts.len())?;
        let mut length = parts.len().saturating_sub(1);
        for part in &parts {
            length = length.checked_add(part.len()).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "XLSX relationship path size overflow"))?;
            control.step()?;
        }
        Ok(length)
    })?;
    control.charge(length)?;
    let mut output = String::new();
    output.try_reserve_exact(length).map_err(|_| ValueError::new(ValueRefusalKind::AllocationFailed, "XLSX relationship path allocation"))?;
    control.scoped_stage(|control| -> Result<(), ValueError> {
        control.begin_stage(length)?;
        for (position, part) in parts.iter().enumerate() {
            if position != 0 {
                output.push('/');
                control.step()?;
            }
            append(&mut output, part, control)?;
        }
        Ok(())
    })?;
    Ok(output)
}
fn segment<'a>(text: &'a str, parts: &mut Vec<&'a str>, control: &mut NativeEncodeControl<'_>) -> Result<(), ValueError> {
    match text {
        "" | "." => {}
        ".." => {
            parts.pop();
        }
        _ => {
            if parts.len() == parts.capacity() {
                control.charge(64 * size_of::<&str>())?;
                parts.try_reserve_exact(64).map_err(|_| ValueError::new(ValueRefusalKind::AllocationFailed, "XLSX relationship path frontier allocation"))?;
            }
            parts.push(text);
        }
    }
    Ok(())
}
fn append(output: &mut String, text: &str, control: &mut NativeEncodeControl<'_>) -> Result<(), ValueError> {
    let mut start = 0;
    while start < text.len() {
        let mut end = start.saturating_add(256).min(text.len());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        output.push_str(&text[start..end]);
        control.advance(end - start)?;
        start = end;
    }
    Ok(())
}
struct Message<'a, 'p, 'o> {
    control: &'a mut NativeEncodeControl<'p>,
    output: Option<&'o mut String>,
    length: usize,
    error: Option<ValueError>,
}
impl Write for Message<'_, '_, '_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let result = (|| -> Result<(), ValueError> {
            self.length = self.length.checked_add(text.len()).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "XLSX diagnostic size overflow"))?;
            if self.length > self.control.maximum_bytes() {
                return Err(ValueError::new(ValueRefusalKind::OwnershipLimit, "XLSX diagnostic exceeds caller limit"));
            }
            if let Some(output) = self.output.as_mut() {
                append(output, text, self.control)
            } else {
                for chunk in text.as_bytes().chunks(256) {
                    self.control.advance(chunk.len())?;
                }
                Ok(())
            }
        })();
        if let Err(error) = result {
            self.error = Some(error);
            Err(std::fmt::Error)
        } else {
            Ok(())
        }
    }
}
/// 🗣️ Formats a bounded diagnostic message under the native encoding budget.
pub fn message(arguments: Arguments<'_>, control: &mut NativeEncodeControl<'_>) -> Result<String, ValueError> {
    control.scoped_stage(|control| {
        control.begin_stage(0)?;
        let mut measure = Message { control, output: None, length: 0, error: None };
        if measure.write_fmt(arguments).is_err() {
            return Err(measure.error.unwrap_or_else(|| ValueError::new(ValueRefusalKind::InvariantViolated, "XLSX diagnostic formatting failed")));
        }
        let length = measure.length;
        control.begin_stage(length)?;
        control.charge(length)?;
        let mut output = String::new();
        output.try_reserve_exact(length).map_err(|_| ValueError::new(ValueRefusalKind::AllocationFailed, "XLSX diagnostic allocation"))?;
        let mut writer = Message { control, output: Some(&mut output), length: 0, error: None };
        if writer.write_fmt(arguments).is_err() {
            return Err(writer.error.unwrap_or_else(|| ValueError::new(ValueRefusalKind::InvariantViolated, "XLSX diagnostic formatting failed")));
        }
        Ok(output)
    })
}
