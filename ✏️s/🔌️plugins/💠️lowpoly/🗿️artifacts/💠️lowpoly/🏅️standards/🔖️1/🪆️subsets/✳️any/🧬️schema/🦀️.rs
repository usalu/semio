//! 🧬️ Lowpoly artifact schema — every field of the artifact with its state class.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

#[path = "🎨️texture/🦀️.rs"]
pub mod paint_texture;
use paint_texture::{PaintTextureError,validate_compute_pixels};

//#region 🧩️Modules
#[path = "🕸️mesh/🦀️.rs"]
pub mod managed_mesh;
#[path = "⚠️faults/🦀️.rs"]
pub mod faults;
#[path = "🧭️axes/🦀️.rs"]
pub mod axes;
#[path = "."]
pub mod snapshot {
    #[path = "📸️snapshot/🦀️.rs"]
    mod component;
    pub use component::*;
}
#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod component {
                        #[path = "../🚪️io/💾️binary/🦀️.rs"]
                        pub mod binary;
                        #[path = "../🚪️io/📝️text/🦀️.rs"]
                        pub mod text;
                        #[path = "../🚪️io/🪶️sqlite/🦀️.rs"]
                        pub mod sqlite;
                    }
                    pub use component::*;
                }
            }
        }
    }
}
//#endregion 🧩️Modules

use framework_schema::ArtifactSchema;
use semio_plugin::MeshData;
use semio_framework_3d::mesh::HalfedgeMesh;

//#region 🔖️Artifact
/// 🧬️ lowpoly document artifact state.
#[derive(Clone, Debug, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.lowpoly.lowpoly")]
pub struct LowpolyArtifact {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    pub objects: Vec<LowpolyObject>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<crate::snapshot::LowpolyGroup>,
}
//#endregion 🔖️Artifact

//#region 🔖️Conversions
impl Default for LowpolyArtifact {
    fn default() -> Self {
        Self { schema: crate::snapshot::LOWPOLY_DOCUMENT_SCHEMA.into(), objects: Vec::new(), groups: Vec::new() }
    }
}

impl LowpolyArtifact {
    /// 📸️ Persisted subset.
    pub fn to_snapshot(&self) -> crate::snapshot::LowpolySnapshot {
        crate::snapshot::LowpolySnapshot { schema: self.schema.clone(), objects: self.objects.clone(), groups: self.groups.clone() }
    }

    /// 🧬️ Builds the document artifact from its snapshot.
    pub fn from_snapshot(snapshot: crate::snapshot::LowpolySnapshot) -> Self {
        Self { schema: snapshot.schema, objects: snapshot.objects, groups: snapshot.groups }
    }

    /// 🔄 Writes persistent fields from a snapshot into this artifact.
    pub fn set_snapshot(&mut self, snapshot: crate::snapshot::LowpolySnapshot) {
        self.schema = snapshot.schema;
        self.objects = snapshot.objects;
        self.groups = snapshot.groups;
    }
}
//#endregion 🔖️Conversions

//#region 🔖️Descriptor

//#endregion 🔖️Descriptor

//#region 🔖️DocumentHelpers
pub const LOWPOLY_DEFAULT_EXAMPLE_ID: &str = "hexagonal-cut-concrete-forest-left";

pub const LOWPOLY_DEFAULT_EXAMPLE_LABEL: &str = "Hexagonal Cut Concrete Forest Left";

/// 🔧️ Shared by the app's compute session and the `edit-paint-layer`/`insert-paint-layer` mutation
/// leaves — a mutable lookup of an object by id within a projection. Relocated from `⚙️engine`.
pub fn object_mut<'a>(projection: &'a mut crate::snapshot::LowpolySnapshot, object_id: &str) -> Option<&'a mut LowpolyObject> {
    projection.objects.iter_mut().find(|object| object.id == object_id)
}

/// 🔧️ Shared by the app's compute session and `edit-paint-layer`'s `↩️inverse` leaf (which reads the
/// currently-stored bytes at each run's offset to compute the undo runs). Relocated from `⚙️engine`.
pub fn layer_pixels_at<'a>(projection: &'a crate::snapshot::LowpolySnapshot, object_id: &str, layer_index: usize) -> Option<&'a [u8]> {
    projection.objects.iter().find(|object| object.id == object_id).and_then(|object| object.paint_layers.get(layer_index)).map(|layer| layer.pixels.as_slice())
}

/// 🔎 Returns whether `s.lowpoly.lowpoly` is present in the process-local schema registry. Relocated
/// from `⚙️engine` alongside `default_snapshot` (same rule; mirrors `s.space.home`'s identical move).
pub fn artifact_schema_registered() -> bool {
    ::semio_framework_schema_registry::artifact_schema_descriptor_registered("s.lowpoly.lowpoly")
}
//#endregion 🔖️DocumentHelpers

//#region 🔖️MediaConversion
/// 🧵️ Builds a `MeshData` transfer payload from a raw tessellation-transfer `DslValue` (as
/// produced by the app's `LowpolyDocument::tessellate_transfer_json`), attaching a composited paint
/// texture when one is supplied. Shared by the app's live 3D scene builder and media export. Relocated
/// from `⚙️engine/🧵️media` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES): a pure
/// `Value` → `MeshData` conversion, not engine behaviour. Every field read routes through
/// `semio_framework_value::FromValue` directly — no `serde_json` bridge anywhere in this call chain.
pub fn mesh_data_from_transfer(transfer: &semio_framework_value::DslValue, paint_texture: Option<String>) -> MeshData {
    let read_f32 = |key: &str| -> Vec<f32> { transfer.get(key).and_then(|value| semio_framework_value::FromValue::from_value(value.clone()).ok()).unwrap_or_default() };
    let read_u32 = |key: &str| -> Vec<u32> { transfer.get(key).and_then(|value| semio_framework_value::FromValue::from_value(value.clone()).ok()).unwrap_or_default() };
    let read_u8 = |key: &str| -> Vec<u8> { transfer.get(key).and_then(|value| semio_framework_value::FromValue::from_value(value.clone()).ok()).unwrap_or_default() };
    MeshData {
        positions: read_f32("positions"),
        normals: read_f32("normals"),
        indices: read_u32("indices"),
        uvs: read_f32("uvs"),
        face_ids: read_u32("faceIds"),
        vertex_ids: read_u32("vertexIds"),
        edge_positions: read_f32("edgePositions"),
        edge_ids: read_u32("edgeIds"),
        edge_uvs: read_f32("edgeUvs"),
        edge_is_seam: read_u8("edgeIsSeam"),
        paint_texture_base64: paint_texture,
        ..MeshData::default()
    }
}

/// 🧱️ Builds a typed managed mesh document directly from a decoded triangle mesh.
pub fn lowpoly_snapshot_from_mesh(mesh: &MeshData) -> Result<crate::snapshot::LowpolySnapshot, String> {
    let halfedge = HalfedgeMesh::from_indexed_triangles(&mesh.positions, &mesh.indices).map_err(|error| format!("{error:?}"))?;
    let state = crate::managed_mesh::LowpolyMeshState::from_mesh(halfedge);
    let child = crate::snapshot::managed_mesh_child_handle("obj-1", &state);
    Ok(crate::snapshot::LowpolySnapshot { schema: crate::snapshot::LOWPOLY_DOCUMENT_SCHEMA.into(), objects: vec![LowpolyObject {
        texture_size: None,
        id: "obj-1".into(), name: "Imported Mesh".into(), transform: crate::snapshot::LowpolyTransform::default(), smooth_shading: false,
        mesh: Some(child), paint_layers: vec![LowpolyPaintLayer::new("Base")], mesh_content: String::new(), mesh_state: Some(state),
    }], groups: Vec::new() })
}

/// 🧬️ Projects a mesh document into its intrinsic value contract.
pub fn mesh_document_value(mesh: &MeshData) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::object([("schema".to_string(), semio_framework_value::DslValue::String("mesh.document".to_string())), ("mesh".to_string(), semio_framework_value::ToValue::to_value(mesh))])
}

/// 🧩️ Binds a nonempty triangle mesh from the intrinsic document value.
pub fn mesh_from_document_value(document: &semio_framework_value::DslValue) -> Result<MeshData, String> {
    let value = document.get("mesh").ok_or_else(|| "mesh document requires its typed mesh field".to_string())?;
    let mesh: MeshData = semio_framework_value::FromValue::from_value(value.clone()).map_err(|error| error.to_string())?;
    if mesh.positions.is_empty() || mesh.indices.is_empty() { return Err("mesh document requires nonempty positions and indices".into()); }
    Ok(mesh)
}
//#endregion 🔖️MediaConversion

//#region 🔖️PixelCompute
/// 🎨️ An object's paint stack composited by the one compositor ([`paint_texture::composite_paint_rect`]).
pub fn composite_layer_pixels(layers: &[LowpolyPaintLayer], size: usize) -> Result<Vec<u8>,PaintTextureError> {
    for layer in layers { if !layer.pixels.is_empty() && layer.pixels.len() != size * size * 4 { return Err(PaintTextureError { actual_bytes: layer.pixels.len() }); } }
    let sheets: Vec<paint_texture::PaintSheet<'_>> = layers.iter().filter(|layer| layer.visible).map(|layer| paint_texture::PaintSheet { pixels: &layer.pixels, opacity: layer.opacity, blend: paint_texture::PaintBlend::from_id(&layer.blend_mode) }).collect();
    let mut out = vec![0u8; size * size * 4];
    paint_texture::composite_paint_rect(&sheets, size, paint_texture::PaintRect { x: 0, y: 0, width: size, height: size }, &mut out);
    Ok(out)
}

/// 🖌️ One dab of the brush (or eraser) into a canonical layer buffer in place.
#[allow(clippy::too_many_arguments, reason = "one brush stamp per call site; a params struct would only move the same 8 fields around for this single leaf fn")]
pub fn stamp_brush(pixels: &mut [u8], u: f32, v: f32, radius: f32, color: [u8; 4], hardness: f32, opacity: f32, eraser: bool) -> Result<(),PaintTextureError> {
    let size = validate_compute_pixels(pixels)?;
    paint_texture::paint_brush_stroke(pixels, size, &paint_texture::BrushStroke { color: [color[0], color[1], color[2]], radius, hardness, opacity, spacing: 1.0, square: false, eraser, points: &[[u, v]], chart: None });
    Ok(())
}

/// 🪣️ Flood-fills the contiguous region of exactly the colour under `(u, v)`.
pub fn flood_fill(pixels: &mut [u8], u: f32, v: f32, color: [u8; 4]) -> Result<(),PaintTextureError> {
    let size = validate_compute_pixels(pixels)?;
    let (x, y) = paint_texture::paint_pixel(size, u, v);
    paint_texture::flood_paint_region(pixels, size, (x as usize, y as usize), color, 0, None);
    Ok(())
}

/// 💧️ Reads one RGBA sample from a composited buffer at UV. Relocated from `⚙️engine/🎨️paint`.
pub fn sample_pixel_from(composite: &[u8], u: f32, v: f32) -> Result<[u8;4],PaintTextureError> {
    let size = validate_compute_pixels(composite)?;
    let x = ((u.clamp(0.0, 1.0) * (size as f32 - 1.0)).round() as usize).min(size - 1);
    let y = (((1.0 - v.clamp(0.0, 1.0)) * (size as f32 - 1.0)).round() as usize).min(size - 1);
    let offset = (y * size + x) * 4;
    Ok([composite[offset], composite[offset + 1], composite[offset + 2], composite[offset + 3]])
}

/// 🧮️ The `(offset, bytes)` runs of whole RGBA pixels that turn `before` into `after`.
pub fn pixel_runs_from_diff(before: &[u8], after: &[u8]) -> Vec<(u32, Vec<u8>)> {
    let mut runs = Vec::new();
    let pixels = before.len().min(after.len()) / 4;
    let changed = |pixel: usize| before[pixel * 4..pixel * 4 + 4] != after[pixel * 4..pixel * 4 + 4];
    let mut pixel = 0;
    while pixel < pixels {
        if !changed(pixel) {
            pixel += 1;
            continue;
        }
        let start = pixel;
        while pixel < pixels && changed(pixel) {
            pixel += 1;
        }
        runs.push(((start * 4) as u32, after[start * 4..pixel * 4].to_vec()));
    }
    runs
}
//#endregion 🔖️PixelCompute

//#region 🏗️DerivedConstruction

//#endregion 🏗️DerivedConstruction

//#region 🧐️DerivedAnalysis

//#endregion 🧐️DerivedAnalysis

//#region 🧬️DerivedArtifactFacets

//#endregion 🧬️DerivedArtifactFacets

//#region 🧪️Tests
//#endregion 🧪️Tests


//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use crate::snapshot::LowpolyGroup;
pub use crate::snapshot::LowpolyObject;
pub use crate::snapshot::LowpolyPaintLayer;
pub use crate::snapshot::LowpolySelection;
//#endregion 🔁️Re-exports

/// 🩸 Contiguous RGBA octets shared by mutations and sparse deltas.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct PixelRun {
    pub offset: u32,
    #[value(with = "semio_framework_value::bytes")]
    pub bytes: Vec<u8>,
}
#[path = "📇️leaves/🦀️.rs"]
pub mod leaves;
pub use leaves::artifact_leaves;
