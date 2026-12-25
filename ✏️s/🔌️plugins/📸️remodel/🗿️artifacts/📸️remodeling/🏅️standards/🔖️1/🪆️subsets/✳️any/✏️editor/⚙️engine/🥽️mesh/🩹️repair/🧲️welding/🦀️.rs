//! 🧲️ Welding of the vertices the published `f32` positions cannot tell apart: they become one vertex, the triangles that
//! collapse go and two triangles left back to back cancel each other. See [`super`].

use super::*;

/// 🧲️ Resumable weld, one triangle per unit; unreferenced vertices are left out.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct BoundedWeldPreparation {
    cursor: usize,
    renumbered: BTreeMap<[u32; 3], u32>,
    faces: BTreeMap<[u32; 3], usize>,
    cancelled: BTreeSet<usize>,
    kept: Vec<[u32; 3]>,
    positions: Vec<[f64; 3]>,
}

impl BoundedWeldPreparation {
    pub fn new() -> Self {
        Self::default()
    }

    /// ⏱️ Welds the corners of at most `item_budget` triangles; `true` once every triangle was taken.
    pub fn advance(&mut self, mesh: &TriMesh, item_budget: usize) -> bool {
        let end = self.cursor.saturating_add(item_budget.max(1)).min(mesh.triangles.len());
        for &triangle in &mesh.triangles[self.cursor..end] {
            let welded = triangle.map(|vertex| {
                let position = mesh.positions[vertex as usize];
                let next = self.positions.len() as u32;
                let index = *self.renumbered.entry(position.map(|value| (value as f32).to_bits())).or_insert(next);
                if index == next {
                    self.positions.push(position);
                }
                index
            });
            let [a, b, c] = welded;
            if a == b || b == c || c == a {
                continue;
            }
            let mut key = welded;
            key.sort_unstable();
            match self.faces.remove(&key) {
                Some(opposite) => {
                    self.cancelled.insert(opposite);
                }
                None => {
                    self.faces.insert(key, self.kept.len());
                    self.kept.push(welded);
                }
            }
        }
        self.cursor = end;
        end == mesh.triangles.len()
    }

    pub fn finish(self, mesh: &mut TriMesh) {
        mesh.triangles = self.kept.into_iter().enumerate().filter(|(index, _)| !self.cancelled.contains(index)).map(|(_, triangle)| triangle).collect();
        mesh.positions = self.positions;
    }
}
