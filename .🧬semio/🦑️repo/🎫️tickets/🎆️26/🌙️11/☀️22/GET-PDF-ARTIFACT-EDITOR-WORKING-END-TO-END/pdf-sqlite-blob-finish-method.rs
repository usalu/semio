pub(super) fn fill_blob(
    source: &dyn ByteReadSource,
    output: &mut Vec<u8>,
    checkpoint: &mut dyn FnMut(usize, usize) -> Result<(), ValueError>,
) -> Result<(), ValueError> {
    let length = source.byte_len();
    if !output.is_empty() || output.capacity() < length {
        return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SQLite BLOB destination was not reserved"));
    }
    checkpoint(0, length)?;
    let mut buffer = [0; 4096];
    while output.len() < length {
        let start = output.len();
        if let Some(fragment) = source.contiguous_fragment(start).filter(|fragment| !fragment.is_empty()) {
            let count = fragment.len().min(length - start).min(65536);
            output.extend_from_slice(&fragment[..count]);
        } else {
            let extent = buffer.len().min(length - start);
            let count = source.read_bytes(start, &mut buffer[..extent]);
            if count == 0 || count > extent {
                return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SQLite BLOB source changed"));
            }
            output.extend_from_slice(&buffer[..count]);
        }
        checkpoint(output.len(), length)?;
    }
    Ok(())
}
