//! 📦️ Strict axis-aligned shoebox shell geometry in metres.

/// 📏️ Recognizes a closed rectangular shell made of exactly two corner triangles per face.
pub fn dimensions(triangles: &[[[f64; 3]; 3]]) -> Result<[f64; 3], &'static str> {
    const INVALID: &str = "Expected a closed axis-aligned rectangular shell of twelve corner triangles.";
    if triangles.len() != 12 { return Err(INVALID); }
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for point in triangles.iter().flatten() {
        for axis in 0..3 {
            if !point[axis].is_finite() { return Err(INVALID); }
            min[axis] = min[axis].min(point[axis]);
            max[axis] = max[axis].max(point[axis]);
        }
    }
    let size = std::array::from_fn(|axis| max[axis] - min[axis]);
    if size.iter().any(|length| !length.is_finite() || *length <= 0.0) { return Err(INVALID); }
    let mut faces = [[0u8; 2]; 6];
    let mut counts = [0usize; 6];
    for triangle in triangles {
        let mut corners = [0u8; 3];
        for (index, point) in triangle.iter().enumerate() {
            for axis in 0..3 {
                if point[axis] == max[axis] { corners[index] |= 1 << axis; }
                else if point[axis] != min[axis] { return Err(INVALID); }
            }
        }
        let mask = corners.iter().fold(0u8, |mask, corner| mask | (1 << corner));
        if mask.count_ones() != 3 { return Err(INVALID); }
        let Some(axis) = (0..3).find(|axis| corners.iter().all(|corner| (corner >> axis) & 1 == (corners[0] >> axis) & 1)) else { return Err(INVALID); };
        let side = ((corners[0] >> axis) & 1) as usize;
        let face = axis * 2 + side;
        let slot = counts[face];
        if slot == 2 { return Err(INVALID); }
        faces[face][slot] = mask;
        counts[face] += 1;
    }
    for (count, face) in counts.into_iter().zip(faces) {
        if count != 2 || (face[0] | face[1]).count_ones() != 4 { return Err(INVALID); }
        let shared = face[0] & face[1];
        if shared.count_ones() != 2 { return Err(INVALID); }
        let first = shared.trailing_zeros();
        let second = (shared & !(1 << first)).trailing_zeros();
        if (first ^ second).count_ones() != 2 { return Err(INVALID); }
    }
    Ok(size)
}

/// 🧱️ Produces outward-oriented triangles for an origin-based shoebox in metres.
pub fn triangles([x, y, z]: [f64; 3]) -> [[[f64; 3]; 3]; 12] {
    let p = [[0.0, 0.0, 0.0], [x, 0.0, 0.0], [0.0, y, 0.0], [x, y, 0.0],
        [0.0, 0.0, z], [x, 0.0, z], [0.0, y, z], [x, y, z]];
    [[0, 4, 6], [0, 6, 2], [1, 3, 7], [1, 7, 5], [0, 1, 5], [0, 5, 4],
        [2, 6, 7], [2, 7, 3], [0, 2, 3], [0, 3, 1], [4, 5, 7], [4, 7, 6]]
        .map(|face| face.map(|index| p[index]))
}
