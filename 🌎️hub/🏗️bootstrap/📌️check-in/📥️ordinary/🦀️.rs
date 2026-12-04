//! 📥️ Encode ordinary committed groups without a second envelope collection.

/// 📦️ Keeps partially encoded bytes private until every owned row passes its cancellation check.
pub(super) async fn encode_flattened<T, E, F: std::future::Future<Output = ()>>(groups: impl IntoIterator<Item = Vec<T>>, count: usize, header: impl FnOnce(&mut Vec<u8>, usize), mut encode: impl FnMut(&T, &mut Vec<u8>), mut check: impl FnMut() -> Result<(), E>, mut yield_turn: impl FnMut() -> F) -> Result<Vec<u8>, E> {
    let mut output = Vec::new();
    let mut rows_since_yield = 0usize;
    header(&mut output, count);
    for group in groups {
        for row in group {
            check()?;
            encode(&row, &mut output);
            rows_since_yield += 1;
            if rows_since_yield == 64 {
                rows_since_yield = 0;
                yield_turn().await;
            }
        }
    }
    check()?;
    Ok(output)
}
