//! 📦️ Exact bundle bytes for a physically opened mixed generation.

/// 🔗️ Requires the nonempty caller-selected bytes to equal the opened file.
pub(crate) fn matches(expected: &[u8], actual: &[u8]) -> bool {
    !expected.is_empty() && expected == actual
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn shared_bundle_binding_cases() {
        fn value(text: &str) -> &str { if text == "~" { "" } else { text } }
        for line in include_str!("🧪️tests/🔣️.txt").lines() {
            let fields: Vec<_> = line.split('|').collect();
            assert_eq!(matches(value(fields[1]).as_bytes(), value(fields[2]).as_bytes()), fields[3] == "1", "{}", fields[0]);
        }
    }
}
