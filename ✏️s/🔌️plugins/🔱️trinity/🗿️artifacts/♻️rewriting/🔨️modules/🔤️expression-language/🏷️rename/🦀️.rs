//! ✏️ Renames a variable in place and leaves every other byte as the user wrote it.
use crate::lexer::{content, MAXIMUM_BYTES};
use crate::parser::{analyse, Code, SyntaxError};
use crate::printer::name;

/// ✍️ Replaces the variable `from` by `to`; a quoted occurrence stays quoted.
pub fn rename(text: &str, from: &str, to: &str) -> Result<String, SyntaxError> {
    let (_, variables) = analyse(text)?;
    if to.is_empty() {
        return Err(SyntaxError { code: Code::EmptyName, start: 0, end: 0 });
    }
    let plain = name(to, true);
    let quoted = if plain.starts_with('`') { plain.clone() } else { format!("`{plain}`") };
    let mut renamed = String::new();
    let mut copied = 0;
    for (start, end) in variables {
        let written = &text[start..end];
        if content(written) != from {
            continue;
        }
        let replacement = if written.starts_with('`') { &quoted } else { &plain };
        let length = renamed.len() + (start - copied) + replacement.len() + (text.len() - end);
        if length > MAXIMUM_BYTES {
            return Err(SyntaxError { code: Code::TooLong, start, end });
        }
        renamed.push_str(&text[copied..start]);
        renamed.push_str(replacement);
        copied = end;
    }
    renamed.push_str(&text[copied..]);
    Ok(renamed)
}
