//! 📇️ The io rows of `s.lowpoly.lowpoly@1/*`: the mesh hub both ways, and each direct file format that keeps more than the route through the hub
//! (glTF transforms, OBJ and PLY polygons, DWG which the hub does not register, the native JSON and text). STL, LAS and PNG go through the hub.

use crate::export::serializers::artifacts as export;
use crate::import::deserializers::artifacts as import;
use crate::scene::scene_object;
use semio_os_kernel::io::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolySnapshot, LowpolyTransform, LOWPOLY_DIALECT};
use semio_framework_3d::mesh::MeshAttributeSemantic;

const fn format(artifact_kind: &'static str, standard: &'static str) -> Dialect {
    Dialect { artifact_kind, standard: StandardId(standard), subset: SubsetId::ANY }
}

/// 🚫️ A typed refusal of an io hop.
pub fn refused(message: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.to_string()))
}

/// 📦️ The bytes of a payload, text or binary.
pub fn payload_bytes(payload: &IoPayload) -> &[u8] {
    match payload {
        IoPayload::Binary(bytes) => bytes,
        IoPayload::Text(text) => text.as_bytes(),
    }
}

/// 🩺️ One warning per kind of dropped information.
pub fn dropped(losses: &[(&'static str, &'static str)]) -> Vec<Diagnostic> {
    losses.iter().map(|&(code, message)| Diagnostic { severity: Severity::Warning, ..Diagnostic::error(code, TextSpan::at(1, 1), message) }).collect()
}

/// 🕳️ What a target may be unable to hold.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    Polygons,
    Transforms,
    PaintLayers,
    Paint,
    Uvs,
    Colors,
    Objects,
    Attributes,
    EmptyObjects,
}

/// 🔎️ Those of `unheld` that the document actually carries.
pub fn lowpoly_losses(snapshot: &LowpolySnapshot, unheld: &[Loss]) -> Vec<(&'static str, &'static str)> {
    let parts: Vec<_> = snapshot.objects.iter().map(|object| (object, scene_object(object).ok().flatten())).collect();
    let corners = || parts.iter().filter_map(|(_, part)| part.as_ref()).flat_map(|part| &part.faces);
    unheld
        .iter()
        .filter_map(|loss| {
            let (carried, code, message) = match loss {
                Loss::Polygons => (corners().any(|face| face.corners.len() > 3), "lowpoly.export.polygons", "polygons became triangles"),
                Loss::Transforms => (snapshot.objects.iter().any(|object| object.transform != LowpolyTransform::default()), "lowpoly.export.transforms", "object transforms were applied to the positions"),
                Loss::PaintLayers => (snapshot.objects.iter().any(|object| object.paint_layers.len() > 1), "lowpoly.export.paint-layers", "paint layers were composited"),
                Loss::Paint => (parts.iter().any(|(_, part)| part.as_ref().is_some_and(|part| part.texture.is_some())), "lowpoly.export.paint", "paint textures were dropped"),
                Loss::Uvs => (corners().any(|face| face.corners.iter().any(|corner| corner.uv.is_some())), "lowpoly.export.uvs", "texture coordinates were dropped"),
                Loss::Colors => (corners().any(|face| face.corners.iter().any(|corner| corner.color.is_some())), "lowpoly.export.colors", "vertex colours were dropped"),
                Loss::Objects => (!snapshot.objects.is_empty(), "lowpoly.export.objects", "object boundaries and names were dropped"),
                Loss::Attributes => (
                    snapshot.objects.iter().filter_map(|object| object.mesh_state.as_ref()).any(|state| {
                        !state.uv_seams.is_empty() || !state.materials.is_empty() || !state.textures.is_empty() || state.attributes.iter().any(|attribute| !matches!(attribute.semantic, MeshAttributeSemantic::Normal | MeshAttributeSemantic::Uv | MeshAttributeSemantic::Color))
                    }),
                    "lowpoly.export.attributes",
                    "seams, mesh materials and custom attributes were dropped",
                ),
                Loss::EmptyObjects => (parts.iter().any(|(_, part)| part.is_none()), "lowpoly.export.empty-objects", "objects without geometry were dropped"),
            };
            carried.then_some((code, message))
        })
        .collect()
}

macro_rules! export_route {
    ($name:ident, $into:expr, $fidelity:ident, $payload:expr, [$($loss:ident),*], $bytes:path) => {
        struct $name;
        impl Serializer<LowpolySnapshot> for $name {
            const INTO: Dialect = $into;
            const FIDELITY: IoFidelity = IoFidelity::$fidelity;
            async fn serialize(from: &LowpolySnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
                control.checkpoint().map_err(IoError::from_value_error)?;
                let value = $payload($bytes(from).map_err(refused)?)?;
                Ok(IoOutcome { value, diagnostics: dropped(&lowpoly_losses(from, &[$(Loss::$loss),*])) })
            }
        }
    };
}

macro_rules! import_route {
    ($name:ident, $from:expr, $fidelity:ident, [$($loss:expr),*], $read:path) => {
        struct $name;
        impl Deserializer<LowpolySnapshot> for $name {
            const FROM: Dialect = $from;
            const FIDELITY: IoFidelity = IoFidelity::$fidelity;
            async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<LowpolySnapshot> {
                control.checkpoint().map_err(IoError::from_value_error)?;
                let value = $read(payload_bytes(payload)).map_err(refused)?;
                Ok(IoOutcome { value, diagnostics: dropped(&[$($loss),*]) })
            }
        }
    };
}

fn binary(bytes: Vec<u8>) -> Result<IoPayload, IoError> {
    Ok(IoPayload::Binary(bytes))
}

fn text(bytes: Vec<u8>) -> Result<IoPayload, IoError> {
    String::from_utf8(bytes).map(IoPayload::Text).map_err(refused)
}

const GLTF: Dialect = format("s.stdio.gltf", "2.0");
const OBJ: Dialect = format("s.stdio.obj", "3.0");
const PLY: Dialect = format("s.stdio.ply", "1.0");
const DWG: Dialect = format("s.stdio.dwg", "ac1024");
const JSON: Dialect = format("s.stdio.json", "rfc8259");
const TXT: Dialect = format("s.stdio.txt", "utf-8");

export_route!(IntoGltf, GLTF, Lossy, binary, [Polygons, PaintLayers, Attributes, EmptyObjects], export::gltf::v2_0::any::serialize_bytes);
export_route!(IntoObj, OBJ, Lossy, text, [Transforms, Paint, Colors, PaintLayers, Attributes, EmptyObjects], export::obj::v3_0::any::serialize_bytes);
export_route!(IntoPly, PLY, Lossy, binary, [Objects, Transforms, Paint, PaintLayers, Attributes, EmptyObjects], export::ply::v1_0::any::serialize_bytes);
export_route!(IntoDwg, DWG, Lossy, binary, [Objects, Transforms, Polygons, Paint, Uvs, Colors, Attributes, EmptyObjects], export::dwg::v_ac1024::any::serialize_bytes);
export_route!(IntoJson, JSON, Exact, text, [], export::json::v_rfc8259::any::serialize_bytes);
export_route!(IntoTxt, TXT, Exact, text, [], export::txt::v_utf_8::any::serialize_bytes);

import_route!(FromGltf, GLTF, Lossy, [("lowpoly.import.gltf", "cameras, lights, skins, animations and material channels besides the base colour are not read")], import::gltf::v2_0::any::deserialize_bytes);
import_route!(FromObj, OBJ, Lossy, [("lowpoly.import.obj", "lines, curves and material libraries of a lone OBJ file are not read")], import::obj::v3_0::any::deserialize_bytes);
import_route!(FromPly, PLY, Lossy, [("lowpoly.import.ply", "elements besides vertices and faces, and texture files of a lone PLY file, are not read")], import::ply::v1_0::any::deserialize_bytes);
import_route!(FromDwg, DWG, Lossy, [("lowpoly.import.dwg", "entities besides polyface meshes, layers and styles are not read")], import::dwg::v_ac1024::any::deserialize_bytes);
import_route!(FromJson, JSON, Exact, [], import::json::v_rfc8259::any::deserialize_bytes);
import_route!(FromTxt, TXT, Exact, [], import::txt::v_utf_8::any::deserialize_bytes);

/// 📇️ Every io row of the lowpoly subset.
pub fn entries() -> &'static [IoEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<IoEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| {
        macro_rules! into {
            ($route:ty) => {
                serializer_entry::<LowpolySnapshot, $route>(LOWPOLY_DIALECT)
            };
        }
        macro_rules! from {
            ($route:ty) => {
                deserializer_entry::<LowpolySnapshot, $route>(LOWPOLY_DIALECT)
            };
        }
        vec![
            into!(export::semio::v1::mesh::LowpolyIntoMesh),
            from!(import::semio::v1::mesh::MeshIntoLowpoly),
            into!(IntoGltf),
            from!(FromGltf),
            into!(IntoObj),
            from!(FromObj),
            into!(IntoPly),
            from!(FromPly),
            into!(IntoDwg),
            from!(FromDwg),
            into!(IntoJson),
            from!(FromJson),
            into!(IntoTxt),
            from!(FromTxt),
        ]
    })
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️routes/🦀️.rs"]
mod tests;
