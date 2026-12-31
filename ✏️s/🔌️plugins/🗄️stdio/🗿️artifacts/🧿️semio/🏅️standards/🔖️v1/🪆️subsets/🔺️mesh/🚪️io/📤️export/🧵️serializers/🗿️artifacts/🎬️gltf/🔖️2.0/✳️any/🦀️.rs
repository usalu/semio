//! 📤️ Serialize `s.stdio.semio/v1/mesh` into `s.stdio.gltf/2.0/*` — mirror image of the sibling
//! deserializer leaf. Builds one packed little-endian buffer + tightly-packed accessors/
//! bufferViews per attribute (no interleaving — simplest correct layout; every accessor gets its
//! own bufferView), leaning on the gltf artifact's own `engine::encode_data_uri` for texture bytes
//! and on `ArtifactPack`/`serialize_gltf_document` (called downstream by the generic
//! `serializer_entry_of` erasure, not here) to embed the geometry buffer as a `data:` uri on
//! actual JSON emission (buffers left with `uri: None` here, per that function's own contract).
//!
//! 🎨️ All five owned material texture IDs resolve to emitted glTF textures and image payloads.
//! Sampler settings, alternate UV sets, normal scale, occlusion strength and scene hierarchy
//! remain outside the owned Semio mesh material contract.

use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMeshSnapshot, SemioTopology};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::encode_data_uri;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfAccessorType;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfComponentType;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfAccessor;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfAlphaMode;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfBuffer;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfBufferView;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfImage;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfMaterial;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfMesh;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfNode;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfPbrMetallicRoughness;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfPrimitive;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfScene;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSourceForm;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfTexture;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfTextureInfo;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfNormalTextureInfo;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfOcclusionTextureInfo;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::STDIO_GLTF_DOCUMENT_SCHEMA;
use std::collections::HashMap;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.gltf", standard: StandardId("2.0"), subset: SubsetId::ANY };

//#region 🔖️Topology
/// 🔺️ `SemioTopology` -> gltf `primitive.mode` (§5.19.4) -- total (every semio variant has a real
/// gltf mode; the partial direction is the deserializer's `LINE_LOOP` gap, not this one).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn topology_to_gltf_mode(topology: SemioTopology) -> u64 {
    match topology {
        SemioTopology::Points => 0,
        SemioTopology::Lines => 1,
        SemioTopology::LineStrip => 3,
        SemioTopology::Triangles => 4,
        SemioTopology::TriangleStrip => 5,
        SemioTopology::TriangleFan => 6,
    }
}
//#endregion 🔖️Topology

//#region 🔖️AccessorBuilder
/// 🏗️ Appends `values` (already flattened row-major) as `component_type`-encoded little-endian
/// bytes to `buf`, registers one tightly-packed `bufferView` + `accessor` for them, and returns
/// the new accessor's index. Only `Float`/`UnsignedInt` are exercised by this codec (positions/
/// normals/uvs/colors as Float, indices as UnsignedInt).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn push_accessor(buf: &mut Vec<u8>, buffer_views: &mut Vec<GltfBufferView>, accessors: &mut Vec<GltfAccessor>, component_type: GltfComponentType, accessor_type: GltfAccessorType, values: &[f64], count: usize) -> usize {
    let byte_offset = buf.len();
    for &v in values {
        match component_type {
            GltfComponentType::Float => buf.extend_from_slice(&(v as f32).to_le_bytes()),
            GltfComponentType::UnsignedInt => buf.extend_from_slice(&(v as u32).to_le_bytes()),
            other => unreachable!("push_accessor: mesh<->gltf codec only emits Float/UnsignedInt, got {other:?}"),
        }
    }
    let byte_length = buf.len() - byte_offset;
    let bv_idx = buffer_views.len();
    buffer_views.push(GltfBufferView { buffer: 0, byte_offset, byte_length, byte_stride: None, target: None, name: None, extensions: None, extras: None });
    let acc_idx = accessors.len();
    accessors.push(GltfAccessor { buffer_view: Some(bv_idx), byte_offset: 0, component_type, normalized: false, count, kind: accessor_type, max: None, min: None, sparse: None, name: None, extensions: None, extras: None });
    acc_idx
}
//#endregion 🔖️AccessorBuilder

pub struct SemioMeshToGltf;

impl ArtifactSerializer for SemioMeshToGltf {
    type From = SemioMeshSnapshot;
    type Into = GltfSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::serialize(from).await?);
        let primitives: Vec<_> = from.meshes.iter().flat_map(|mesh| &mesh.primitives).collect();
        out = dropped(out, "semio.mesh-gltf.precision", primitives.iter().flat_map(|primitive| &primitive.positions).filter(|p| [p.x, p.y, p.z].iter().any(|v| f64::from(*v as f32) != *v)).count(), "points were rounded to single precision.", "Punkte wurden auf einfache Genauigkeit gerundet.");
        Ok(out)
    }

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Self::serialize_with_image_mode(from, None)
    }
}

impl SemioMeshToGltf {
    /// 📦️ Builds GLB-ready geometry and byte images within a caller-supplied binary-buffer limit.
    pub fn serialize_with_embedded_images(from: &SemioMeshSnapshot, maximum_buffer_bytes: usize) -> Result<GltfSnapshot, store::PackError> {
        Self::serialize_with_image_mode(from, Some(maximum_buffer_bytes))
    }

    fn serialize_with_image_mode(from: &SemioMeshSnapshot, maximum_buffer_bytes: Option<usize>) -> Result<GltfSnapshot, store::PackError> {
        if let Some(maximum) = maximum_buffer_bytes {
            let too_large = || store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshToGltf: binary buffer exceeds its limit"));
            let mut size = 0usize;
            for primitive in from.meshes.iter().flat_map(|mesh| &mesh.primitives) {
                for (count, width) in [(primitive.positions.len(), 12usize), (primitive.normals.len(), 12), (primitive.uvs.len(), 8), (primitive.colors.len(), 16), (primitive.indices.len(), 4)] {
                    size = size.checked_add(count.checked_mul(width).ok_or_else(too_large)?).ok_or_else(too_large)?;
                }
            }
            for texture in &from.textures {
                if texture.bytes.is_empty() { return Err(too_large()); }
                size = size.checked_add((4 - size % 4) % 4).and_then(|n| n.checked_add(texture.bytes.len())).ok_or_else(too_large)?;
            }
            if size > maximum { return Err(too_large()); }
        }
        let mut buf: Vec<u8> = Vec::new();
        let mut buffer_views: Vec<GltfBufferView> = Vec::new();
        let mut accessors: Vec<GltfAccessor> = Vec::new();

        let material_index_of: HashMap<&str, usize> = from.materials.iter().enumerate().map(|(i, m)| (m.id.as_str(), i)).collect();

        let mut gltf_meshes = Vec::with_capacity(from.meshes.len());
        for mesh in &from.meshes {
            let mut gprims = Vec::with_capacity(mesh.primitives.len());
            for prim in &mesh.primitives {
                if prim.positions.is_empty() {
                    return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToGltf: primitive {:?} has no positions; gltf POSITION is mandatory", prim.id))));
                }
                if !prim.normals.is_empty() && prim.normals.len() != prim.positions.len() {
                    return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToGltf: primitive {:?} normals length {} != positions length {}", prim.id, prim.normals.len(), prim.positions.len()))));
                }
                if !prim.uvs.is_empty() && prim.uvs.len() != prim.positions.len() {
                    return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToGltf: primitive {:?} uvs length {} != positions length {}", prim.id, prim.uvs.len(), prim.positions.len()))));
                }
                if !prim.colors.is_empty() && prim.colors.len() != prim.positions.len() {
                    return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToGltf: primitive {:?} colors length {} != positions length {}", prim.id, prim.colors.len(), prim.positions.len()))));
                }

                let mut attributes = Vec::new();
                let pos_values: Vec<f64> = prim.positions.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
                let pos_idx = push_accessor(&mut buf, &mut buffer_views, &mut accessors, GltfComponentType::Float, GltfAccessorType::Vec3, &pos_values, prim.positions.len());
                let stored = |axis: usize| pos_values.iter().skip(axis).step_by(3).map(|v| f64::from(*v as f32));
                accessors[pos_idx].min = Some((0..3).map(|axis| stored(axis).fold(f64::INFINITY, f64::min)).collect());
                accessors[pos_idx].max = Some((0..3).map(|axis| stored(axis).fold(f64::NEG_INFINITY, f64::max)).collect());
                attributes.push(("POSITION".to_string(), pos_idx));

                if !prim.normals.is_empty() {
                    let v: Vec<f64> = prim.normals.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
                    let idx = push_accessor(&mut buf, &mut buffer_views, &mut accessors, GltfComponentType::Float, GltfAccessorType::Vec3, &v, prim.normals.len());
                    attributes.push(("NORMAL".to_string(), idx));
                }
                if !prim.uvs.is_empty() {
                    let v: Vec<f64> = prim.uvs.iter().flat_map(|p| [p.u, p.v]).collect();
                    let idx = push_accessor(&mut buf, &mut buffer_views, &mut accessors, GltfComponentType::Float, GltfAccessorType::Vec2, &v, prim.uvs.len());
                    attributes.push(("TEXCOORD_0".to_string(), idx));
                }
                if !prim.colors.is_empty() {
                    let v: Vec<f64> = prim.colors.iter().flat_map(|c| [c.r as f64, c.g as f64, c.b as f64, c.a as f64]).collect();
                    let idx = push_accessor(&mut buf, &mut buffer_views, &mut accessors, GltfComponentType::Float, GltfAccessorType::Vec4, &v, prim.colors.len());
                    attributes.push(("COLOR_0".to_string(), idx));
                }

                let indices = if !prim.indices.is_empty() {
                    let v: Vec<f64> = prim.indices.iter().map(|&i| i as f64).collect();
                    Some(push_accessor(&mut buf, &mut buffer_views, &mut accessors, GltfComponentType::UnsignedInt, GltfAccessorType::Scalar, &v, prim.indices.len()))
                } else {
                    None
                };

                let material = match &prim.material_id {
                    Some(id) => {
                        let idx = material_index_of.get(id.as_str()).copied().ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToGltf: primitive {:?} references unknown material {id:?}", prim.id))))?;
                        Some(idx)
                    }
                    None => None,
                };

                gprims.push(GltfPrimitive { attributes, indices, material, mode: Some(topology_to_gltf_mode(prim.topology)), targets: Vec::new(), extensions: None, extras: None });
            }
            gltf_meshes.push(GltfMesh { primitives: gprims, weights: Vec::new(), name: Some(mesh.id.clone()), extensions: None, extras: None });
        }

        let mut texture_indices = HashMap::new();
        for (index, texture) in from.textures.iter().enumerate() {
            if texture_indices.insert(texture.id.as_str(), index).is_some() { return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshToGltf: duplicate texture ID"))); }
        }
        let texture_index = |id: &Option<String>| -> Result<Option<usize>, store::PackError> {
            id.as_deref().map(|id| texture_indices.get(id).copied().ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToGltf: unknown material texture {id:?}"))))).transpose()
        };
        let gltf_materials: Vec<GltfMaterial> = from
            .materials
            .iter()
            .map(|m| Ok(GltfMaterial {
                name: Some(m.id.clone()),
                pbr_metallic_roughness: Some(GltfPbrMetallicRoughness {
                    base_color_factor: [m.base_color.r as f64, m.base_color.g as f64, m.base_color.b as f64, m.base_color.a as f64],
                    base_color_texture: texture_index(&m.base_color_texture)?.map(|index| GltfTextureInfo { index, tex_coord: 0, extensions: None, extras: None }),
                    metallic_factor: m.metallic as f64,
                    roughness_factor: m.roughness as f64,
                    metallic_roughness_texture: texture_index(&m.metallic_roughness_texture)?.map(|index| GltfTextureInfo { index, tex_coord: 0, extensions: None, extras: None }),
                    extensions: None,
                    extras: None,
                }),
                normal_texture: texture_index(&m.normal_texture)?.map(|index| GltfNormalTextureInfo { index, tex_coord: 0, scale: 1.0, extensions: None, extras: None }),
                occlusion_texture: texture_index(&m.occlusion_texture)?.map(|index| GltfOcclusionTextureInfo { index, tex_coord: 0, strength: 1.0, extensions: None, extras: None }),
                emissive_texture: texture_index(&m.emissive_texture)?.map(|index| GltfTextureInfo { index, tex_coord: 0, extensions: None, extras: None }),
                emissive_factor: [0.0, 0.0, 0.0],
                alpha_mode: GltfAlphaMode::Opaque,
                alpha_cutoff: 0.5,
                double_sided: false,
                extensions: None,
                extras: None,
            }))
            .collect::<Result<_, store::PackError>>()?;

        let mut gltf_images = Vec::with_capacity(from.textures.len());
        let mut gltf_textures = Vec::with_capacity(from.textures.len());
        for tex in &from.textures {
            let mime = if tex.mime.is_empty() { "application/octet-stream".to_string() } else { tex.mime.clone() };
            let img_idx = gltf_images.len();
            let (uri, buffer_view) = if maximum_buffer_bytes.is_some() {
                buf.resize(buf.len() + (4 - buf.len() % 4) % 4, 0);
                let offset = buf.len();
                buf.extend_from_slice(&tex.bytes);
                let view = buffer_views.len();
                buffer_views.push(GltfBufferView { buffer: 0, byte_offset: offset, byte_length: tex.bytes.len(), byte_stride: None, target: None, name: None, extensions: None, extras: None });
                (None, Some(view))
            } else {
                (Some(encode_data_uri(&mime, &tex.bytes)), None)
            };
            gltf_images.push(GltfImage { uri, mime_type: Some(tex.mime.clone()), buffer_view, name: Some(tex.id.clone()), extensions: None, extras: None });
            gltf_textures.push(GltfTexture { sampler: None, source: Some(img_idx), name: Some(tex.id.clone()), extensions: None, extras: None });
        }

        let nodes: Vec<GltfNode> = from.meshes.iter().enumerate().map(|(index, mesh)| GltfNode { mesh: Some(index), name: Some(mesh.id.clone()), ..GltfNode::default() }).collect();
        let scenes = if nodes.is_empty() { Vec::new() } else { vec![GltfScene { nodes: (0..nodes.len()).collect(), ..GltfScene::default() }] };
        let scene = (!scenes.is_empty()).then_some(0);
        let mut document = GltfDocument { meshes: gltf_meshes, materials: gltf_materials, images: gltf_images, textures: gltf_textures, accessors, buffer_views, nodes, scenes, scene, ..GltfDocument::default() };
        let buffers = if buf.is_empty() {
            Vec::new()
        } else {
            document.buffers.push(GltfBuffer { byte_length: buf.len(), uri: None, name: None, extensions: None, extras: None });
            vec![buf]
        };

        Ok(GltfSnapshot { schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(), document, buffers, source_form: GltfSourceForm::Json, omitted_opaque_glb_chunks: false })
    }
}

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
