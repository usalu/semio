//! 📏️ Conservative wire bound for the numeric-byte clipboard envelope.

/// 🎚️ Caps the stored PNG before allocation so the enclosing numeric-byte JSON fits.
pub fn maximum_png_bytes(maximum_wire: usize, metadata_wire: usize) -> usize {
    maximum_wire.saturating_sub(metadata_wire) / 5
}

/// 📦️ Reserves five bytes for each unsigned PNG byte and a fixed metadata envelope.
pub fn fragment_fits(png_bytes: usize, maximum_wire: usize, metadata_wire: usize) -> bool {
    png_bytes.checked_mul(5)
        .and_then(|bytes| bytes.checked_add(metadata_wire))
        .is_some_and(|bytes| bytes <= maximum_wire)
}

#[cfg(test)]
mod tests {
    use super::{fragment_fits, maximum_png_bytes};

    #[test]
    fn rejects_overflow_and_the_first_out_of_budget_byte() {
        let limit = 6 * 1_048_576 + 16_384;
        assert!(fragment_fits(1_048_576 + 1024, limit, 16_384));
        assert_eq!(maximum_png_bytes(limit, 16_384), (limit - 16_384) / 5);
        assert!(fragment_fits(maximum_png_bytes(limit, 16_384), limit, 16_384));
        assert!(!fragment_fits((limit - 16_384) / 5 + 1, limit, 16_384));
        assert!(!fragment_fits(usize::MAX, limit, 16_384));
    }
}

pub const fn mounted_png_ceiling(wire_bytes: usize, release: usize) -> usize {
    if wire_bytes < release { wire_bytes } else { release }
}
