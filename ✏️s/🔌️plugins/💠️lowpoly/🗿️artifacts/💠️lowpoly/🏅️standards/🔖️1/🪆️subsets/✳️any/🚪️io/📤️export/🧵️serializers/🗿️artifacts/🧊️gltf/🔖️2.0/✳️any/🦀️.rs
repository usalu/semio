//! 🔺️ lowpoly -> gltf
//!
//! glTF 2.0 binary: one node and mesh per object with its own transform (or baked), positions, normals, `TEXCOORD_0`, vertex colours, and the composited paint as
//! the base colour texture of the object's material.
//!
//! 🔖 `IoFidelity::Lossy`: n-gons become triangles; paint layers arrive composited.
use crate::scene::{export_objects, text_error, triangles_of, ExportOptions, SceneError, SceneObject};
use semio_s_artifact_lowpoly_lowpoly_model::axes::euler_degrees_to_quaternion;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{
    GltfAccessor, GltfAccessorType, GltfAlphaMode, GltfAsset, GltfBuffer, GltfBufferView, GltfComponentType, GltfDocument, GltfImage, GltfMaterial, GltfMesh, GltfNode, GltfPbrMetallicRoughness, GltfPrimitive, GltfSampler, GltfScene, GltfSnapshot, GltfSourceForm,
    GltfTexture, GltfTextureInfo,
};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::STDIO_GLTF_DOCUMENT_SCHEMA;

#[derive(Default)]
struct Builder {
    bin: Vec<u8>,
    document: GltfDocument,
}

impl Builder {
    fn view(&mut self, bytes: &[u8], target: Option<u64>) -> usize {
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        self.document.buffer_views.push(GltfBufferView { buffer: 0, byte_offset: self.bin.len(), byte_length: bytes.len(), byte_stride: None, target, name: None, extensions: None, extras: None });
        self.bin.extend_from_slice(bytes);
        self.document.buffer_views.len() - 1
    }

    fn accessor(&mut self, view: usize, component_type: GltfComponentType, kind: GltfAccessorType, count: usize, bounds: Option<(Vec<f64>, Vec<f64>)>) -> usize {
        let (min, max) = bounds.map_or((None, None), |(min, max)| (Some(min), Some(max)));
        self.document.accessors.push(GltfAccessor { buffer_view: Some(view), byte_offset: 0, component_type, normalized: false, count, kind, max, min, sparse: None, name: None, extensions: None, extras: None });
        self.document.accessors.len() - 1
    }

    fn floats<const N: usize>(&mut self, rows: &[[f32; N]], kind: GltfAccessorType, bounded: bool) -> usize {
        let bytes: Vec<u8> = rows.iter().flatten().flat_map(|value| value.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(34962));
        let bounds = bounded.then(|| {
            let extreme = |pick: fn(f32, f32) -> f32| (0..N).map(|axis| f64::from(rows.iter().map(|row| row[axis]).reduce(pick).unwrap_or(0.0))).collect();
            (extreme(f32::min), extreme(f32::max))
        });
        self.accessor(view, GltfComponentType::Float, kind, rows.len(), bounds)
    }

    fn material(&mut self, object: &SceneObject) -> Result<Option<usize>, SceneError> {
        let Some(texture) = &object.texture else { return Ok(None) };
        let png = semio_framework_pixels::encode_png_rgba8(texture.width, texture.height, &texture.pixels).map_err(|error| SceneError::unreadable(format!("texture: {error:?}")))?;
        let view = self.view(&png, None);
        if self.document.samplers.is_empty() {
            self.document.samplers.push(GltfSampler::default());
        }
        self.document.images.push(GltfImage { uri: None, mime_type: Some("image/png".into()), buffer_view: Some(view), name: Some(object.name.clone()), extensions: None, extras: None });
        self.document.textures.push(GltfTexture { sampler: Some(0), source: Some(self.document.images.len() - 1), name: None, extensions: None, extras: None });
        let pbr = GltfPbrMetallicRoughness { base_color_texture: Some(GltfTextureInfo { index: self.document.textures.len() - 1, tex_coord: 0, extensions: None, extras: None }), metallic_factor: 0.0, ..Default::default() };
        let alpha_mode = if texture.pixels.chunks_exact(4).any(|p| p[3] < 255) { GltfAlphaMode::Blend } else { GltfAlphaMode::Opaque };
        self.document.materials.push(GltfMaterial { name: Some(object.name.clone()), pbr_metallic_roughness: Some(pbr), alpha_mode, ..Default::default() });
        Ok(Some(self.document.materials.len() - 1))
    }

    fn object(&mut self, object: &SceneObject, applied: bool) -> Result<(), SceneError> {
        let mut seen = std::collections::HashMap::new();
        let (mut positions, mut normals, mut uvs, mut colors) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut indices: Vec<u32> = Vec::new();
        let textured = object.faces.iter().flat_map(|face| face.corners.iter()).any(|corner| corner.uv.is_some());
        let colored = object.faces.iter().flat_map(|face| face.corners.iter()).any(|corner| corner.color.is_some());
        for face in &object.faces {
            for triple in triangles_of(&object.positions, face) {
                for slot in triple {
                    let corner = face.corners[slot];
                    let position = object.positions[corner.vertex as usize];
                    let normal = corner.normal.unwrap_or_else(|| crate::scene::face_normal(&object.positions, face));
                    let uv = corner.uv.map_or([0.0; 2], |uv| [uv[0], 1.0 - uv[1]]);
                    let color = corner.color.unwrap_or([1.0; 4]);
                    let key = (corner.vertex, normal.map(f32::to_bits), uv.map(f32::to_bits), color.map(f32::to_bits));
                    indices.push(*seen.entry(key).or_insert_with(|| {
                        positions.push(position);
                        normals.push(normal);
                        uvs.push(uv);
                        colors.push(color);
                        (positions.len() - 1) as u32
                    }));
                }
            }
        }
        if indices.is_empty() {
            return Ok(());
        }
        let mut attributes = vec![("POSITION".to_string(), self.floats(&positions, GltfAccessorType::Vec3, true)), ("NORMAL".to_string(), self.floats(&normals, GltfAccessorType::Vec3, false))];
        if textured {
            attributes.push(("TEXCOORD_0".into(), self.floats(&uvs, GltfAccessorType::Vec2, false)));
        }
        if colored {
            attributes.push(("COLOR_0".into(), self.floats(&colors, GltfAccessorType::Vec4, false)));
        }
        let bytes: Vec<u8> = indices.iter().flat_map(|index| index.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(34963));
        let index_accessor = self.accessor(view, GltfComponentType::UnsignedInt, GltfAccessorType::Scalar, indices.len(), None);
        let material = self.material(object)?;
        self.document.meshes.push(GltfMesh { primitives: vec![GltfPrimitive { attributes, indices: Some(index_accessor), material, mode: Some(4), targets: Vec::new(), extensions: None, extras: None }], weights: Vec::new(), name: Some(object.name.clone()), extensions: None, extras: None });
        let transform = &object.transform;
        self.document.nodes.push(GltfNode {
            children: Vec::new(),
            mesh: Some(self.document.meshes.len() - 1),
            camera: None,
            skin: None,
            matrix: None,
            translation: (!applied).then(|| transform.position.map(f64::from)),
            rotation: (!applied).then(|| euler_degrees_to_quaternion(transform.rotation)),
            scale: (!applied).then(|| transform.scale.map(f64::from)),
            weights: Vec::new(),
            name: Some(object.name.clone()),
            extensions: None,
            extras: None,
        });
        Ok(())
    }
}

pub fn document(objects: &[SceneObject], applied: bool) -> Result<GltfSnapshot, SceneError> {
    let mut builder = Builder::default();
    for object in objects {
        builder.object(object, applied)?;
    }
    let Builder { bin, mut document } = builder;
    document.asset = GltfAsset { version: "2.0".into(), generator: Some("semio.lowpoly".into()), ..Default::default() };
    document.scene = Some(0);
    document.scenes = vec![GltfScene { nodes: (0..document.nodes.len()).collect(), name: None, extensions: None, extras: None }];
    document.buffers = vec![GltfBuffer { byte_length: bin.len(), uri: None, name: None, extensions: None, extras: None }];
    Ok(GltfSnapshot { schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(), document, buffers: vec![bin], source_form: GltfSourceForm::Glb, omitted_opaque_glb_chunks: false })
}

pub fn export(snapshot: &LowpolySnapshot, options: &ExportOptions) -> Result<Vec<u8>, SceneError> {
    encode_glb(&document(&export_objects(snapshot, options)?, options.apply_transforms)?).map_err(SceneError::unreadable)
}

pub fn serialize(snapshot: &LowpolySnapshot) -> Result<GltfSnapshot, semio_framework_diagnostic::TextError> {
    document(&export_objects(snapshot, &ExportOptions::default()).map_err(text_error)?, false).map_err(text_error)
}

pub fn serialize_bytes(snapshot: &LowpolySnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export(snapshot, &ExportOptions::default()).map_err(text_error)
}
