//! 🧊️ Exact axis-aligned box meshes for the norm artifacts that carry product geometry; anything that would need rounding is named, never emitted.

use crate::refusal;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_os_kernel::io::io_mechanism::IoRunControl;
use semio_os_kernel::io_schema::{IoError, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};

/// 🔺️ The semio mesh hub.
pub const MESH: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

const TRIANGLES: [u32; 36] = [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7];

/// 🔺️ One exported mesh of the hub.
pub type Mesh = SemioMesh;

/// ➕️ `left + right` when the sum is exact, else nothing.
pub fn exact_sum(left: f64, right: f64) -> Option<f64> {
    let sum = left + right;
    let other = sum - left;
    (sum.is_finite() && (left - (sum - other)) + (right - other) == 0.0).then_some(sum)
}

/// ✖️ `left * right` when the product is exact, else nothing.
pub fn exact_product(left: f64, right: f64) -> Option<f64> {
    let product = left * right;
    (product.is_finite() && left.mul_add(right, -product) == 0.0 && (product != 0.0 || left == 0.0 || right == 0.0)).then_some(product)
}

/// 📦️ The closed, outward wound box from `min` to `max` in metres.
pub fn cuboid(id: impl Into<String>, min: [f64; 3], max: [f64; 3]) -> SemioMesh {
    let positions = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]
        .map(|corner| {
            let at = |axis: usize| if corner[axis] == 0 { min[axis] } else { max[axis] };
            SemioPoint3 { x: at(0), y: at(1), z: at(2) }
        })
        .to_vec();
    let id = id.into();
    SemioMesh { id: id.clone(), primitives: vec![SemioPrimitive { id: format!("{id}-box"), topology: SemioTopology::Triangles, positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices: TRIANGLES.to_vec(), material_id: None }] }
}

/// ⚠️ A named loss of the mesh export.
pub fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic { severity: Severity::Warning, ..Diagnostic::error(code, TextSpan::at(1, 1), message) }
}

/// 📤️ The mesh hub payload of `meshes`; refuses when nothing could be carried exactly.
pub fn payload(meshes: Vec<SemioMesh>, losses: Vec<Diagnostic>, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
    control.checkpoint().map_err(IoError::from_value_error)?;
    if meshes.is_empty() {
        return Err(refusal(std::iter::once("no geometry can be carried exactly").chain(losses.iter().map(|loss| loss.message.as_str())).collect::<Vec<_>>().join("; ")));
    }
    let snapshot = SemioMeshSnapshot { meshes, ..SemioMeshSnapshot::default() };
    let bytes = pack::snapshot::ArtifactPack::encode_pack_with(&snapshot, &Default::default()).map_err(|error| refusal(error.to_string()))?;
    Ok(IoOutcome { value: IoPayload::Binary(bytes), diagnostics: losses })
}
