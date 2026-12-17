//! 📋️ Coverage arithmetic for Raster clipboard fragments and their corresponding cuts.

/// ✂️ Applies one selection coverage to straight-alpha RGBA and the existing Clear semantics.
pub fn selected_and_cleared(pixel: [u8; 4], coverage: u8) -> ([u8; 4], [u8; 4]) {
    let alpha = u32::from(pixel[3]);
    let coverage = u32::from(coverage);
    let selected_alpha = ((alpha * coverage + 127) / 255) as u8;
    let cleared_alpha = ((alpha * (255 - coverage) + 127) / 255) as u8;
    let selected = if coverage == 0 { [0; 4] } else { [pixel[0], pixel[1], pixel[2], selected_alpha] };
    let cleared = if coverage == 255 {
        [0; 4]
    } else if coverage > 0 && cleared_alpha == 0 {
        [0, 0, 0, cleared_alpha]
    } else {
        [pixel[0], pixel[1], pixel[2], cleared_alpha]
    };
    (selected, cleared)
}

#[cfg(test)]
mod tests {
    use super::selected_and_cleared;

    #[test]
    fn coverage_matches_selection_and_clear() {
        assert_eq!(selected_and_cleared([70, 80, 90, 128], 128), ([70, 80, 90, 64], [70, 80, 90, 64]));
        assert_eq!(selected_and_cleared([40, 50, 60, 128], 255), ([40, 50, 60, 128], [0, 0, 0, 0]));
        assert_eq!(selected_and_cleared([10, 20, 30, 0], 0), ([0, 0, 0, 0], [10, 20, 30, 0]));
    }
}
