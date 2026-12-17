use semio_framework::kernel::PastePlacement;

pub fn source_pixel_affine(affine: [f64; 6], display: [u32; 2], source: [u32; 2]) -> Option<[f64; 6]> {
    if display.contains(&0) || source.contains(&0) || !affine.iter().all(|value| value.is_finite()) { return None; }
    let [a, b, c, d, x, y] = affine;
    let [w, h] = display.map(f64::from);
    let [sw, sh] = source.map(f64::from);
    let result = [a * w / sw, b * w / sw, c * h / sh, d * h / sh, x - (a * w + c * h) / 2.0, y - (b * w + d * h) / 2.0];
    result.iter().all(|value| value.is_finite()).then_some(result)
}

pub fn pasted_affine(
    placement: &PastePlacement,
    affine: [f64; 6],
    origin: [i64; 2],
    width: u32,
    height: u32,
) -> Option<[f64; 6]> {
    let [a, b, c, d, x, y] = affine;
    if width == 0 || height == 0 || !affine.iter().all(|value| value.is_finite()) {
        return None;
    }
    let [ox, oy] = origin.map(|value| value as f64);
    let unchanged = [x + a * ox + c * oy, y + b * ox + d * oy, 0.0];
    let (w, h) = (f64::from(width), f64::from(height));
    let corners = [
        [0.0, 0.0, 0.0],
        [a * w, b * w, 0.0],
        [c * h, d * h, 0.0],
        [a * w + c * h, b * w + d * h, 0.0],
    ];
    if !corners.iter().flatten().chain(&unchanged).all(|value| value.is_finite()) {
        return None;
    }
    let [translated_x, translated_y, _] = placement.point_translation(corners, unchanged);
    let result = [a, b, c, d, translated_x + (a * w + c * h) / 2.0, translated_y + (b * w + d * h) / 2.0];
    result.iter().all(|value| value.is_finite()).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework::kernel::PasteAnchor;

    #[test]
    fn rotated_crop_keeps_its_anchor_in_document_coordinates() {
        let source = [0.0, 1.0, -1.0, 0.0, 10.0, 20.0];
        let original = PastePlacement { anchor: PasteAnchor::Original, position: None };
        assert_eq!(pasted_affine(&original, source, [2, 3], 4, 2), Some([0.0, 1.0, -1.0, 0.0, 6.0, 24.0]));
        let center = PastePlacement { anchor: PasteAnchor::Middle, position: Some([100.0, 200.0, 0.0]) };
        assert_eq!(pasted_affine(&center, source, [2, 3], 4, 2), Some([0.0, 1.0, -1.0, 0.0, 100.0, 200.0]));
        assert!(pasted_affine(&center, [f64::INFINITY; 6], [0, 0], 4, 2).is_none());
    }

    #[test]
    fn source_centering_and_root_layer_center_preserve_crop_world_coordinates() {
        let original = PastePlacement { anchor: PasteAnchor::Original, position: None };
        let source = source_pixel_affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], [32, 32], [32, 32]).unwrap();
        assert_eq!(source, [1.0, 0.0, 0.0, 1.0, -16.0, -16.0]);
        assert_eq!(pasted_affine(&original, source, [16, 16], 7, 5), Some([1.0, 0.0, 0.0, 1.0, 3.5, 2.5]));
        let world = [0.0, 2.0, -3.0, 0.0, 5.0, 24.0];
        let source = source_pixel_affine(world, [64, 16], [32, 32]).unwrap();
        assert_eq!(source, [0.0, 4.0, -1.5, 0.0, 29.0, -40.0]);
        assert_eq!(pasted_affine(&original, source, [2, 3], 4, 2), Some([0.0, 4.0, -1.5, 0.0, 23.0, -24.0]));
    }
}
