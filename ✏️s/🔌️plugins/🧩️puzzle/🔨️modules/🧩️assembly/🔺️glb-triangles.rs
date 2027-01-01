//! 🔺️ Extracts one posed triangle at a time from checked GLB byte spans.
use super::{compose, determinant, multiply, point, Matrix, Y_UP_TO_Z_UP};
use super::glb_ranges::{AccessorCursor, MeshAccessorRange};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use std::ops::Range;

#[path = "🪟️glb-scene.rs"]
pub mod scene;

/// 🧭️ Maps GLB mesh positions into the Z-up assembly while preserving facing.
#[derive(Clone, Copy)]
pub struct TrianglePlacement {
    transform: Matrix,
    reverse: bool,
}

impl TrianglePlacement {
    /// 📐️ Composes the GLB node world transform and the editor's assembly pose.
    pub fn new(node: [f64; 16], translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Result<Self, &'static str> {
        if !node.iter().chain(&translation).chain(&rotation).chain(&scale).all(|value| value.is_finite())
            || [node[3], node[7], node[11], node[15]] != [0.0, 0.0, 0.0, 1.0]
        {
            return Err("invalid-triangle-placement");
        }
        let largest = rotation.into_iter().map(f64::abs).fold(0.0, f64::max);
        let unit = if largest == 0.0 { [0.0, 0.0, 0.0, 1.0] } else { rotation.map(|value| value / largest) };
        let pose = compose(translation, unit, scale);
        let transform = multiply(&pose, &multiply(&Y_UP_TO_Z_UP, &node));
        let parity = [determinant(&pose), determinant(&node)];
        if !transform.iter().chain(&parity).all(|value| value.is_finite()) { return Err("invalid-triangle-placement"); }
        Ok(Self { transform, reverse: (parity[0] < 0.0) != (parity[1] < 0.0) })
    }

    fn vertex(&self, [x, y, z]: [f64; 3]) -> Result<[f64; 3], &'static str> {
        let placed = point(&self.transform, &SemioPoint3 { x, y, z });
        let result = [placed.x, placed.y, placed.z];
        if result.iter().all(|value| value.is_finite()) { Ok(result) } else { Err("nonfinite-triangle-position") }
    }
}

#[derive(Clone, Copy)]
enum Topology { Triangles, Strip, Fan }

impl Topology {
    fn plan(mode: u32, length: usize) -> Result<(Self, usize), &'static str> {
        if length < 3 { return Err("invalid-triangle-count"); }
        Ok(match mode {
            4 if length % 3 == 0 => (Self::Triangles, length / 3),
            4 => return Err("invalid-triangle-count"),
            5 => (Self::Strip, length - 2),
            6 => (Self::Fan, length - 2),
            _ => return Err("unsupported-triangle-mode"),
        })
    }

    fn element(self, triangle: usize, corner: usize) -> usize {
        match self {
            Self::Triangles => 3 * triangle + corner,
            Self::Strip => triangle + corner,
            Self::Fan => if corner == 0 { 0 } else { triangle + corner },
        }
    }

    fn reverse(self, triangle: usize) -> bool { matches!(self, Self::Strip) && triangle % 2 == 1 }
}

enum Read { Index(AccessorCursor), Position(AccessorCursor) }

/// 📑️ A physical-page cursor for an indexed or implicit triangle primitive.
/// Whole pages remain with the caller. This cursor retains at most one triangle and a partial scalar.
pub struct GlbTriangleCursor {
    position: AccessorCursor,
    indices: Option<AccessorCursor>,
    placement: TrianglePlacement,
    topology: Topology,
    count: usize,
    triangle: usize,
    corner: usize,
    corners: [[f64; 3]; 3],
    read: Option<Read>,
}

impl GlbTriangleCursor {
    /// 🎟️ Binds one primitive's validated accessors and exact output face count.
    pub fn new(position: &MeshAccessorRange, indices: Option<&MeshAccessorRange>, mode: u32, placement: TrianglePlacement) -> Result<Self, &'static str> {
        if position.semantic != "POSITION" || position.components != 3 { return Err("invalid-triangle-position-accessor"); }
        if let Some(indices) = indices {
            if indices.semantic != "INDICES" || (indices.mesh, indices.primitive) != (position.mesh, position.primitive)
                || indices.components != 1 || indices.normalized || !matches!(indices.component_type, 5121 | 5123 | 5125)
            {
                return Err("invalid-triangle-index-accessor");
            }
        }
        let (topology, count) = Topology::plan(mode, indices.map_or(position.count, |range| range.count))?;
        let mut cursor = Self {
            position: AccessorCursor::new(position)?,
            indices: indices.map(AccessorCursor::new).transpose()?,
            placement, topology, count, triangle: 0, corner: 0, corners: [[0.0; 3]; 3], read: None,
        };
        cursor.start_corner()?;
        Ok(cursor)
    }

    /// 🧮️ The exact number of faces this primitive contributes, including degenerate faces.
    pub fn triangle_count(&self) -> usize { self.count }

    fn start_corner(&mut self) -> Result<(), &'static str> {
        let element = self.topology.element(self.triangle, self.corner);
        self.read = Some(if let Some(indices) = &self.indices {
            Read::Index(indices.from_element(element)?)
        } else {
            Read::Position(self.position.from_element(element)?)
        });
        Ok(())
    }

    /// 📍️ The next source-file component range, independent of how bytes are paged by storage.
    pub fn next_range(&self) -> Option<Range<usize>> {
        match self.read.as_ref()? {
            Read::Index(cursor) | Read::Position(cursor) => cursor.next_component_range(),
        }
    }

    /// 📥️ Consumes one component fragment and emits a complete triangle when all its corners are ready.
    pub fn advance(&mut self, offset: usize, bytes: &[u8]) -> Result<(usize, Option<[[f64; 3]; 3]>), &'static str> {
        match self.read.as_mut().ok_or("triangle-source-complete")? {
            Read::Index(cursor) => {
                let (consumed, scalar) = cursor.advance(offset, bytes)?;
                if let Some(scalar) = scalar {
                    let Ok(vertex) = self.position.from_element(scalar.value as usize) else {
                        self.read = None;
                        return Err("triangle-index-out-of-range");
                    };
                    self.read = Some(Read::Position(vertex));
                }
                Ok((consumed, None))
            }
            Read::Position(cursor) => {
                let (consumed, scalar) = cursor.advance(offset, bytes)?;
                let Some(scalar) = scalar else { return Ok((consumed, None)); };
                if !scalar.value.is_finite() {
                    self.read = None;
                    return Err("nonfinite-triangle-position");
                }
                self.corners[self.corner][scalar.component] = scalar.value;
                if scalar.component != 2 { return Ok((consumed, None)); }
                let placed = self.placement.vertex(self.corners[self.corner]);
                if placed.is_err() { self.read = None; }
                self.corners[self.corner] = placed?;
                self.corner += 1;
                if self.corner < 3 {
                    self.start_corner()?;
                    return Ok((consumed, None));
                }
                let mut triangle = self.corners;
                if self.placement.reverse != self.topology.reverse(self.triangle) { triangle.swap(1, 2); }
                self.corner = 0;
                self.triangle += 1;
                if self.triangle == self.count { self.read = None; } else { self.start_corner()?; }
                Ok((consumed, Some(triangle)))
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn fixture() -> Value {
        serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/glb-triangles.json")).unwrap()
    }

    fn extent(row: &Value, key: &str) -> usize { row[key].as_u64().unwrap() as usize }

    fn vector<const N: usize>(value: &Value) -> [f64; N] {
        let values = value.as_array().unwrap();
        assert_eq!(values.len(), N);
        std::array::from_fn(|index| values[index].as_f64().unwrap())
    }

    fn spans(law: &Value, case: &Value) -> (Vec<u8>, MeshAccessorRange, Option<MeshAccessorRange>) {
        let offset = extent(law, "positionOffset");
        let stride = extent(law, "positionStride");
        let index_offset = extent(law, "indexOffset");
        let positions = law["positions"].as_array().unwrap();
        let indices = case["indices"].as_array();
        let mut bytes = vec![0; index_offset + indices.map_or(0, |row| 2 * row.len())];
        for (index, row) in positions.iter().enumerate() {
            for (axis, coordinate) in vector::<3>(row).into_iter().enumerate() {
                let start = offset + index * stride + axis * 4;
                bytes[start..start + 4].copy_from_slice(&(coordinate as f32).to_le_bytes());
            }
        }
        let position = MeshAccessorRange {
            mesh: 0, primitive: 0, semantic: "POSITION".into(), accessor: 0, offset,
            length: (positions.len() - 1) * stride + 12, stride, count: positions.len(),
            element_size: 12, component_type: 5126, components: 3, normalized: false,
        };
        let indices = indices.map(|row| {
            for (index, value) in row.iter().enumerate() {
                let start = index_offset + index * 2;
                bytes[start..start + 2].copy_from_slice(&(value.as_u64().unwrap() as u16).to_le_bytes());
            }
            MeshAccessorRange {
                mesh: 0, primitive: 0, semantic: "INDICES".into(), accessor: 1, offset: index_offset,
                length: 2 * row.len(), stride: 2, count: row.len(), element_size: 2,
                component_type: 5123, components: 1, normalized: false,
            }
        });
        (bytes, position, indices)
    }

    fn decode(mut cursor: GlbTriangleCursor, bytes: &[u8], page_width: usize) -> Result<Vec<[[f64; 3]; 3]>, &'static str> {
        let mut triangles = Vec::new();
        while let Some(range) = cursor.next_range() {
            let end = (range.start + page_width - range.start % page_width).min(range.end);
            let page = bytes.get(range.start..end).expect("range within the original source");
            let (read, triangle) = cursor.advance(range.start, page)?;
            assert_eq!(read, page.len());
            triangles.extend(triangle);
        }
        assert_eq!(triangles.len(), cursor.triangle_count());
        Ok(triangles)
    }

    #[test]
    fn original_glb_byte_pages_preserve_triangle_order_and_assembly_pose() {
        let law = fixture();
        for case in law["cases"].as_array().unwrap() {
            let (bytes, position, indices) = spans(&law, case);
            let node = &case["node"];
            let pose = &case["piece"];
            let node = compose(vector(&node["translation"]), [0.0, 0.0, 0.0, 1.0], vector(&node["scale"]));
            let placement = TrianglePlacement::new(node, vector(&pose["translation"]), vector(&pose["rotation"]), vector(&pose["scale"])).unwrap();
            let expected = case["faces"].as_array().unwrap();
            for width in law["pageWidths"].as_array().unwrap() {
                let mut cursor = GlbTriangleCursor::new(&position, indices.as_ref(), extent(case, "mode") as u32, placement).unwrap();
                let range = cursor.next_range().unwrap();
                assert_eq!(cursor.advance(range.start + 1, &[0]), Err("invalid-accessor-page"));
                assert_eq!(cursor.next_range(), Some(range));
                let triangles = decode(cursor, &bytes, width.as_u64().unwrap() as usize).unwrap();
                assert_eq!(triangles.len(), expected.len());
                for (actual, expected) in triangles.iter().flatten().zip(expected.iter().flat_map(|face| face.as_array().unwrap())) {
                    for (actual, expected) in actual.iter().zip(vector::<3>(expected)) {
                        assert!((actual - expected).abs() <= 1e-12, "{}", case["name"]);
                    }
                }
            }
        }
    }

    #[test]
    fn triangle_pages_refuse_malformed_counts_indices_and_coordinates() {
        let law = fixture();
        let placement = TrianglePlacement::new(super::super::IDENTITY, [0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]).unwrap();
        for case in law["rejections"].as_array().unwrap() {
            let (bytes, position, indices) = spans(&law, case);
            let result = GlbTriangleCursor::new(&position, indices.as_ref(), extent(case, "mode") as u32, placement)
                .and_then(|cursor| decode(cursor, &bytes, 7));
            assert_eq!(result.unwrap_err(), case["error"].as_str().unwrap());
        }
        let case = &law["cases"][1];
        let (mut bytes, position, indices) = spans(&law, case);
        bytes[position.offset..position.offset + 4].copy_from_slice(&f32::INFINITY.to_le_bytes());
        let cursor = GlbTriangleCursor::new(&position, indices.as_ref(), extent(case, "mode") as u32, placement).unwrap();
        assert_eq!(decode(cursor, &bytes, 1).unwrap_err(), "nonfinite-triangle-position");
    }
}
