pub const STAGED_TEXT_PREFILL_BYTES: usize = 1024;
const PART_BYTES: usize = 512;
const PARTS: usize = 3;

/// ✍️ Lossless borrowed UTF-8 parts that fit the staged UI text carrier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StagedTextParts<'a> {
    parts: [&'a str; PARTS],
    len: usize,
}

impl<'a> StagedTextParts<'a> {
    pub fn from_text(mut value: &'a str) -> Option<Self> {
        if value.len() > STAGED_TEXT_PREFILL_BYTES { return None; }
        let mut result = Self { parts: [""; PARTS], len: 0 };
        loop {
            let mut end = value.len().min(PART_BYTES);
            while !value.is_char_boundary(end) { end -= 1; }
            *result.parts.get_mut(result.len)? = &value[..end];
            result.len += 1;
            if end == value.len() { return Some(result); }
            value = &value[end..];
        }
    }

    pub fn from_parts<T: AsRef<str>>(parts: &'a [T]) -> Option<Self> {
        if parts.is_empty() || parts.len() > PARTS { return None; }
        let mut result = Self { parts: [""; PARTS], len: parts.len() };
        let mut bytes = 0;
        for (slot, part) in result.parts.iter_mut().zip(parts) {
            let part = part.as_ref();
            if part.len() > PART_BYTES || part.is_empty() && parts.len() != 1 { return None; }
            bytes += part.len();
            *slot = part;
        }
        (bytes <= STAGED_TEXT_PREFILL_BYTES).then_some(result)
    }

    pub fn as_slice(&self) -> &[&'a str] { &self.parts[..self.len] }
    pub fn get(&self, index: usize) -> Option<&'a str> { self.as_slice().get(index).copied() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_at_utf8_boundaries_with_no_data_loss() {
        let value = "a".repeat(511) + &"🧱".repeat(128) + "b";
        let parts = StagedTextParts::from_text(&value).unwrap();
        assert_eq!(parts.as_slice().iter().map(|part| part.len()).collect::<Vec<_>>(), [511, 512, 1]);
        assert_eq!(parts.as_slice().concat(), value);
        assert_eq!(StagedTextParts::from_parts(parts.as_slice()), Some(parts));
        assert_eq!(StagedTextParts::from_text("").unwrap().as_slice(), [""]);
        assert!(StagedTextParts::from_text(&(value + "b")).is_none());
        assert!(StagedTextParts::from_parts(&["part", ""]).is_none());
        assert!(StagedTextParts::from_parts(&["🧱".repeat(129)]).is_none());
    }
}
