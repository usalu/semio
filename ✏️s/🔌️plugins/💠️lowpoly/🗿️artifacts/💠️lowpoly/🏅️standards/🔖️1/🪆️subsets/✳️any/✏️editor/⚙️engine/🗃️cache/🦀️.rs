//! 🗃️ The render cache of the lowpoly editor: kernel meshes, tessellations and composited paint textures that survive
//! between renders, keyed by revision, so a render rebuilds only the objects that changed.
//!
//! A mesh revision is the content-addressed `mesh` child handle of its object. A texture revision is a counter that
//! advances whenever an object's paint layers differ from every composite the cache holds. A live stroke keeps its
//! coverage and painted buffers, so a tick covers only the new dabs and recomposites only their rectangle. The cache is
//! per thread, bounded, and least-recently-used.

use crate::LowpolyCoreError;
use semio_framework_3d::mesh::HalfedgeMesh;
use semio_plugin::MeshData;
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{composite_paint_rect, cover_stroke, lay_stroke, BrushStroke, PaintBlend, PaintRect, PaintSheet};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolyPaintLayer, LowpolySnapshot};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

pub const LOWPOLY_CACHE_MESHES: usize = 512;
pub const LOWPOLY_CACHE_TEXTURE_BYTES: usize = 64 * 1024 * 1024;
const TEXTURE_VARIANTS: usize = 3;

/// 🕸️ One revision of one mesh: the kernel topology and, once asked for, its render buffers.
pub struct CachedMesh {
    pub revision: String,
    pub halfedge: Arc<HalfedgeMesh>,
    data: OnceCell<Rc<MeshData>>,
    data_json: OnceCell<Rc<str>>,
}

impl CachedMesh {
    /// 🔺️ The tessellated render buffers (no paint texture), built on first use.
    pub fn data(&self) -> Result<Rc<MeshData>, LowpolyCoreError> {
        if let Some(data) = self.data.get() {
            return Ok(Rc::clone(data));
        }
        let data = Rc::new(mesh_data(&self.halfedge)?);
        count(|stats| stats.tessellations += 1);
        Ok(Rc::clone(self.data.get_or_init(|| data)))
    }

    /// 🧾️ [`Self::data`] as the JSON object the world scene carries, built on first use.
    pub fn data_json(&self) -> Result<Rc<str>, LowpolyCoreError> {
        if let Some(json) = self.data_json.get() {
            return Ok(Rc::clone(json));
        }
        let json: Rc<str> = semio_framework_pack_json::to_json_string(&*self.data()?).into();
        count(|stats| stats.mesh_encodes += 1);
        Ok(Rc::clone(self.data_json.get_or_init(|| json)))
    }
}

/// 🖼️ One revision of one object's composited paint texture; the PNG is encoded on first use.
pub struct CachedTexture {
    pub revision: u64,
    pub composite: Vec<u8>,
    png_base64: OnceCell<Rc<str>>,
}

impl CachedTexture {
    /// 🖼️ The composite as base64 PNG.
    pub fn png_base64(&self) -> Result<Rc<str>, LowpolyCoreError> {
        if let Some(png) = self.png_base64.get() {
            return Ok(Rc::clone(png));
        }
        let side = semio_s_artifact_lowpoly_lowpoly_model::paint_texture::paint_side(self.composite.len()).ok_or_else(|| LowpolyCoreError::Encode("paint composite is no texture".into()))? as u32;
        let image = semio_framework_pixels::RasterImage { width: side, height: side, pixels: self.composite.clone() };
        let png = semio_framework_pixels::encode_png(&image).map_err(|error| LowpolyCoreError::Encode(error.to_string()))?;
        let png: Rc<str> = base64_codec::base64_standard_encode(png).into();
        count(|stats| stats.texture_encodes += 1);
        Ok(Rc::clone(self.png_base64.get_or_init(|| png)))
    }
}

/// 📊️ How much work the cache did and saved on this thread since [`clear_render_cache`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderCacheStats {
    pub mesh_builds: u64,
    pub mesh_hits: u64,
    pub tessellations: u64,
    pub mesh_encodes: u64,
    pub texture_composites: u64,
    pub texture_hits: u64,
    pub texture_encodes: u64,
    pub stroke_points: u64,
}

struct MeshSlot {
    used: u64,
    counts: [usize; 3],
    mesh: Rc<CachedMesh>,
}

struct TextureSlot {
    used: u64,
    layers: Vec<LowpolyPaintLayer>,
    texture: Rc<CachedTexture>,
}

struct StrokeSlot {
    object_id: String,
    layer_index: usize,
    brush: [u32; 8],
    layers: Vec<LowpolyPaintLayer>,
    points: Vec<[f32; 2]>,
    base: Vec<u8>,
    painted: Vec<u8>,
    coverage: Vec<f64>,
    texture: Rc<CachedTexture>,
}

#[derive(Default)]
struct RenderCache {
    clock: u64,
    revision: u64,
    meshes: HashMap<String, MeshSlot>,
    textures: HashMap<String, Vec<TextureSlot>>,
    strokes: HashMap<String, StrokeSlot>,
    shown: HashMap<String, Rc<CachedTexture>>,
    stats: RenderCacheStats,
}

thread_local! {
    static CACHE: RefCell<RenderCache> = RefCell::new(RenderCache::default());
}

fn count(change: impl FnOnce(&mut RenderCacheStats)) {
    CACHE.with(|cache| change(&mut cache.borrow_mut().stats));
}

pub fn render_cache_stats() -> RenderCacheStats {
    CACHE.with(|cache| cache.borrow().stats)
}

pub fn clear_render_cache() {
    CACHE.with(|cache| *cache.borrow_mut() = RenderCache::default());
}

fn mesh_data(mesh: &HalfedgeMesh) -> Result<MeshData, LowpolyCoreError> {
    let transfer = mesh.tessellate()?;
    Ok(MeshData { positions: transfer.positions, normals: transfer.normals, indices: transfer.indices, uvs: transfer.uvs, face_ids: transfer.face_ids, vertex_ids: transfer.vertex_ids, edge_positions: transfer.edge_positions, edge_ids: transfer.edge_ids, edge_uvs: transfer.edge_uvs, edge_is_seam: transfer.edge_is_seam, ..MeshData::default() })
}

/// 🕸️ The kernel mesh of `object`'s current revision, rebuilt only when the revision changed.
pub fn cached_mesh(object: &LowpolyObject) -> Result<Rc<CachedMesh>, LowpolyCoreError> {
    let state = object.mesh_state.as_ref().ok_or_else(|| LowpolyCoreError::StaleMeshWorkspace(object.id.clone()))?;
    let counts = [state.vertices.len(), state.halfedges.len(), state.faces.len()];
    let revision = object.mesh.as_ref().map(|mesh| mesh.child_id.clone());
    if let Some(revision) = &revision {
        let hit = CACHE.with(|cache| {
            let cache = &mut *cache.borrow_mut();
            cache.clock += 1;
            let slot = cache.meshes.get_mut(revision).filter(|slot| slot.counts == counts)?;
            slot.used = cache.clock;
            cache.stats.mesh_hits += 1;
            Some(Rc::clone(&slot.mesh))
        });
        if let Some(mesh) = hit {
            return Ok(mesh);
        }
    }
    let halfedge = Arc::new(state.clone().into_mesh().map_err(LowpolyCoreError::Managed)?);
    let mesh = Rc::new(CachedMesh { revision: revision.clone().unwrap_or_default(), halfedge, data: OnceCell::new(), data_json: OnceCell::new() });
    CACHE.with(|cache| {
        let cache = &mut *cache.borrow_mut();
        cache.stats.mesh_builds += 1;
        let Some(revision) = revision else { return };
        if cache.meshes.len() >= LOWPOLY_CACHE_MESHES {
            if let Some(oldest) = cache.meshes.iter().min_by_key(|(_, slot)| slot.used).map(|(key, _)| key.clone()) {
                cache.meshes.remove(&oldest);
            }
        }
        cache.meshes.insert(revision, MeshSlot { used: cache.clock, counts, mesh: Rc::clone(&mesh) });
    });
    Ok(mesh)
}

fn texture_bytes(slot: &TextureSlot) -> usize {
    slot.texture.composite.len() + slot.layers.iter().map(|layer| layer.pixels.len()).sum::<usize>()
}

/// 🖼️ The composite of `object`'s paint stack, recomposited only when its layers changed.
pub fn cached_texture(object: &LowpolyObject) -> Result<Rc<CachedTexture>, LowpolyCoreError> {
    let hit = CACHE.with(|cache| {
        let cache = &mut *cache.borrow_mut();
        cache.clock += 1;
        let slot = cache.textures.get_mut(&object.id)?.iter_mut().find(|slot| slot.layers == object.paint_layers && slot.texture.composite.len() == object.texture_side() * object.texture_side() * 4)?;
        slot.used = cache.clock;
        cache.stats.texture_hits += 1;
        Some(Rc::clone(&slot.texture))
    });
    if let Some(texture) = hit {
        return Ok(texture);
    }
    let composite = semio_s_artifact_lowpoly_lowpoly_model::composite_layer_pixels(&object.paint_layers, object.texture_side())?;
    Ok(CACHE.with(|cache| {
        let cache = &mut *cache.borrow_mut();
        cache.revision += 1;
        cache.stats.texture_composites += 1;
        let texture = Rc::new(CachedTexture { revision: cache.revision, composite, png_base64: OnceCell::new() });
        let slots = cache.textures.entry(object.id.clone()).or_default();
        if slots.len() >= TEXTURE_VARIANTS {
            if let Some(oldest) = slots.iter().enumerate().min_by_key(|(_, slot)| slot.used).map(|(index, _)| index) {
                slots.remove(oldest);
            }
        }
        slots.push(TextureSlot { used: cache.clock, layers: object.paint_layers.clone(), texture: Rc::clone(&texture) });
        let mut held: usize = cache.textures.values().flatten().map(texture_bytes).sum();
        while held > LOWPOLY_CACHE_TEXTURE_BYTES {
            let Some((key, index)) = cache.textures.iter().flat_map(|(key, slots)| slots.iter().enumerate().map(move |(index, slot)| (slot.used, key, index))).min().map(|(_, key, index)| (key.clone(), index)) else { break };
            let Some(slots) = cache.textures.get_mut(&key) else { break };
            held -= texture_bytes(&slots.remove(index));
            if slots.is_empty() {
                cache.textures.remove(&key);
            }
        }
        texture
    }))
}

fn brush_key(stroke: &BrushStroke<'_>) -> [u32; 8] {
    let [red, green, blue] = stroke.color.map(u32::from);
    [red | green << 8 | blue << 16, stroke.radius.to_bits(), stroke.hardness.to_bits(), stroke.opacity.to_bits(), stroke.spacing.to_bits(), u32::from(stroke.square), u32::from(stroke.eraser), u32::from(stroke.chart.is_some())]
}

/// 🖌️ The texture of `object` with the live stroke of `window` laid on layer `layer_index`. A tick that appends points
/// covers only the new dabs and recomposites only their rectangle; any other change starts the stroke over.
pub fn stroke_texture(window: &str, object: &LowpolyObject, layer_index: usize, stroke: &BrushStroke<'_>) -> Result<Rc<CachedTexture>, LowpolyCoreError> {
    let side = object.texture_side();
    let layer = object.paint_layers.get(layer_index).ok_or(LowpolyCoreError::LayerIndexOutOfRange)?;
    let brush = brush_key(stroke);
    let held = CACHE.with(|cache| cache.borrow_mut().strokes.remove(window));
    let mut slot = match held.filter(|slot| slot.object_id == object.id && slot.layer_index == layer_index && slot.brush == brush && stroke.points.starts_with(&slot.points) && slot.layers == object.paint_layers && slot.texture.composite.len() == side * side * 4) {
        Some(slot) => slot,
        None => {
            let base = layer.materialized_pixels(side)?;
            StrokeSlot { object_id: object.id.clone(), layer_index, brush, layers: object.paint_layers.clone(), points: Vec::new(), painted: base.clone(), base, coverage: vec![0.0; side * side], texture: cached_texture(object)? }
        }
    };
    let covered = slot.points.len();
    if stroke.points.len() > covered {
        let fresh = &stroke.points[covered.saturating_sub(1)..];
        if let Some(rect) = cover_stroke(&mut slot.coverage, side, &BrushStroke { points: fresh, ..*stroke }) {
            lay_stroke(&slot.base, &mut slot.painted, side, rect, &slot.coverage, stroke);
            slot.texture = recomposite(&slot, rect);
        }
        count(|stats| stats.stroke_points += (stroke.points.len() - covered) as u64);
        slot.points = stroke.points.to_vec();
    }
    let texture = Rc::clone(&slot.texture);
    CACHE.with(|cache| cache.borrow_mut().strokes.insert(window.to_string(), slot));
    Ok(texture)
}

fn recomposite(slot: &StrokeSlot, rect: PaintRect) -> Rc<CachedTexture> {
    let sheets: Vec<PaintSheet<'_>> = slot
        .layers
        .iter()
        .enumerate()
        .filter(|(_, layer)| layer.visible)
        .map(|(index, layer)| PaintSheet { pixels: if index == slot.layer_index { &slot.painted } else { &layer.pixels }, opacity: layer.opacity, blend: PaintBlend::from_id(&layer.blend_mode) })
        .collect();
    let mut composite = slot.texture.composite.clone();
    if let Some(side) = semio_s_artifact_lowpoly_lowpoly_model::paint_texture::paint_side(composite.len()) {
        composite_paint_rect(&sheets, side, rect, &mut composite);
    }
    CACHE.with(|cache| {
        let cache = &mut *cache.borrow_mut();
        cache.revision += 1;
        Rc::new(CachedTexture { revision: cache.revision, composite, png_base64: OnceCell::new() })
    })
}

/// 👁️ Sets the textures of the open paint gestures, which stand in for their objects' committed ones until the next
/// call, and drops the stroke buffers of every window without a gesture.
pub fn show_previews(previews: HashMap<String, Rc<CachedTexture>>, gesture_windows: &[String]) {
    CACHE.with(|cache| {
        let cache = &mut *cache.borrow_mut();
        cache.shown = previews;
        cache.strokes.retain(|window, _| gesture_windows.contains(window));
    });
}

/// 🖼️ The texture a render shows for `object`: its open gesture's preview, else its committed composite.
pub fn shown_texture(object: &LowpolyObject) -> Result<Rc<CachedTexture>, LowpolyCoreError> {
    match CACHE.with(|cache| cache.borrow().shown.get(&object.id).cloned()) {
        Some(texture) => Ok(texture),
        None => cached_texture(object),
    }
}

/// 🌍️ The world scene's mesh list, `[{"id":…,"data":…}]`: cached buffers joined, the paint texture spliced in, so a
/// render encodes only the objects whose mesh changed.
pub fn world_meshes_json(snapshot: &LowpolySnapshot) -> Result<String, LowpolyCoreError> {
    let mut items = Vec::with_capacity(snapshot.objects.len());
    for object in &snapshot.objects {
        let data = cached_mesh(object)?.data_json()?;
        let texture = shown_texture(object)?.png_base64()?;
        let body = data.strip_suffix('}').ok_or_else(|| LowpolyCoreError::Encode("mesh buffers did not encode as an object".into()))?;
        let id = semio_framework_pack_json::to_json_string(&object.id);
        items.push(format!("{{\"id\":{id},\"data\":{body},\"paintTextureBase64\":\"{texture}\"}}}}"));
    }
    Ok(format!("[{}]", items.join(",")))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
