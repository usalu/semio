//! ⭕️ Outline of the brush footprint draped on the rendered grid triangles.
//!
//! An edit changes the samples closer than `radius + 1` sample spacings to its anchor, so the ring has that radius.

use super::{TerrainGridTopology, TerrainSessionCore, ELEVATION_GRID_TILE};
use std::f64::consts::TAU;

/// ⭕️ Open polylines of the ring around a north-first `[column, row]`; it breaks where no face supports it.
fn outline(positions: &[f32], topology: TerrainGridTopology<'_>, [column, row]: [f64; 2], radius: u32) -> Vec<Vec<[f32; 3]>> {
    let reach = f64::from(radius) + 1.0;
    let steps = ((TAU * reach * 4.0).ceil() as u32).clamp(64, 720);
    let mut lines = vec![Vec::new()];
    for step in 0..=steps {
        let (sine, cosine) = (TAU * f64::from(step) / f64::from(steps)).sin_cos();
        let at = [column + reach * cosine, row + reach * sine];
        let point = topology.face_at(at).map(|face| {
            let weights = face.weights(at);
            std::array::from_fn(|axis| face.vertices.iter().zip(weights).map(|(&vertex, weight)| f64::from(positions[vertex as usize * 3 + axis]) * weight).sum::<f64>() as f32)
        });
        match (point, lines.last_mut()) {
            (Some(point), Some(line)) => line.push(point),
            (None, Some(line)) if !line.is_empty() => lines.push(Vec::new()),
            _ => {}
        }
    }
    lines.retain(|line| line.len() > 1);
    lines
}

impl TerrainSessionCore {
    /// 🖌️ The brush ring around a picked `[column from west, row from south]` sample of the embedded grid.
    pub fn brush_outline(&self, [column, row]: [u32; 2], radius: u32) -> Vec<Vec<[f32; 3]>> {
        let Some(grid) = &self.elevation_grid else { return Vec::new() };
        let Some(dimensions @ [_, height]) = grid.dimensions() else { return Vec::new() };
        let (z, x, y) = ELEVATION_GRID_TILE;
        let Some(mesh) = self.tile_mesh(z, x, y) else { return Vec::new() };
        let topology = TerrainGridTopology::new(dimensions, grid.missing_samples.as_deref());
        outline(&mesh.positions, topology, [f64::from(column), f64::from(height.saturating_sub(row + 1))], radius)
    }

    /// ↕️ Height the ring is raised above the surface so depth testing keeps it visible: a twentieth of one cell, in metres.
    pub fn brush_outline_lift(&self) -> f32 {
        let (z, x, y) = ELEVATION_GRID_TILE;
        let width = self.tile_mesh(z, x, y).and_then(|mesh| Some((mesh.positions.get(3)? - mesh.positions.first()?).abs()));
        (width.unwrap_or_default() * 0.05).clamp(0.05, 20.0)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
