//! 📏️ Bounded canonical inline source and complete encoded mutation admission.

/// 📦️ Maximum decoded bytes for the deliberately small inline source profile.
pub const INLINE_SOURCE_MAX_DECODED_BYTES: usize = 4096;

/// 🚫️ The source encoding or complete encoded mutation exceeds its admission contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineAdmissionRefusal { Source, Event }

fn sextet(value: u8) -> Option<u8> {
    match value {
        b'A'..=b'Z' => Some(value - b'A'),
        b'a'..=b'z' => Some(value - b'a' + 26),
        b'0'..=b'9' => Some(value - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// ✅️ Checks canonical base64 and the complete encoded mutation before publication.
///
/// The caller must pass the same encoded mutation containing this source that it will publish,
/// together with the actual publication owner's byte limit. This check does not validate BRep
/// geometry, prove source identity, or replace retained-work and snapshot admission.
pub fn admit_inline_source_and_event(source: &str, encoded_mutation: &[u8], event_limit: usize) -> Result<usize, InlineAdmissionRefusal> {
    let bytes = source.as_bytes();
    if bytes.is_empty() || bytes.len() % 4 != 0 || bytes.len() > INLINE_SOURCE_MAX_DECODED_BYTES.div_ceil(3) * 4 {
        return Err(InlineAdmissionRefusal::Source);
    }
    let mut padding = 0;
    for (index, chunk) in bytes.chunks_exact(4).enumerate() {
        let last = index + 1 == bytes.len() / 4;
        let a = sextet(chunk[0]);
        let b = sextet(chunk[1]);
        if a.is_none() || b.is_none() { return Err(InlineAdmissionRefusal::Source); }
        match (chunk[2], chunk[3]) {
            (b'=', b'=') if last && b.unwrap() & 15 == 0 => padding = 2,
            (c, b'=') if last && sextet(c).is_some_and(|value| value & 3 == 0) => padding = 1,
            (c, d) if sextet(c).is_some() && sextet(d).is_some() => {},
            _ => return Err(InlineAdmissionRefusal::Source),
        }
    }
    let decoded = bytes.len() / 4 * 3 - padding;
    if decoded == 0 || decoded > INLINE_SOURCE_MAX_DECODED_BYTES { return Err(InlineAdmissionRefusal::Source); }
    if encoded_mutation.len() > event_limit { return Err(InlineAdmissionRefusal::Event); }
    Ok(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_padding_and_complete_event_limit() {
        assert_eq!(admit_inline_source_and_event("AA==", &[0; 16], 16), Ok(1));
        assert_eq!(admit_inline_source_and_event("AB==", &[], 16), Err(InlineAdmissionRefusal::Source));
        assert_eq!(admit_inline_source_and_event("AAB=", &[], 16), Err(InlineAdmissionRefusal::Source));
        assert_eq!(admit_inline_source_and_event("AA==AAAA", &[], 16), Err(InlineAdmissionRefusal::Source));
        assert_eq!(admit_inline_source_and_event("AA==", &[0; 17], 16), Err(InlineAdmissionRefusal::Event));
        let max = format!("{}AA==", "AAAA".repeat(1365));
        assert_eq!(admit_inline_source_and_event(&max, &[], 0), Ok(4096));
        let too_large = format!("{}AAA=", "AAAA".repeat(1365));
        assert_eq!(admit_inline_source_and_event(&too_large, &[], 0), Err(InlineAdmissionRefusal::Source));
    }
}
