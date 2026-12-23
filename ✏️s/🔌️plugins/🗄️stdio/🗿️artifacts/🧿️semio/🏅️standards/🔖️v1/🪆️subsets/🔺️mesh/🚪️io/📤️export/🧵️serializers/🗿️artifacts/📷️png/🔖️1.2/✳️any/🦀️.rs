//! 📤️ `s.stdio.semio/v1/mesh` → `png` (1.2) — a shaded isometric view of the mesh.
//!
//! The view is an orthographic projection along `(-1, -1, -1)` with `+z` as screen-up (the CAD/GIS
//! convention), fitted into a [`MESH_VIEW_EDGE`]-pixel square with a margin, on a white ground.
//! Triangles (`Triangles`, `TriangleStrip`, `TriangleFan`, indexed or not) are painted far to near
//! (painter's algorithm) with two-sided Lambert shading of their colour: the mean of their vertex
//! colours when every vertex has one, else their material's base colour, else a neutral grey.
//! `Lines`/`LineStrip` primitives are drawn as one-pixel dark strokes. The projected scene is a real
//! `s.stdio.semio/v1/drawing` ([`mesh_view_drawing`]), painted by that subset's own rasterizer.
//!
//! 🔖 Documented lossiness (`IoFidelity::Lossy`, a picture of the mesh, not the mesh): one fixed
//! view; `Points` primitives, textures, normals and UVs are not drawn; intersecting triangles are
//! ordered by centroid depth, not split.

use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_drawing_png_export::SemioDrawingToPng;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use crate::serializers::artifacts::semio::v1::drawing::mesh_view_drawing;
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_png::PngSnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };

//#region 🔖️Serializer
pub struct SemioMeshToPng;

impl ArtifactSerializer for SemioMeshToPng {
    type From = SemioMeshSnapshot;
    type Into = PngSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::serialize(from).await?);
        out = dropped(out, "semio.mesh-png.picture", from.meshes.iter().map(|mesh| mesh.primitives.len()).sum(), "primitives became one fixed view; the geometry cannot be read back from the picture.", "Primitive wurden zu einer festen Ansicht; die Geometrie lässt sich aus dem Bild nicht zurücklesen.");
        Ok(out)
    }

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        SemioDrawingToPng::serialize(&mesh_view_drawing(from).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))?).await
    }
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
