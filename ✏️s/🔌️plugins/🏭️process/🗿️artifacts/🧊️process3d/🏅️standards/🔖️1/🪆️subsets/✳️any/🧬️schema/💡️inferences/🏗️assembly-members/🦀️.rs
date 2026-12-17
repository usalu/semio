//! 🏗️ Placement and exact horizontal contact of aligned assembly blanks.

/// 📦️ Evaluates a blank envelope against every occupied envelope at the insertion cursor.
pub fn member_placement_bounds(
    origin: [f64; 3],
    dimensions: [f64; 3],
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Option<[[f64; 3]; 2]> {
    let bounds = [origin, std::array::from_fn(|axis| origin[axis] + dimensions[axis])];
    if !valid_box(bounds) {
        return None;
    }
    (!occupied.into_iter().any(|other| {
        !valid_box(other)
            || (0..3).all(|axis| origin[axis].max(other[0][axis]) < bounds[1][axis].min(other[1][axis]))
    }))
    .then_some(bounds)
}

/// 🤝️ Returns the common horizontal face plane of certified lower and upper blanks.
pub fn horizontal_contact_height(lower: [[f64; 3]; 2], upper: [[f64; 3]; 2]) -> Option<f64> {
    let height = lower[1][2];
    (valid_box(lower)
        && valid_box(upper)
        && height == upper[0][2]
        && (0..2).all(|axis| lower[0][axis].max(upper[0][axis]) < lower[1][axis].min(upper[1][axis])))
    .then_some(height)
}

fn valid_box([min, max]: [[f64; 3]; 2]) -> bool {
    (0..3).all(|axis| min[axis].is_finite() && max[axis].is_finite() && max[axis] > min[axis])
}
