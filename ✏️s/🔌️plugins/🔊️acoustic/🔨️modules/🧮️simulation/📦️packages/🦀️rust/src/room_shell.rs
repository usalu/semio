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

/// 📏 STL coordinate units accepted by the file importer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StlLengthUnit { M, Cm, Mm, Ft, In }

impl StlLengthUnit {
    /// 🔤 Parses the canonical lower-case unit identifier.
    pub fn parse(value: &str) -> Option<Self> { match value { "m" => Some(Self::M), "cm" => Some(Self::Cm), "mm" => Some(Self::Mm), "ft" => Some(Self::Ft), "in" => Some(Self::In), _ => None } }
    /// 🔤 Returns the canonical unit identifier.
    pub fn as_str(self) -> &'static str { match self { Self::M => "m", Self::Cm => "cm", Self::Mm => "mm", Self::Ft => "ft", Self::In => "in" } }
    /// 🏷️ Returns the canonical first-party ASCII STL solid name for this unit.
    pub fn solid_name(self) -> &'static str { match self {
        Self::M => "semio-acoustic-room-metres-z-up", Self::Cm => "semio-acoustic-room-centimetres-z-up",
        Self::Mm => "semio-acoustic-room-millimetres-z-up", Self::Ft => "semio-acoustic-room-feet-z-up",
        Self::In => "semio-acoustic-room-inches-z-up",
    } }
    /// 🔎 Recognizes only canonical first-party ASCII STL solid names.
    pub fn from_solid_name(value: &str) -> Option<Self> {
        [Self::M, Self::Cm, Self::Mm, Self::Ft, Self::In].into_iter().find(|unit| unit.solid_name() == value)
    }
    fn scale(self) -> f64 { match self { Self::M => 1.0, Self::Cm => 0.01, Self::Mm => 0.001, Self::Ft => 0.3048, Self::In => 0.0254 } }
}

/// 📐 Converts a validated room envelope from its selected STL coordinate unit.
pub fn dimensions_in_metres(shell: &[[[f64; 3]; 3]], unit: StlLengthUnit, binary: bool) -> Result<[f64; 3], &'static str> {
    let scale = unit.scale();
    let coordinate = |value: f64| if binary { f64::from(value as f32) } else { value };
    let raw = dimensions(shell)?;
    let dimensions = std::array::from_fn(|axis| {
        let value = raw[axis];
        if value == coordinate(0.5 / scale) { return 0.5; }
        if value == coordinate(100.0 / scale) { return 100.0; }
        let metres = value * scale;
        if binary {
            let (min, max) = shell.iter().flatten().map(|point| point[axis]).fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), value| (min.min(value), max.max(value)));
            let ulp = |value: f64| {
                let exponent = ((value as f32).to_bits() >> 23) & 0xff;
                if exponent == 0 { 2f64.powi(-149) } else { 2f64.powi(exponent as i32 - 150) }
            };
            let error = (ulp(min) + ulp(max)) * scale * 0.5;
            for bound in [0.5, 100.0] {
                if (metres < 0.5 || metres > 100.0) && error <= bound * 1e-6 && (metres - bound).abs() <= error { return bound; }
            }
        }
        metres
    });
    if dimensions.iter().any(|length| !(0.5..=100.0).contains(length)) { return Err("Each room dimension must be between 0.5 and 100 metres."); }
    Ok(dimensions)
}

/// 🧮 Admits binary boundary coordinates when a normalized STL snapshot has no encoding metadata.
pub fn normalized_dimensions_in_metres(shell: &[[[f64; 3]; 3]], unit: StlLengthUnit) -> Result<[f64; 3], &'static str> {
    let binary_precision = shell.iter().flatten().flatten().all(|value| f64::from(*value as f32) == *value);
    dimensions_in_metres(shell, unit, binary_precision)
}
