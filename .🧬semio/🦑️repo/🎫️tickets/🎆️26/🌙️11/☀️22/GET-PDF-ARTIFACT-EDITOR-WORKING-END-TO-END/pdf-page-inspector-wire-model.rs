const MAXIMUM_DOCUMENT_BYTES: usize = 512;

fn canonical_decimal(value: &str) -> Option<u64> {
    let bytes = value.as_bytes();
    if bytes.is_empty() || (bytes.len() > 1 && bytes[0] == b'0') || bytes.iter().any(|byte| !byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn authority_fields(page: f64, instance: f64, document: &str, revision: &str, generation: &str, epoch: &str) -> bool {
    let canonical_number = |value: f64, minimum| (minimum..=f64::from(u32::MAX)).contains(&value) && value.fract() == 0.0;
    canonical_number(page, 1.0)
        && canonical_number(instance, 0.0)
        && !document.is_empty()
        && document.len() <= MAXIMUM_DOCUMENT_BYTES
        && revision.len() == 64
        && revision.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        && canonical_decimal(generation).is_some()
        && canonical_decimal(epoch).is_some_and(|epoch| epoch < u64::MAX)
}
