//! 🧊️ Fixed-memory binary STL record producer.

/// 🧵️ Produces one bounded header or triangle record at a time.
pub struct BinaryStlWriter {
    declared: u32,
    accepted: u32,
    scale: f64,
    pending: [u8; 84],
    length: usize,
    offset: usize,
}

impl BinaryStlWriter {
    /// 🌱️ Begins a binary STL with an exact triangle count and uniform scale.
    pub fn new(triangle_count: u32, scale: f64) -> Result<Self, &'static str> {
        if !scale.is_finite() { return Err("stl-scale-not-finite"); }
        let mut pending = [0; 84];
        pending[80..84].copy_from_slice(&triangle_count.to_le_bytes());
        Ok(Self { declared: triangle_count, accepted: 0, scale, pending, length: 84, offset: 0 })
    }

    /// 📏️ Exact binary file size for the declared triangle count.
    pub fn total_bytes(&self) -> u64 { 84 + u64::from(self.declared) * 50 }

    /// 📬️ Whether the current header or record still needs output space.
    pub fn has_pending(&self) -> bool { self.offset < self.length }

    /// 🔺️ Admits one triangle after the preceding output is fully drained.
    pub fn push_triangle(&mut self, triangle: [[f64; 3]; 3]) -> Result<(), &'static str> {
        if self.has_pending() { return Err("stl-output-pending"); }
        if self.accepted == self.declared { return Err("stl-triangle-count-exceeded"); }
        let mut vertices = [[0f32; 3]; 3];
        for (target, source) in vertices.iter_mut().zip(triangle) {
            for (target, value) in target.iter_mut().zip(source) {
                let scaled = value * self.scale;
                if !value.is_finite() || !scaled.is_finite() || scaled.abs() > f64::from(f32::MAX) { return Err("stl-coordinate-not-representable"); }
                *target = scaled as f32;
            }
        }
        let u = std::array::from_fn::<_, 3, _>(|i| f64::from(vertices[1][i]) - f64::from(vertices[0][i]));
        let v = std::array::from_fn::<_, 3, _>(|i| f64::from(vertices[2][i]) - f64::from(vertices[0][i]));
        let n = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]];
        let magnitude = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt();
        let normal = if magnitude == 0.0 { [0.0f32; 3] } else { n.map(|value| (value / magnitude) as f32) };
        let mut record = [0u8; 50];
        for (index, value) in normal.into_iter().chain(vertices.into_iter().flatten()).enumerate() {
            record[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        self.pending[..50].copy_from_slice(&record);
        self.offset = 0;
        self.length = 50;
        self.accepted += 1;
        Ok(())
    }

    /// 📤️ Copies the next portion into caller-owned output and returns its length.
    pub fn drain(&mut self, output: &mut [u8]) -> usize {
        let count = output.len().min(self.length - self.offset);
        output[..count].copy_from_slice(&self.pending[self.offset..self.offset + count]);
        self.offset += count;
        count
    }

    /// ✅️ Confirms the declared count and every output record were fully written.
    pub fn finish(&self) -> Result<(), &'static str> {
        if self.has_pending() || self.accepted != self.declared { return Err("stl-output-incomplete"); }
        Ok(())
    }
}
