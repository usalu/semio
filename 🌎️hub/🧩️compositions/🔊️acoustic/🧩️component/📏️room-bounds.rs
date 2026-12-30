//! 📏️ Axis-aligned edge placement for the native rectangular room viewport.

/// 📐️ A legible edge width in model metres, scaled to the smallest room dimension.
pub(super) fn edge_thickness(dimensions: [f64; 3]) -> f64 {
    (dimensions.into_iter().fold(f64::INFINITY, f64::min) * 0.012).clamp(0.01, 0.15)
}

/// 🧱️ The centre and scale of each of the twelve unit-box edge instances.
pub(super) fn edge_boxes(dimensions: [f64; 3]) -> [([f64; 3], [f64; 3]); 12] {
    let thickness = edge_thickness(dimensions);
    std::array::from_fn(|index| {
        let axis = index / 4;
        let middle = (axis + 1) % 3;
        let outer = (axis + 2) % 3;
        let mut scale = [thickness; 3];
        scale[axis] = dimensions[axis] + thickness;
        let mut position = [0.0; 3];
        position[axis] = dimensions[axis] * 0.5;
        position[middle] = if index % 4 < 2 { 0.0 } else { dimensions[middle] };
        position[outer] = if index % 2 == 0 { 0.0 } else { dimensions[outer] };
        (position, scale)
    })
}


pub(super) struct SegmentBox {
    pub centre: [f64; 3],
    pub rotation: [f64; 4],
    pub scale: [f64; 3],
}

/// 🪄️ Positions an X-aligned unit box along the acoustic segment.
pub(super) fn segment_box(start: [f64; 3], end: [f64; 3], width: f64) -> Option<SegmentBox> {
    let [x, y, z] = std::array::from_fn(|i| end[i] - start[i]);
    let horizontal = x.hypot(y);
    let length = horizontal.hypot(z);
    if length <= f64::EPSILON { return None; }
    let (pitch_sin, pitch_cos) = (-0.5 * z.atan2(horizontal)).sin_cos();
    let (yaw_sin, yaw_cos) = (0.5 * y.atan2(x)).sin_cos();
    Some(SegmentBox {
        centre: std::array::from_fn(|i| (start[i] + end[i]) * 0.5),
        rotation: [-yaw_sin * pitch_sin, yaw_cos * pitch_sin, yaw_sin * pitch_cos, yaw_cos * pitch_cos],
        scale: [length, width, width],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_box_spans_its_endpoints_in_any_direction() {
        let start = [2.0, 3.0, 1.0];
        for end in [[-2.0, 3.0, 1.0], [3.0, 4.0, 8.0], [2.0, 3.0, 3.0]] {
            let path = segment_box(start, end, 0.02).unwrap();
            let [x, y, z, w] = path.rotation;
            let unit_x = [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)];
            for axis in 0..3 {
                let half = unit_x[axis] * path.scale[0] * 0.5;
                assert!((path.centre[axis] - half - start[axis]).abs() < 1e-12);
                assert!((path.centre[axis] + half - end[axis]).abs() < 1e-12);
            }
            assert_eq!(path.scale[1..], [0.02, 0.02]);
        }
        assert!(segment_box(start, start, 0.02).is_none());
    }
}
