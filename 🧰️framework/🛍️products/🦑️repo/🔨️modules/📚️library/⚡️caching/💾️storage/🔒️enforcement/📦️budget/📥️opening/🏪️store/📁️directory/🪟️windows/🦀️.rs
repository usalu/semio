//! 🪟️ Binds the Win32 path spelling used by the original storage queue.

use std::borrow::Cow;

fn drive_path(value: &str) -> bool {
    matches!(value.as_bytes(), [drive, b':', b'\\', ..] if drive.is_ascii_alphabetic())
}

fn unc_tail(value: &str) -> bool {
    let mut parts = value.split('\\');
    let valid = |part: &str| !part.is_empty() && part != "." && part != ".." && !part.contains([':', '/', '\0']);
    parts.next().is_some_and(valid) && parts.next().is_some_and(valid)
}

/// 🧷️ Checks the original DOS or UNC spelling against the canonical Win32 descriptor name.
pub(super) fn same_visible_path(expected: &str, physical: &str) -> bool {
    fn visible(value: &str) -> Option<Cow<'_, str>> {
        if let Some(tail) = value.strip_prefix(r"\\?\UNC\") {
            return unc_tail(tail).then(|| Cow::Owned(format!(r"\\{tail}")));
        }
        let value = value.strip_prefix(r"\\?\").unwrap_or(value);
        if drive_path(value) {
            return Some(Cow::Borrowed(value));
        }
        let tail = value.strip_prefix(r"\\")?;
        unc_tail(tail).then_some(Cow::Borrowed(value))
    }
    visible(physical).is_some_and(|visible| visible == expected)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
