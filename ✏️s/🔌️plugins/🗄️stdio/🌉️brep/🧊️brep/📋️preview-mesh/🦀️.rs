//! 🔺️ Incremental validation and conversion of one transferred face mesh.

pub(super) struct PreviewMesh {
    positions: Vec<[f64; 3]>,
    normals: Vec<[f64; 3]>,
    indices: Vec<u32>,
    vertices: usize,
    directions: usize,
    total: usize,
    done: usize,
    offset: u32,
    scale: f64,
    z_up: bool,
}

impl PreviewMesh {
    pub(super) fn new(positions: &[f32], normals: &[f32], indices: &[u32], offset: u32, scale: f64, z_up: bool) -> Result<Self, ()> {
        if positions.len() % 3 != 0 || indices.is_empty() || indices.len() % 3 != 0 || (!normals.is_empty() && normals.len() != positions.len()) || !scale.is_finite() || scale <= 0.0 { return Err(()); }
        let vertices = positions.len() / 3;
        let directions = normals.len() / 3;
        let total = vertices.checked_add(directions).and_then(|n| n.checked_add(indices.len())).ok_or(())?;
        let mut output = Self { positions: Vec::new(), normals: Vec::new(), indices: Vec::new(), vertices, directions, total, done: 0, offset, scale, z_up };
        output.positions.try_reserve_exact(vertices).map_err(|_| ())?;
        output.normals.try_reserve_exact(directions).map_err(|_| ())?;
        output.indices.try_reserve_exact(indices.len()).map_err(|_| ())?;
        Ok(output)
    }

    pub(super) fn done(&self) -> usize { self.done }
    pub(super) fn total(&self) -> usize { self.total }

    pub(super) fn step(&mut self, positions: &[f32], normals: &[f32], indices: &[u32], budget: usize) -> Result<bool, ()> {
        for _ in 0..budget.min(self.total - self.done) {
            if self.done < self.vertices {
                let start = self.done * 3;
                self.positions.push(convert(&positions[start..start + 3], self.scale, self.z_up)?);
            } else if self.done < self.vertices + self.directions {
                let start = (self.done - self.vertices) * 3;
                self.normals.push(convert(&normals[start..start + 3], 1.0, self.z_up)?);
            } else {
                let index = indices[self.done - self.vertices - self.directions];
                if index as usize >= self.vertices { return Err(()); }
                self.indices.push(index.checked_add(self.offset).ok_or(())?);
            }
            self.done += 1;
        }
        Ok(self.done == self.total)
    }

    pub(super) fn finish(self) -> (Vec<[f64; 3]>, Vec<[f64; 3]>, Vec<u32>) { (self.positions, self.normals, self.indices) }
}

fn convert(point: &[f32], scale: f64, z_up: bool) -> Result<[f64; 3], ()> {
    if point.iter().any(|value| !value.is_finite()) { return Err(()); }
    let [x, y, z] = [f64::from(point[0]) * scale, f64::from(point[1]) * scale, f64::from(point[2]) * scale];
    Ok(if z_up { [x, z, -y] } else { [x, y, z] })
}
