// DRAFT, never compiled. Twin of `codec.ts`; laws: `fixture.json` (same bytes and decoded values).
/// 📦️ Media type of one mesh or cloud as one blob with 16-bit positions.
pub const PACKED_GEOMETRY_MEDIA_TYPE: &str = "application/vnd.semio.packed-geometry";
const HEADER: usize = 40;

/// 🧊️ The values of one packed mesh or cloud.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedGeometry {
    pub positions: Vec<f32>,
    pub colors: Option<Vec<u8>>,
    pub normals: Option<Vec<i8>>,
    pub confidence: Option<Vec<u8>>,
    pub classification: Option<Vec<u8>>,
    pub indices: Option<Vec<u32>>,
}

fn lengths(flags: u32, n: usize) -> [usize; 4] {
    [(1, 3), (2, 2), (8, 1), (16, 1)].map(|(bit, per)| if flags & bit != 0 { per * n } else { 0 })
}

impl PackedGeometry {
    /// 🗜️ The bytes, or `None` when a field does not match the vertex count, an index is out of range or a position is not finite.
    pub fn pack(&self) -> Option<Vec<u8>> {
        let n = self.positions.len() / 3;
        let flags = u32::from(self.colors.is_some()) | u32::from(self.normals.is_some()) << 1 | u32::from(self.indices.is_some()) << 2 | u32::from(self.confidence.is_some()) << 3 | u32::from(self.classification.is_some()) << 4;
        let normals: Option<Vec<u8>> = self.normals.as_ref().map(|values| values.iter().map(|value| *value as u8).collect());
        let fields = [self.colors.as_ref(), normals.as_ref(), self.confidence.as_ref(), self.classification.as_ref()];
        let fits = self.positions.len() % 3 == 0 && self.positions.iter().all(|value| value.is_finite()) && lengths(flags, n).iter().zip(fields).all(|(length, field)| field.map_or(0, Vec::len) == *length);
        let indices = self.indices.as_deref().unwrap_or_default();
        if !fits || indices.iter().any(|index| *index as usize >= n) {
            return None;
        }
        let mut low = [if n == 0 { 0.0 } else { f32::INFINITY }; 3];
        let mut high = [if n == 0 { 0.0 } else { f32::NEG_INFINITY }; 3];
        for (at, value) in self.positions.iter().enumerate() {
            low[at % 3] = low[at % 3].min(*value);
            high[at % 3] = high[at % 3].max(*value);
        }
        let step: [f32; 3] = std::array::from_fn(|axis| ((f64::from(high[axis]) - f64::from(low[axis])) / 65_535.0) as f32);
        let mut bytes = b"SPG1".to_vec();
        [flags, n as u32, indices.len() as u32].iter().for_each(|value| bytes.extend(value.to_le_bytes()));
        low.iter().chain(&step).for_each(|value| bytes.extend(value.to_le_bytes()));
        for (at, value) in self.positions.iter().enumerate() {
            let axis = at % 3;
            let q = if step[axis] == 0.0 { 0.0 } else { ((f64::from(*value) - f64::from(low[axis])) / f64::from(step[axis])).round().min(65_535.0) };
            bytes.extend((q as u16).to_le_bytes());
        }
        fields.into_iter().flatten().for_each(|field| bytes.extend_from_slice(field));
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        indices.iter().for_each(|index| bytes.extend(index.to_le_bytes()));
        Some(bytes)
    }

    /// 🔍️ The values, or `None` when `bytes` are not one whole packed geometry.
    pub fn unpack(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < HEADER || &bytes[..4] != b"SPG1" {
            return None;
        }
        let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let (flags, n, m) = (word(4), word(8) as usize, word(12) as usize);
        if flags > 31 || (flags & 4 == 0 && m != 0) || n > bytes.len() / 6 || m > bytes.len() / 4 {
            return None;
        }
        let fields = lengths(flags, n);
        let start = (HEADER + 6 * n + fields.iter().sum::<usize>()).next_multiple_of(4);
        if bytes.len() != start + 4 * m {
            return None;
        }
        let low: [f64; 3] = std::array::from_fn(|axis| f64::from(f32::from_bits(word(16 + 4 * axis))));
        let step: [f64; 3] = std::array::from_fn(|axis| f64::from(f32::from_bits(word(28 + 4 * axis))));
        let positions = (0..3 * n).map(|at| (low[at % 3] + f64::from(u16::from_le_bytes([bytes[HEADER + 2 * at], bytes[HEADER + 2 * at + 1]])) * step[at % 3]) as f32).collect();
        let mut at = HEADER + 6 * n;
        let [colors, normals, confidence, classification] = std::array::from_fn(|field| {
            let part = bytes[at..at + fields[field]].to_vec();
            at += fields[field];
            (flags & [1, 2, 8, 16][field] != 0).then_some(part)
        });
        let indices: Option<Vec<u32>> = (flags & 4 != 0).then(|| (0..m).map(|index| word(start + 4 * index)).collect());
        if indices.iter().flatten().any(|index| *index as usize >= n) {
            return None;
        }
        Some(Self { positions, colors, normals: normals.map(|values: Vec<u8>| values.into_iter().map(|value| value as i8).collect()), confidence, classification, indices })
    }
}
