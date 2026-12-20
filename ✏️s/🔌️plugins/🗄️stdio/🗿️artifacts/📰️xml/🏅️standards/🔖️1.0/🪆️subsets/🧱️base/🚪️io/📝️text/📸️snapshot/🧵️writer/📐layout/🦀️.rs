//! 📐 Canonical XML attribute wrapping.

pub(crate) fn wrap_attribute(column: usize, rendered_bytes: usize, closing_width: usize) -> bool {
    column.checked_add(1).and_then(|value| value.checked_add(rendered_bytes)).and_then(|value| value.checked_add(closing_width)).map_or(true, |width| width > 120)
}

#[cfg(test)]
mod tests {
use super::wrap_attribute;

#[test]
fn attribute_wrap_matches_canonical_byte_limit() {
    assert!(!wrap_attribute(100, 19, 0));
    assert!(wrap_attribute(100, 20, 0));
    assert!(wrap_attribute(100, 18, 2));
    assert!(wrap_attribute(usize::MAX, 1, 0));
}

}
