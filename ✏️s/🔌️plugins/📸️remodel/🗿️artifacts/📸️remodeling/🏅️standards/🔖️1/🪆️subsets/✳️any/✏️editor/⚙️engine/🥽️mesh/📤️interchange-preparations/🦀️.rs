//! 📤️ Interchange of the mesh pipeline: the resumable GLB interchange preparation and the bounded texture JPEG encoding. See [`super`].

use super::*;

// #region 🔖️Interchange
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum InterchangePhase {
    AllocateNormals,
    AccumulateNormals,
    NormalizeNormals,
    Positions,
    Normals,
    Indices,
    Uvs,
    Texture,
    Done,
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct InterchangePreparation {
    pub(super) phase: InterchangePhase,
    pub(super) cursor: usize,
    accumulated_normals: Vec<[f64; 3]>,
    pub(super) mesh_data: semio_framework_mesh_engine::MeshData,
    texture_jpeg: Option<BoundedTextureJpegPreparation>,
}

impl InterchangePreparation {
    pub(super) fn new(mesh: &TriMesh) -> Self {
        Self {
            phase: InterchangePhase::AllocateNormals,
            cursor: 0,
            accumulated_normals: Vec::with_capacity(mesh.positions.len()),
            mesh_data: semio_framework_mesh_engine::MeshData { positions: Vec::with_capacity(mesh.positions.len() * 3), normals: Vec::with_capacity(mesh.positions.len() * 3), indices: Vec::with_capacity(mesh.triangles.len() * 3), ..Default::default() },
            texture_jpeg: None,
        }
    }

    pub(super) fn advance(&mut self, mesh: &TriMesh, uvs: Option<&[[f32; 2]]>, texture: Option<&remodeling_image::ImageRgba8>, item_budget: usize) -> bool {
        let budget = item_budget.max(1);
        match self.phase {
            InterchangePhase::AllocateNormals => {
                let end = self.cursor.saturating_add(budget).min(mesh.positions.len());
                self.accumulated_normals.resize(end, [0.0; 3]);
                self.cursor = end;
                if end == mesh.positions.len() {
                    self.cursor = 0;
                    self.phase = InterchangePhase::AccumulateNormals;
                }
            }
            InterchangePhase::AccumulateNormals => {
                let end = self.cursor.saturating_add(budget).min(mesh.triangles.len());
                for triangle_index in self.cursor..end {
                    let triangle = mesh.triangles[triangle_index];
                    let normal = mesh.face_normal_unnormalized(triangle_index);
                    for vertex in triangle {
                        for (accumulated, coordinate) in self.accumulated_normals[vertex as usize].iter_mut().zip(normal) {
                            *accumulated += coordinate;
                        }
                    }
                }
                self.cursor = end;
                if end == mesh.triangles.len() {
                    self.cursor = 0;
                    self.phase = InterchangePhase::NormalizeNormals;
                }
            }
            InterchangePhase::NormalizeNormals => {
                let end = self.cursor.saturating_add(budget).min(self.accumulated_normals.len());
                for normal in &mut self.accumulated_normals[self.cursor..end] {
                    *normal = normalize3(*normal);
                }
                self.cursor = end;
                if end == self.accumulated_normals.len() {
                    self.cursor = 0;
                    self.phase = InterchangePhase::Positions;
                }
            }
            InterchangePhase::Positions => {
                let end = self.cursor.saturating_add(budget).min(mesh.positions.len());
                for position in &mesh.positions[self.cursor..end] {
                    self.mesh_data.positions.extend(position.map(|coordinate| coordinate as f32));
                }
                self.cursor = end;
                if end == mesh.positions.len() {
                    self.cursor = 0;
                    self.phase = InterchangePhase::Normals;
                }
            }
            InterchangePhase::Normals => {
                let end = self.cursor.saturating_add(budget).min(self.accumulated_normals.len());
                for normal in &self.accumulated_normals[self.cursor..end] {
                    self.mesh_data.normals.extend(normal.map(|coordinate| coordinate as f32));
                }
                self.cursor = end;
                if end == self.accumulated_normals.len() {
                    self.cursor = 0;
                    self.phase = InterchangePhase::Indices;
                }
            }
            InterchangePhase::Indices => {
                let end = self.cursor.saturating_add(budget).min(mesh.triangles.len());
                for triangle in &mesh.triangles[self.cursor..end] {
                    self.mesh_data.indices.extend(*triangle);
                }
                self.cursor = end;
                if end == mesh.triangles.len() {
                    self.cursor = 0;
                    self.phase = InterchangePhase::Uvs;
                }
            }
            InterchangePhase::Uvs => {
                let values = uvs.unwrap_or_default();
                let end = self.cursor.saturating_add(budget).min(values.len());
                for uv in &values[self.cursor..end] {
                    self.mesh_data.uvs.extend(*uv);
                }
                self.cursor = end;
                if end == values.len() {
                    self.phase = InterchangePhase::Texture;
                }
            }
            InterchangePhase::Texture => {
                let Some(texture) = texture else {
                    self.phase = InterchangePhase::Done;
                    return true;
                };
                let preparation = self.texture_jpeg.get_or_insert_with(|| BoundedTextureJpegPreparation::new(texture));
                if preparation.advance(texture) {
                    self.mesh_data.paint_texture_base64 = self.texture_jpeg.take().map(BoundedTextureJpegPreparation::finish);
                    self.phase = InterchangePhase::Done;
                }
            }
            InterchangePhase::Done => {}
        }
        self.phase == InterchangePhase::Done
    }
}

/// 🎚️ JPEG quality of the baked atlas: it is opaque by construction and photographic, so JPEG is several times
/// smaller than a lossless PNG of it.
pub const TEXTURE_JPEG_QUALITY: u8 = 92;
/// ⏱️ Coded units (16 by 16 texels) one step encodes.
const TEXTURE_UNITS_PER_STEP: usize = 32;

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct BoundedTextureJpegPreparation {
    encoding: remodeling_image::BoundedJpegEncoding,
}

impl BoundedTextureJpegPreparation {
    pub(super) fn new(image: &remodeling_image::ImageRgba8) -> Self {
        Self { encoding: remodeling_image::BoundedJpegEncoding::new(image.width, image.height, TEXTURE_JPEG_QUALITY) }
    }

    /// ⏭️ Encodes the next units; `true` once the whole image is written.
    pub(super) fn advance(&mut self, image: &remodeling_image::ImageRgba8) -> bool {
        self.encoding.advance(image, TEXTURE_UNITS_PER_STEP)
    }

    /// 🏁️ The JPEG as base64.
    pub(super) fn finish(self) -> String {
        base64_codec::base64_standard_encode(self.encoding.finish())
    }
}
// #endregion 🔖️Interchange
