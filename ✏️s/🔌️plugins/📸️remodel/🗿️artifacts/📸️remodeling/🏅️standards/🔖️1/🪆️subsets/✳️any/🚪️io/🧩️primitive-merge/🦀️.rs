//! 🧩️ Every primitive of a decoded `semio/mesh` snapshot as one flat `MeshData`. See [`super`].

use super::*;

/// 📐️ Longest edge of an atlas that packs several source textures.
const MERGED_ATLAS_EDGE_MAX: usize = 2_048;

/// 🔺️ The triangle corners of one primitive; empty for points and lines, and for a triangle list without indices.
fn triangle_indices(primitive: &SemioPrimitive) -> Vec<u32> {
    let corners: Vec<u32> = if primitive.indices.is_empty() { (0..primitive.positions.len() as u32).collect() } else { primitive.indices.clone() };
    match primitive.topology {
        SemioTopology::Triangles => primitive.indices.clone(),
        SemioTopology::TriangleStrip => corners.windows(3).enumerate().flat_map(|(at, w)| if at % 2 == 0 { [w[0], w[1], w[2]] } else { [w[1], w[0], w[2]] }).collect(),
        SemioTopology::TriangleFan => corners.get(1..).unwrap_or_default().windows(2).flat_map(|w| [corners[0], w[0], w[1]]).collect(),
        SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip => Vec::new(),
    }
}

/// 🎨️ What one atlas cell shows: a source texture, or white, multiplied by a material's base colour.
#[derive(Clone, Copy, PartialEq)]
struct Paint<'a> {
    texture: Option<&'a SemioTexture>,
    tint: [f32; 3],
}

/// 🌗️ An 8-bit sRGB sample multiplied by a linear factor, as glTF combines a texture with `baseColorFactor`.
fn tinted(sample: u8, factor: f32) -> u8 {
    if factor == 1.0 {
        return sample;
    }
    let encoded = f32::from(sample) / 255.0;
    let linear = factor * if encoded <= 0.04045 { encoded / 12.92 } else { ((encoded + 0.055) / 1.055).powf(2.4) };
    let encoded = if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };
    (encoded.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// 📥️ The pixels of a PNG or JPEG source texture.
fn texture_image(texture: &SemioTexture) -> Result<SemioImageSnapshot, String> {
    raster_image(&texture.bytes).map_err(|error| format!("texture {} cannot be read, only PNG and JPEG can: {error}", texture.id))
}

/// 🖼️ A JPEG starts with its start-of-image marker.
fn is_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8])
}

/// 🗺️ Several paints packed row by row into equal square cells.
struct Atlas {
    columns: usize,
    cell: usize,
    png: Vec<u8>,
}

impl Atlas {
    fn pack(paints: &[Paint<'_>]) -> Result<Self, String> {
        let images = paints.iter().map(|paint| paint.texture.map(texture_image).transpose()).collect::<Result<Vec<_>, _>>()?;
        let columns = (1..).find(|columns| columns * columns >= paints.len()).unwrap_or(1);
        let longest = images.iter().flatten().map(|image| image.width.max(image.height) as usize).max().unwrap_or(1);
        let cell = longest.min(MERGED_ATLAS_EDGE_MAX / columns).max(1);
        let edge = cell * columns;
        let mut rgba8 = vec![255u8; edge * edge * 4];
        for (slot, (paint, image)) in paints.iter().zip(&images).enumerate() {
            let source = match image {
                Some(image) => {
                    let (width, height) = (image.width as usize, image.height as usize);
                    let pixels = image.frames.first().map(|frame| frame.rgba8.as_slice()).filter(|pixels| width * height > 0 && pixels.len() == width * height * 4).ok_or("a texture with an unexpected pixel layout")?;
                    Some((width, height, pixels))
                }
                None => None,
            };
            for y in 0..cell {
                for x in 0..cell {
                    let sample: [u8; 3] = source.map_or([255; 3], |(width, height, pixels)| {
                        let from = (((2 * y + 1) * height / (2 * cell)) * width + (2 * x + 1) * width / (2 * cell)) * 4;
                        [pixels[from], pixels[from + 1], pixels[from + 2]]
                    });
                    let to = ((slot / columns * cell + y) * edge + slot % columns * cell + x) * 4;
                    for channel in 0..3 {
                        rgba8[to + channel] = tinted(sample[channel], paint.tint[channel]);
                    }
                }
            }
        }
        let mut packed = images.into_iter().flatten().next().ok_or("no texture to pack")?;
        (packed.width, packed.height) = (edge as u32, edge as u32);
        packed.frames = vec![SemioImageFrame { delay_ms: 0, rgba8 }];
        packed.metadata = Vec::new();
        Ok(Self { columns, cell, png: png_bytes_from_semio_image(&packed)? })
    }

    /// 📍️ A source coordinate, counted from the top left, inside cell `slot`, half a texel from its border.
    fn place(&self, slot: usize, u: f64, v: f64) -> (f64, f64) {
        let inset = 0.5 / self.cell as f64;
        let columns = self.columns as f64;
        (((slot % self.columns) as f64 + u.clamp(inset, 1.0 - inset)) / columns, ((slot / self.columns) as f64 + v.clamp(inset, 1.0 - inset)) / columns)
    }
}

/// 🧬️ Inverse of `mesh_data_to_semio_mesh`, over all primitives of all meshes: positions and triangles are
/// concatenated. With textures, differing textures and material colours are packed into one atlas; without,
/// material colours become vertex colours. Normals are kept only when every primitive has them.
pub(crate) fn semio_mesh_to_mesh_data(semio: &SemioMeshSnapshot) -> Result<MeshData, String> {
    let primitives: Vec<&SemioPrimitive> = semio.meshes.iter().flat_map(|mesh| &mesh.primitives).filter(|primitive| !primitive.positions.is_empty()).collect();
    let materials: Vec<Option<&SemioMaterial>> = primitives.iter().map(|primitive| primitive.material_id.as_ref().and_then(|id| semio.materials.iter().find(|material| &material.id == id))).collect();
    let mut paints: Vec<Paint<'_>> = Vec::new();
    let slots: Vec<usize> = primitives.iter().zip(&materials).map(|(primitive, material)| {
        let texture = material.and_then(|material| material.base_color_texture.as_ref()).filter(|_| !primitive.uvs.is_empty()).and_then(|id| semio.textures.iter().find(|texture| &texture.id == id));
        let tint = material.map_or([1.0; 3], |material| [material.base_color.r, material.base_color.g, material.base_color.b]);
        let paint = Paint { texture, tint };
        paints.iter().position(|known| *known == paint).unwrap_or_else(|| {
            paints.push(paint);
            paints.len() - 1
        })
    }).collect();
    let textured = paints.iter().any(|paint| paint.texture.is_some());
    let atlas = (textured && (paints.len() > 1 || paints.iter().any(|paint| paint.tint != [1.0; 3] || paint.texture.is_some_and(|texture| is_jpeg(&texture.bytes))))).then(|| Atlas::pack(&paints)).transpose()?;
    let coloured = primitives.iter().any(|primitive| !primitive.colors.is_empty()) || (!textured && paints.iter().any(|paint| paint.tint != [1.0; 3]));
    let normals = primitives.iter().all(|primitive| primitive.normals.len() == primitive.positions.len());
    let mapped = textured || primitives.iter().all(|primitive| primitive.uvs.len() == primitive.positions.len());
    let indexed = primitives.iter().any(|primitive| !triangle_indices(primitive).is_empty());
    let mut mesh = MeshData::default();
    for (primitive, &slot) in primitives.iter().zip(&slots) {
        let first = (mesh.positions.len() / 3) as u32;
        let mut indices = triangle_indices(primitive);
        if indexed && indices.is_empty() && primitive.topology == SemioTopology::Triangles {
            indices = (0..primitive.positions.len() as u32).collect();
        }
        if indices.iter().any(|&index| index as usize >= primitive.positions.len()) {
            return Err(format!("primitive {} indexes a vertex it does not have", primitive.id));
        }
        mesh.indices.extend(indices.into_iter().map(|index| first + index));
        mesh.positions.extend(primitive.positions.iter().flat_map(|p| [p.x as f32, p.y as f32, p.z as f32]));
        if normals {
            mesh.normals.extend(primitive.normals.iter().flat_map(|n| [n.x as f32, n.y as f32, n.z as f32]));
        }
        if coloured {
            let [r, g, b] = if textured { [1.0; 3] } else { paints[slot].tint };
            mesh.colors.extend((0..primitive.positions.len()).flat_map(|at| primitive.colors.get(at).map_or([r, g, b], |c| [c.r * r, c.g * g, c.b * b])));
        }
        if mapped {
            for at in 0..primitive.positions.len() {
                let (mut u, mut v) = primitive.uvs.get(at).map_or((0.5, 0.5), |uv| (uv.u, uv.v));
                if let Some(atlas) = &atlas {
                    if paints[slot].texture.is_none() {
                        (u, v) = (0.5, 0.5);
                    }
                    (u, v) = atlas.place(slot, u, v);
                }
                mesh.uvs.extend([u as f32, if textured { 1.0 - v as f32 } else { v as f32 }]);
            }
        }
    }
    let png = atlas.map(|atlas| atlas.png).or_else(|| paints.iter().find_map(|paint| paint.texture).map(|texture| texture.bytes.clone()));
    mesh.paint_texture_base64 = png.map(|bytes| base64_codec::base64_standard_encode(&bytes));
    Ok(mesh)
}
