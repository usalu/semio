//! 🔒️ The transparency lock of a layer: an edit may recolour pixels but never changes how transparent they are. The result is
//! a pure function of the image before and after the edit, so a chunked computation, a cold replay and the TypeScript twin
//! `🟦️.ts` agree byte for byte.

/// 🔒️ Locks one edited RGBA pixel against its `before`: the colour of the edit under the old alpha; a pixel that was, or
/// would become, fully transparent stays as it was. Answers whether the locked pixel still differs from `before`.
pub fn lock_pixel(before: &[u8], after: &mut [u8]) -> bool {
    if before[3] == 0 || after[3] == 0 {
        after.copy_from_slice(before);
        return false;
    }
    after[3] = before[3];
    after != before
}

/// 🔒️ [`lock_pixel`] over two RGBA8 buffers of one extent; answers whether a pixel still differs.
pub fn lock_alpha(before: &[u8], after: &mut [u8]) -> bool {
    let mut changed = false;
    for (before, after) in before.chunks_exact(4).zip(after.chunks_exact_mut(4)) {
        changed |= lock_pixel(before, after);
    }
    changed
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
