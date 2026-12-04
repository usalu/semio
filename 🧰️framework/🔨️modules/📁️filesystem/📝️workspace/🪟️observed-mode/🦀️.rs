//! 🪟️ Interprets observed Windows directory/regular type and read-only attributes.

pub(super) const REPARSE_POINT: u32 = 0x400;

pub(super) fn observed_mode(attributes: u32) -> u32 {
    let kind = if attributes & 0x10 != 0 { 0o40000 } else { 0o100000 };
    let permissions = if attributes & 1 != 0 { 0o444 } else { 0o666 };
    kind | permissions
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
