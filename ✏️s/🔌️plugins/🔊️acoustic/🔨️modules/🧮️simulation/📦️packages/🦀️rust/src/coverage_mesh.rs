#[derive(Clone, Debug, PartialEq)]
pub struct CoverageMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub indices: Vec<u32>,
}

pub fn coverage_mesh(columns: usize, rows: usize) -> Option<CoverageMesh> {
    if !(1..=32).contains(&columns) || !(1..=32).contains(&rows) {
        return None;
    }

    let vertices = (columns + 1) * (rows + 1);
    let mut positions = Vec::with_capacity(vertices * 3);
    let mut normals = Vec::with_capacity(vertices * 3);
    let mut indices = Vec::with_capacity(columns * rows * 6);
    for y in 0..=rows {
        for x in 0..=columns {
            positions.extend_from_slice(&[x as f32 / columns as f32, y as f32 / rows as f32, 0.0]);
            normals.extend_from_slice(&[0.0, 0.0, 1.0]);
        }
    }
    for y in 0..rows {
        for x in 0..columns {
            let bottom_left = (y * (columns + 1) + x) as u32;
            let bottom_right = bottom_left + 1;
            let top_left = bottom_left + columns as u32 + 1;
            let top_right = top_left + 1;
            indices.extend_from_slice(&[bottom_left, bottom_right, top_right, bottom_left, top_right, top_left]);
        }
    }
    Some(CoverageMesh { positions, normals, indices })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_dimensions_outside_supported_range() {
        for (columns, rows) in [(0, 1), (1, 0), (33, 1), (1, 33), (usize::MAX, usize::MAX)] {
            assert!(coverage_mesh(columns, rows).is_none());
        }
    }

    #[test]
    fn shared_vertices_and_cell_order_are_stable() {
        let mesh = coverage_mesh(2, 1).unwrap();
        assert_eq!(mesh.positions, vec![0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.5, 1.0, 0.0, 1.0, 1.0, 0.0]);
        assert_eq!(mesh.indices, vec![0, 1, 4, 0, 4, 3, 1, 2, 5, 1, 5, 4]);
        assert!(mesh.normals.chunks_exact(3).all(|normal| normal == [0.0, 0.0, 1.0]));
    }

    #[test]
    fn maximum_grid_has_valid_counterclockwise_triangles() {
        let mesh = coverage_mesh(32, 32).unwrap();
        assert_eq!(mesh.positions.len(), 33 * 33 * 3);
        assert_eq!(mesh.normals.len(), mesh.positions.len());
        assert_eq!(mesh.indices.len(), 32 * 32 * 6);
        assert_eq!(&mesh.positions[mesh.positions.len() - 3..], &[1.0, 1.0, 0.0]);
        for triangle in mesh.indices.chunks_exact(3) {
            let vertex = |index: u32| &mesh.positions[index as usize * 3..index as usize * 3 + 3];
            let (a, b, c) = (vertex(triangle[0]), vertex(triangle[1]), vertex(triangle[2]));
            assert!((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0.0);
        }
    }
}
