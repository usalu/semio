//! 🫥️ Sized compositing scopes on the GPU: a pooled texture per scope, the separable blur and drop shadow passes, the cached filtered pictures and the composite that blends a scope onto its parent in sRGB like the web canvas. See [`super`].

use super::*;
use gpu_device::util::DeviceExt;
use gpu_device::RenderDevice;
use semio_ui_draw_contract::{scope_filter_factor, scope_frame, scope_picture_use, ScopePictureUse, CompositeScope, DrawList, GroupAlpha, PaintSpace, ScissorRect, ScopeEffect, ScopeFrame, ScopePool, ScopeSize, ScopeTextureKind, UiInstance, VectorVertex, KIND_INTRODUCING_BORDER, KIND_LOADING_BORDER, SCOPE_BUDGET_BYTES, SCOPE_TEXTURE_STEP};
use std::hash::{Hash, Hasher};

const SHADOW_KEY: u64 = 0x9e37_79b9_7f4a_7c15;

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    map: [f32; 4],
    source: [f32; 4],
    backdrop: [f32; 4],
    shadow_color: [f32; 4],
    shadow: [f32; 4],
    filtering: [f32; 4],
    mode: [u32; 4],
}

struct ScopeTexture {
    texture: gpu_device::Texture,
    view: gpu_device::TextureView,
    raw: gpu_device::TextureView,
    depth: Option<gpu_device::TextureView>,
    size: [u32; 2],
}

struct ScopePrograms {
    layout: gpu_device::BindGroupLayout,
    sampler: gpu_device::Sampler,
    downsample: gpu_device::RenderPipeline,
    blur: gpu_device::RenderPipeline,
    composite: gpu_device::RenderPipeline,
    composite_srgb: gpu_device::RenderPipeline,
}

#[derive(Clone, Copy)]
struct Picture {
    slot: usize,
    extent: [u32; 2],
    factor: u32,
}

#[derive(Clone, Copy)]
struct Pictures {
    content: Picture,
    shadow: Option<Picture>,
    key: Option<u64>,
    stamp: u64,
}

enum OpenScope {
    Painting { group: GroupAlpha, scope: CompositeScope, space: PaintSpace, slot: usize, frame: ScopeFrame, size: ScopeSize, extent: [u32; 2] },
    Cached { group: GroupAlpha, scope: CompositeScope, space: PaintSpace, frame: ScopeFrame, size: ScopeSize, pictures: Pictures },
    Inline { group: GroupAlpha, discard: bool },
}

/// 🗂️ The sized scopes of one surface: the pool and its textures, the programs and the scopes open while their layers are encoded.
#[derive(Default)]
pub(super) struct ScopeCompositor {
    pool: Option<ScopePool>,
    textures: Vec<Option<ScopeTexture>>,
    programs: Option<ScopePrograms>,
    open: Vec<OpenScope>,
    skipped: usize,
    remembered: Vec<(Pictures, bool)>,
    filter_runs: u64,
}

impl ScopeCompositor {
    /// 🔀️ Whether paint is currently redirected or skipped by a sized scope.
    pub(super) fn engaged(&self) -> bool {
        !self.open.is_empty()
    }

    /// ♻️ Forgets the scopes of an abandoned frame.
    pub(super) fn recycle(&mut self) {
        self.open.clear();
        self.skipped = 0;
        if let Some(pool) = self.pool.as_mut() {
            pool.recycle();
        }
    }

    /// 🎞️ Releases every texture the finished frame did not use.
    pub(super) fn end_frame(&mut self) {
        self.remembered.retain(|(_, used)| *used);
        self.remembered.iter_mut().for_each(|(_, used)| *used = false);
        let Some(pool) = self.pool.as_mut() else { return };
        for slot in pool.end_frame() {
            if let Some(texture) = self.textures.get_mut(slot) {
                *texture = None;
            }
        }
    }

    /// 🧹️ Releases every texture, as when the surface changes size.
    pub(super) fn release(&mut self) {
        self.open.clear();
        self.skipped = 0;
        self.textures.clear();
        self.remembered.clear();
        self.pool = None;
    }
}

struct ScopeTarget {
    color: gpu_device::TextureView,
    encoded: gpu_device::TextureView,
    depth: gpu_device::TextureView,
    frame: ScopeFrame,
    logical: [f32; 2],
    offset: [f32; 2],
    dpr: f32,
    clip: Option<ScissorRect>,
}

impl ScopeTarget {
    fn view(&self, space: PaintSpace) -> &gpu_device::TextureView {
        match space { PaintSpace::Linear => &self.color, PaintSpace::Srgb => &self.encoded }
    }

    fn scissor(&self, scissor: ScissorRect) -> ScissorRect {
        target_rect(self.clip.map_or(scissor, |clip| clip.intersect(&scissor)), self.dpr, self.frame)
    }

    /// 🚚️ An instance moved to the target's origin, with every surface coordinate the shader compares against.
    fn moved(&self, instance: &UiInstance) -> UiInstance {
        let [x, y] = self.offset;
        let mut moved = *instance;
        moved.rect[0] -= x;
        moved.rect[1] -= y;
        if moved.clip_ellipse[2] > 0.0 && moved.clip_ellipse[3] > 0.0 {
            moved.clip_ellipse[0] -= x;
            moved.clip_ellipse[1] -= y;
        }
        if (KIND_LOADING_BORDER..=KIND_INTRODUCING_BORDER).contains(&moved.params[2]) && moved.params[3] > 0.5 {
            moved.uv_rect = [moved.uv_rect[0] - x, moved.uv_rect[1] - y, moved.uv_rect[2] - x, moved.uv_rect[3] - y];
        }
        moved
    }
}

struct ParentTarget {
    texture: gpu_device::Texture,
    view: gpu_device::TextureView,
    encoded: gpu_device::TextureView,
    frame: ScopeFrame,
}

/// 📐️ A logical surface rectangle as pixels of the target `frame`.
fn target_rect(rect: ScissorRect, dpr: f32, frame: ScopeFrame) -> ScissorRect {
    let edge = |value: u32, axis: usize| ((value as f32 * dpr - frame.origin[axis]) * frame.scale).round().clamp(0.0, frame.size[axis] as f32) as u32;
    let (left, top) = (edge(rect.x, 0), edge(rect.y, 1));
    let (right, bottom) = (edge(rect.x.saturating_add(rect.w), 0), edge(rect.y.saturating_add(rect.h), 1));
    ScissorRect { x: left, y: top, w: right.saturating_sub(left), h: bottom.saturating_sub(top) }
}

fn shrunk(extent: [u32; 2], factor: u32) -> [u32; 2] {
    [extent[0].div_ceil(factor).max(1), extent[1].div_ceil(factor).max(1)]
}

/// 🔎️ The standard deviations in full target pixels and the shrink factors of a scope's content and shadow pictures.
fn filter_plan(effect: ScopeEffect, pixels: f32) -> ([f32; 2], [u32; 2]) {
    let blur = effect.blur.max(0.0) * pixels;
    let shadow = effect.shadow.map_or(0.0, |shadow| shadow.sigma.max(0.0) * pixels);
    let content = scope_filter_factor(blur, effect.interactive);
    ([blur, shadow], [content, content.max(scope_filter_factor(shadow, effect.interactive))])
}

/// 🔖️ Everything about a filtered picture's resolution: its texels, its filter widths and its shrink factors. Its content and place are the scope's revision.
fn picture_stamp(effect: ScopeEffect, pixels: f32, extent: [u32; 2]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let (sigmas, factors) = filter_plan(effect, pixels);
    (extent, sigmas.map(f32::to_bits), factors).hash(&mut hasher);
    hasher.finish()
}

impl GpuContext {
    fn scope_programs(&mut self) {
        if self.scopes.programs.is_some() {
            return;
        }
        let device = &self.roots.device;
        let visibility = gpu_device::ShaderStages::FRAGMENT;
        let texture = |binding| gpu_device::BindGroupLayoutEntry { binding, visibility, ty: gpu_device::BindingType::Texture { sample_type: gpu_device::TextureSampleType::Float { filterable: true }, view_dimension: gpu_device::TextureViewDimension::D2, multisampled: false }, count: None };
        let layout = device.create_bind_group_layout(&gpu_device::BindGroupLayoutDescriptor {
            label: Some("scope_layout"),
            entries: &[
                gpu_device::BindGroupLayoutEntry { binding: 0, visibility, ty: gpu_device::BindingType::Buffer { ty: gpu_device::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: std::num::NonZeroU64::new(size_of::<Params>() as u64) }, count: None },
                texture(1),
                texture(2),
                texture(3),
                gpu_device::BindGroupLayoutEntry { binding: 4, visibility, ty: gpu_device::BindingType::Sampler(gpu_device::SamplerBindingType::Filtering), count: None },
            ],
        });
        let sampler = device.create_sampler(&gpu_device::SamplerDescriptor { label: Some("scope_sampler"), mag_filter: gpu_device::FilterMode::Linear, min_filter: gpu_device::FilterMode::Linear, ..Default::default() });
        let shader = device.create_shader_module(gpu_device::ShaderModuleDescriptor { label: Some("scope_shader"), source: gpu_device::ShaderSource::Wgsl(include_str!("🎨️.wgsl").into()) });
        let pipeline_layout = device.create_pipeline_layout(&gpu_device::PipelineLayoutDescriptor { label: Some("scope_pipeline_layout"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipeline = |entry: &'static str, format| {
            device.create_render_pipeline(&gpu_device::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                vertex: gpu_device::VertexState { module: &shader, entry_point: Some("vs_main"), buffers: &[], compilation_options: Default::default() },
                fragment: Some(gpu_device::FragmentState { module: &shader, entry_point: Some(entry), targets: &[Some(gpu_device::ColorTargetState { format, blend: None, write_mask: gpu_device::ColorWrites::ALL })], compilation_options: Default::default() }),
                primitive: gpu_device::PrimitiveState::default(),
                depth_stencil: None,
                multisample: gpu_device::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let work = self.color_target_format.remove_srgb_suffix();
        let downsample = pipeline("fs_downsample", work);
        let blur = pipeline("fs_blur", work);
        let composite = pipeline("fs_composite", self.color_target_format);
        let composite_srgb = pipeline("fs_composite_srgb", work);
        self.scopes.programs = Some(ScopePrograms { layout, sampler, downsample, blur, composite, composite_srgb });
    }

    /// 🪣️ A pooled texture of `kind`, created when the pool hands out a fresh slot; `None` when the device refuses it.
    fn scope_texture(&mut self, kind: ScopeTextureKind, size: [u32; 2]) -> Option<usize> {
        let limit = self.roots.device.limits().max_texture_dimension_2d;
        let pool = self.scopes.pool.as_mut()?;
        let (slot, fresh) = pool.acquire(kind, size);
        for evicted in pool.take_evicted() {
            if let Some(texture) = self.scopes.textures.get_mut(evicted) {
                *texture = None;
            }
        }
        if !fresh {
            return Some(slot);
        }
        let side = |wanted: u32| wanted.max(1).div_ceil(SCOPE_TEXTURE_STEP).saturating_mul(SCOPE_TEXTURE_STEP).min(limit);
        let size = [side(size[0]), side(size[1])];
        let format = self.color_target_format;
        let work = format.remove_srgb_suffix();
        let extent = gpu_device::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 };
        let views = [format, work];
        let usage = gpu_device::TextureUsages::RENDER_ATTACHMENT | gpu_device::TextureUsages::TEXTURE_BINDING | gpu_device::TextureUsages::COPY_SRC | gpu_device::TextureUsages::COPY_DST;
        let texture = self.roots.device.texture(&gpu_device::TextureDescriptor { label: Some("scope_color"), size: extent, mip_level_count: 1, sample_count: 1, dimension: gpu_device::TextureDimension::D2, format: work, usage, view_formats: &views }).ok();
        let depth = match kind {
            ScopeTextureKind::Surface => self
                .roots
                .device
                .texture(&gpu_device::TextureDescriptor { label: Some("scope_depth"), size: extent, mip_level_count: 1, sample_count: 1, dimension: gpu_device::TextureDimension::D2, format: self.pipelines.depth_format(), usage: gpu_device::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] })
                .ok()
                .map(|depth| Some(depth.create_view(&gpu_device::TextureViewDescriptor::default()))),
            ScopeTextureKind::Work => Some(None),
        };
        let (Some(texture), Some(depth)) = (texture, depth) else {
            if let Some(pool) = self.scopes.pool.as_mut() {
                pool.release(slot, None);
            }
            return None;
        };
        let view = |format| texture.create_view(&gpu_device::TextureViewDescriptor { label: Some("scope_view"), format: Some(format), dimension: Some(gpu_device::TextureViewDimension::D2), ..Default::default() });
        let built = ScopeTexture { view: view(if kind == ScopeTextureKind::Surface { format } else { work }), raw: view(work), depth, size, texture };
        if self.scopes.textures.len() <= slot {
            self.scopes.textures.resize_with(slot + 1, || None);
        }
        self.scopes.textures[slot] = Some(built);
        Some(slot)
    }

    fn scope_release(&mut self, slot: usize, key: Option<u64>) {
        if let Some(pool) = self.scopes.pool.as_mut() {
            pool.release(slot, key);
        }
    }

    fn scope_painting(&self) -> Option<(usize, ScopeFrame, PaintSpace)> {
        self.scopes.open.iter().rev().find_map(|scope| match scope {
            OpenScope::Painting { slot, frame, space, .. } => Some((*slot, *frame, *space)),
            _ => None,
        })
    }

    /// 🧅️ The target the innermost open scope composites onto and paints inline scopes into.
    fn scope_parent(&self) -> Result<ParentTarget, String> {
        if let Some((slot, frame, _)) = self.scope_painting() {
            let texture = self.scopes.textures.get(slot).and_then(Option::as_ref).ok_or_else(|| "scope texture was missing".to_string())?;
            return Ok(ParentTarget { texture: texture.texture.clone(), view: texture.view.clone(), encoded: texture.raw.clone(), frame });
        }
        let frame = ScopeFrame { origin: [0.0, 0.0], size: [self.width, self.height], scale: 1.0 };
        if let Some(group) = Self::open_group_target(&self.group_targets, self.group_open.len()) {
            return Ok(ParentTarget { texture: group.texture.clone(), view: group.view.clone(), encoded: group.world_encoded_view.clone(), frame });
        }
        let composite = self.composite_color.as_ref().ok_or_else(|| "prepared composite target was missing".to_string())?;
        Ok(ParentTarget { texture: composite.texture.clone(), view: composite.view().clone(), encoded: composite.world_encoded_view().clone(), frame })
    }

    /// 🎯️ Where paint goes now, `None` while a cached or refused mask scope swallows it.
    fn scope_target(&self) -> Result<Option<ScopeTarget>, String> {
        let dpr = self.dpr;
        let mut clip: Option<ScissorRect> = None;
        for scope in self.scopes.open.iter().rev() {
            match scope {
                OpenScope::Cached { .. } | OpenScope::Inline { discard: true, .. } => return Ok(None),
                OpenScope::Inline { group, .. } => clip = Some(clip.map_or(group.bounds, |clip| clip.intersect(&group.bounds))),
                OpenScope::Painting { .. } => break,
            }
        }
        let parent = self.scope_parent()?;
        let (depth, logical) = match self.scope_painting() {
            Some((slot, frame, _)) => {
                let depth = self.scopes.textures.get(slot).and_then(Option::as_ref).and_then(|texture| texture.depth.clone()).ok_or_else(|| "scope depth owner was missing".to_string())?;
                (depth, [frame.size[0] as f32 / (dpr * frame.scale), frame.size[1] as f32 / (dpr * frame.scale)])
            }
            None => (self.depth_view.clone().ok_or_else(|| "prepared depth owner was missing".to_string())?, [self.logical_width, self.logical_height]),
        };
        let offset = [parent.frame.origin[0] / dpr, parent.frame.origin[1] / dpr];
        Ok(Some(ScopeTarget { color: parent.view, encoded: parent.encoded, depth, frame: parent.frame, logical, offset, dpr, clip }))
    }

    /// 🖍️ Paints UI or raster instances into the scope target, moved to its origin.
    pub(super) fn encode_scoped_instances(&mut self, instances: &[UiInstance], raster_key: Option<&str>, space: PaintSpace, scissor: ScissorRect, time_seconds: f32) -> Result<(), String> {
        let Some(target) = self.scope_target()? else { return Ok(()) };
        let scissor = target.scissor(scissor);
        if scissor.w == 0 || scissor.h == 0 {
            return Ok(());
        }
        let moved: Vec<UiInstance> = instances.iter().map(|instance| target.moved(instance)).collect();
        let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("scope_instances") });
        self.pipelines.set_surface_scale(1.0);
        let encoded = self.pipelines.encode_prepared_ui_instances(&self.roots.device, &self.roots.queue, &mut encoder, target.view(space), &target.depth, &mut self.frame_buffers, &self.raster_store, &moved, raster_key, space, Some(scissor), target.logical[0], target.logical[1], time_seconds);
        self.pipelines.set_surface_scale(self.dpr);
        encoded.map_err(str::to_owned)?;
        self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
        Ok(())
    }

    /// 🔺️ Paints one vector triangle into the scope target, moved to its origin.
    fn encode_scoped_triangle(&mut self, triangle: &[VectorVertex], space: PaintSpace, scissor: ScissorRect, time_seconds: f32) -> Result<(), String> {
        let Some(target) = self.scope_target()? else { return Ok(()) };
        let scissor = target.scissor(scissor);
        if scissor.w == 0 || scissor.h == 0 {
            return Ok(());
        }
        let moved: Vec<VectorVertex> = triangle.iter().map(|vertex| VectorVertex { position: [vertex.position[0] - target.offset[0], vertex.position[1] - target.offset[1]], color: vertex.color }).collect();
        let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("scope_triangle") });
        self.pipelines.set_surface_scale(1.0);
        let encoded = self.pipelines.encode_prepared_vector_triangle(&self.roots.device, &self.roots.queue, &mut encoder, target.view(space), &target.depth, &mut self.frame_buffers, &moved, space, Some(scissor), target.logical[0], target.logical[1], time_seconds);
        self.pipelines.set_surface_scale(self.dpr);
        encoded.map_err(str::to_owned)?;
        self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
        Ok(())
    }

    /// 🧭️ Routes one 2D draw scalar of an open scope; world passes have no scoped form.
    pub(super) fn encode_scoped_scalar(&mut self, draw: &DrawList, cursor: DrawMeasureCursor, scissor: Option<ScissorRect>, time_seconds: f32) -> Result<(), String> {
        let surface = ScissorRect { x: 0, y: 0, w: self.logical_width.max(0.0).ceil() as u32, h: self.logical_height.max(0.0).ceil() as u32 };
        let scissor = scissor.unwrap_or(surface);
        match cursor {
            DrawMeasureCursor::LayerUi { layer, item, overlay } => {
                let layer = draw.layers.get(layer).ok_or_else(|| "prepared UI layer cursor was stale".to_string())?;
                let instances = if overlay { &layer.overlay_ui_instances } else { &layer.ui_instances };
                let instance = instances.get(item).ok_or_else(|| "prepared UI scalar cursor was stale".to_string())?;
                self.encode_scoped_instances(std::slice::from_ref(instance), None, layer.space, scissor, time_seconds)
            }
            DrawMeasureCursor::LayerVector { layer, item, overlay } if item % 3 == 2 => {
                let layer = draw.layers.get(layer).ok_or_else(|| "prepared vector layer cursor was stale".to_string())?;
                let vertices = if overlay { &layer.overlay_vector_vertices } else { &layer.vector_vertices };
                let triangle = vertices.get(item - 2..=item).ok_or_else(|| "prepared vector triangle cursor was stale".to_string())?;
                self.encode_scoped_triangle(triangle, layer.space, scissor, time_seconds)
            }
            DrawMeasureCursor::LayerRaster { layer, raster, overlay } => {
                let layer = draw.layers.get(layer).ok_or_else(|| "prepared raster layer cursor was stale".to_string())?;
                let instances = if overlay { &layer.overlay_raster_instances } else { &layer.raster_instances };
                let (key, instance) = instances.get(raster).ok_or_else(|| "prepared raster scalar cursor was stale".to_string())?;
                self.encode_scoped_instances(std::slice::from_ref(instance), Some(key), layer.space, scissor, time_seconds)
            }
            _ => Ok(()),
        }
    }

    /// 🗃️ The remembered filtered picture of a revision, when this frame may show it.
    fn cached_pictures(&mut self, revision: u64, stamp: u64, settling: bool) -> Option<Pictures> {
        let at = self.scopes.remembered.iter().position(|(pictures, _)| pictures.key == Some(revision));
        if scope_picture_use(at.map(|at| self.scopes.remembered[at].0.stamp), stamp, settling) == ScopePictureUse::Filter {
            if let Some(at) = at {
                self.scopes.remembered.swap_remove(at);
            }
            return None;
        }
        let at = at?;
        let pictures = self.scopes.remembered[at].0;
        let pool = self.scopes.pool.as_mut()?;
        let content = pool.cached(revision) == Some(pictures.content.slot);
        let shadow = pictures.shadow.is_none_or(|shadow| pool.cached(revision ^ SHADOW_KEY) == Some(shadow.slot));
        if content && shadow {
            self.scopes.remembered[at].1 = true;
            return Some(pictures);
        }
        self.scopes.remembered.swap_remove(at);
        None
    }

    /// 🧮️ How often a scope's filters ran on this surface.
    pub fn scope_filter_runs(&self) -> u64 {
        self.scopes.filter_runs
    }

    /// 🖼️ Opens the sized scope beginning at `layer`: admits it to the memory budget, reuses its cached picture or clears a texture for it.
    pub(super) fn begin_composite_scope(&mut self, draw: &DrawList, layer: usize, group: GroupAlpha) -> Result<(), String> {
        let swallowed = self.scopes.open.iter().any(|open| matches!(open, OpenScope::Cached { .. } | OpenScope::Inline { discard: true, .. }));
        let Some(scope) = group.scope.filter(|_| !swallowed) else {
            self.scopes.skipped += 1;
            return Ok(());
        };
        let dpr = self.dpr;
        let space = draw.layers.get(layer).map(|layer| layer.space).unwrap_or_default();
        let parent = self.scope_parent()?;
        let cached = scope.effect.is_some() && scope.revision != 0;
        let full = scope_frame(scope.region, dpr, !cached);
        let area = target_rect(group.bounds, dpr, parent.frame);
        let limit = self.roots.device.limits().max_texture_dimension_2d;
        let pool = self.scopes.pool.get_or_insert_with(|| ScopePool::new(SCOPE_BUDGET_BYTES, limit));
        let Some(size) = pool.admit(full.size, [area.w, area.h], scope.effect.is_some()) else {
            self.scopes.open.push(OpenScope::Inline { group, discard: scope.blend.masks() });
            return Ok(());
        };
        let frame = ScopeFrame { origin: full.origin, size: size.texture, scale: size.scale };
        let side = |axis: usize| ((full.size[axis] as f32 * size.scale).ceil() as u32).clamp(1, size.texture[axis]);
        let extent = [side(0), side(1)];
        if let Some(effect) = scope.effect.filter(|_| cached) {
            let stamp = picture_stamp(effect, dpr * size.scale, extent);
            if let Some(pictures) = self.cached_pictures(scope.revision, stamp, scope.settling) {
                let stretched = ScopeFrame { scale: (pictures.content.extent[0] * pictures.content.factor) as f32 / full.size[0] as f32, ..frame };
                self.scopes.open.push(OpenScope::Cached { group, scope, space, frame: stretched, size, pictures });
                return Ok(());
            }
        }
        let Some(slot) = self.scope_texture(ScopeTextureKind::Surface, size.texture) else {
            if let Some(pool) = self.scopes.pool.as_mut() {
                pool.settle(size);
            }
            self.scopes.open.push(OpenScope::Inline { group, discard: scope.blend.masks() });
            return Ok(());
        };
        let texture = self.scopes.textures.get(slot).and_then(Option::as_ref).ok_or_else(|| "scope texture was missing".to_string())?;
        let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("scope_clear") });
        drop(encoder.begin_render_pass(&gpu_device::RenderPassDescriptor {
            label: Some("scope_clear"),
            color_attachments: &[Some(gpu_device::RenderPassColorAttachment { view: &texture.view, resolve_target: None, ops: gpu_device::Operations { load: gpu_device::LoadOp::Clear(gpu_device::Color::TRANSPARENT), store: gpu_device::StoreOp::Store }, depth_slice: None })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        }));
        self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
        self.scopes.open.push(OpenScope::Painting { group, scope, space, slot, frame, size, extent });
        Ok(())
    }

    #[allow(clippy::too_many_arguments, reason = "one argument per binding and attachment of one scope pass")]
    fn scope_pass(&self, pipeline: &gpu_device::RenderPipeline, params: Params, source: &gpu_device::TextureView, backdrop: &gpu_device::TextureView, shadow: &gpu_device::TextureView, target: &gpu_device::TextureView, load: gpu_device::LoadOp<gpu_device::Color>, scissor: ScissorRect) -> Result<(), String> {
        let programs = self.scopes.programs.as_ref().ok_or_else(|| "scope programs were missing".to_string())?;
        let uniform = self.roots.device.create_buffer_init(&gpu_device::util::BufferInitDescriptor { label: Some("scope_params"), contents: bytemuck::bytes_of(&params), usage: gpu_device::BufferUsages::UNIFORM });
        let bind_group = self.roots.device.create_bind_group(&gpu_device::BindGroupDescriptor {
            label: Some("scope_bind_group"),
            layout: &programs.layout,
            entries: &[
                gpu_device::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                gpu_device::BindGroupEntry { binding: 1, resource: gpu_device::BindingResource::TextureView(source) },
                gpu_device::BindGroupEntry { binding: 2, resource: gpu_device::BindingResource::TextureView(backdrop) },
                gpu_device::BindGroupEntry { binding: 3, resource: gpu_device::BindingResource::TextureView(shadow) },
                gpu_device::BindGroupEntry { binding: 4, resource: gpu_device::BindingResource::Sampler(&programs.sampler) },
            ],
        });
        let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("scope_pass") });
        {
            let mut pass = encoder.begin_render_pass(&gpu_device::RenderPassDescriptor {
                label: Some("scope_pass"),
                color_attachments: &[Some(gpu_device::RenderPassColorAttachment { view: target, resolve_target: None, ops: gpu_device::Operations { load, store: gpu_device::StoreOp::Store }, depth_slice: None })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_scissor_rect(scissor.x, scissor.y, scissor.w, scissor.h);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
        Ok(())
    }

    fn scope_views(&self, slot: usize) -> Result<(gpu_device::TextureView, [u32; 2]), String> {
        let texture = self.scopes.textures.get(slot).and_then(Option::as_ref).ok_or_else(|| "scope texture was missing".to_string())?;
        Ok((texture.raw.clone(), texture.size))
    }

    /// 🔎️ Shrinks `source` by `factor` into a new work texture, converting linear stored colour to premultiplied sRGB when `convert`; a scope painted in sRGB already holds it.
    fn scope_downsample(&mut self, source: (usize, [u32; 2]), factor: u32, convert: bool) -> Result<Option<Picture>, String> {
        let extent = shrunk(source.1, factor);
        let Some(slot) = self.scope_texture(ScopeTextureKind::Work, extent) else { return Ok(None) };
        let (from, size) = self.scope_views(source.0)?;
        let (to, _) = self.scope_views(slot)?;
        let params = Params { source: [size[0] as f32, size[1] as f32, source.1[0] as f32, source.1[1] as f32], mode: [factor, u32::from(convert), 0, 0], ..Params::default() };
        let pipeline = self.scopes.programs.as_ref().ok_or_else(|| "scope programs were missing".to_string())?.downsample.clone();
        self.scope_pass(&pipeline, params, &from, &from, &from, &to, gpu_device::LoadOp::Clear(gpu_device::Color::TRANSPARENT), ScissorRect { x: 0, y: 0, w: extent[0], h: extent[1] })?;
        Ok(Some(Picture { slot, extent, factor }))
    }

    /// 🌫️ Blurs a work picture in place with a horizontal and a vertical Gaussian pass; unchanged when no temporary texture is left.
    fn scope_blur(&mut self, picture: Picture, sigma: f32) -> Result<(), String> {
        if sigma <= 0.0 {
            return Ok(());
        }
        let Some(temporary) = self.scope_texture(ScopeTextureKind::Work, picture.extent) else { return Ok(()) };
        let radius = (sigma * 3.0).ceil().min(96.0);
        let pipeline = self.scopes.programs.as_ref().ok_or_else(|| "scope programs were missing".to_string())?.blur.clone();
        for (from, to, direction) in [(picture.slot, temporary, [1.0, 0.0]), (temporary, picture.slot, [0.0, 1.0])] {
            let (source, size) = self.scope_views(from)?;
            let (target, _) = self.scope_views(to)?;
            let params = Params { source: [size[0] as f32, size[1] as f32, picture.extent[0] as f32, picture.extent[1] as f32], filtering: [direction[0], direction[1], sigma, radius], ..Params::default() };
            self.scope_pass(&pipeline, params, &source, &source, &source, &target, gpu_device::LoadOp::Clear(gpu_device::Color::TRANSPARENT), ScissorRect { x: 0, y: 0, w: picture.extent[0], h: picture.extent[1] })?;
        }
        self.scope_release(temporary, None);
        Ok(())
    }

    /// 🌒️ The blurred content and blurred shadow pictures of a painted effect scope.
    fn scope_filter(&mut self, slot: usize, extent: [u32; 2], space: PaintSpace, effect: ScopeEffect, pixels: f32, key: Option<u64>) -> Result<Option<Pictures>, String> {
        let (sigmas, factors) = filter_plan(effect, pixels);
        let stamp = picture_stamp(effect, pixels, extent);
        self.scopes.filter_runs += 1;
        let Some(content) = self.scope_downsample((slot, extent), factors[0], space == PaintSpace::Linear)? else { return Ok(None) };
        self.scope_blur(content, sigmas[0] / factors[0] as f32)?;
        let mut shadow = None;
        if sigmas[1] > 0.0 {
            shadow = self.scope_downsample((content.slot, content.extent), factors[1] / factors[0], false)?.map(|picture| Picture { factor: factors[1], ..picture });
            if let Some(shadow) = shadow {
                self.scope_blur(shadow, sigmas[1] / factors[1] as f32)?;
            }
        }
        Ok(Some(Pictures { content, shadow, key, stamp }))
    }

    /// 🫥️ Blends a finished scope onto its parent inside the scope's bounds: the backdrop is copied aside and the blend's result replaces it, so every blend and mask works on premultiplied sRGB.
    fn scope_composite(&mut self, group: GroupAlpha, scope: CompositeScope, space: PaintSpace, frame: ScopeFrame, painted: Option<(usize, [u32; 2])>, pictures: Option<Pictures>) -> Result<(), String> {
        let parent = self.scope_parent()?;
        let target_space = self.scope_painting().map_or(space, |(_, _, painting)| painting);
        let area = target_rect(group.bounds, self.dpr, parent.frame);
        if area.w == 0 || area.h == 0 {
            return Ok(());
        }
        let Some(backdrop) = self.scope_texture(ScopeTextureKind::Work, [area.w, area.h]) else { return Ok(()) };
        let (backdrop_view, _) = self.scope_views(backdrop)?;
        let copy = self.scopes.textures.get(backdrop).and_then(Option::as_ref).ok_or_else(|| "scope backdrop was missing".to_string())?;
        let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("scope_backdrop") });
        encoder.copy_texture_to_texture(
            gpu_device::TexelCopyTextureInfo { texture: &parent.texture, mip_level: 0, origin: gpu_device::Origin3d { x: area.x, y: area.y, z: 0 }, aspect: gpu_device::TextureAspect::All },
            gpu_device::TexelCopyTextureInfo { texture: &copy.texture, mip_level: 0, origin: gpu_device::Origin3d::ZERO, aspect: gpu_device::TextureAspect::All },
            gpu_device::Extent3d { width: area.w, height: area.h, depth_or_array_layers: 1 },
        );
        self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
        let (slot, extent, factor, linear) = match (pictures, painted) {
            (Some(pictures), _) => (pictures.content.slot, pictures.content.extent, pictures.content.factor, false),
            (None, Some((slot, extent))) => (slot, extent, 1, space == PaintSpace::Linear),
            (None, None) => return Err("scope had no picture".to_string()),
        };
        let (source, size) = self.scope_views(slot)?;
        let texels = frame.scale / factor as f32;
        let step = texels / parent.frame.scale;
        let mut params = Params {
            map: [step, step, (parent.frame.origin[0] - frame.origin[0]) * texels, (parent.frame.origin[1] - frame.origin[1]) * texels],
            source: [size[0] as f32, size[1] as f32, extent[0] as f32, extent[1] as f32],
            backdrop: [area.x as f32, area.y as f32, 0.0, 0.0],
            filtering: [group.alpha, 0.0, 0.0, 0.0],
            mode: [scope.blend as u32, u32::from(linear), u32::from(target_space == PaintSpace::Linear), 0],
            ..Params::default()
        };
        let mut shadow_view = source.clone();
        if let Some((shadow, pictures)) = scope.effect.and_then(|effect| effect.shadow).zip(pictures) {
            let picture = pictures.shadow.unwrap_or(pictures.content);
            let (view, shadow_size) = self.scope_views(picture.slot)?;
            shadow_view = view;
            let relative = factor as f32 / picture.factor as f32;
            params.backdrop[2] = extent[0] as f32 * relative / shadow_size[0] as f32;
            params.backdrop[3] = extent[1] as f32 * relative / shadow_size[1] as f32;
            params.shadow = [shadow.offset[0] * self.dpr * texels, shadow.offset[1] * self.dpr * texels, 1.0, 0.0];
            params.shadow_color = shadow.color;
        }
        let programs = self.scopes.programs.as_ref().ok_or_else(|| "scope programs were missing".to_string())?;
        let (pipeline, target) = match target_space {
            PaintSpace::Linear => (programs.composite.clone(), &parent.view),
            PaintSpace::Srgb => (programs.composite_srgb.clone(), &parent.encoded),
        };
        self.scope_pass(&pipeline, params, &source, &backdrop_view, &shadow_view, target, gpu_device::LoadOp::Load, area)?;
        self.scope_release(backdrop, None);
        Ok(())
    }

    /// 🏁️ Closes the innermost sized scope: filters it, composites it and returns its textures to the pool.
    pub(super) fn end_composite_scope(&mut self) -> Result<(), String> {
        if self.scopes.skipped > 0 {
            self.scopes.skipped -= 1;
            return Ok(());
        }
        let Some(open) = self.scopes.open.pop() else { return Ok(()) };
        match open {
            OpenScope::Inline { .. } => {}
            OpenScope::Cached { group, scope, space, frame, size, pictures } => {
                self.scope_programs();
                self.scope_composite(group, scope, space, frame, None, Some(pictures))?;
                self.scope_retain(pictures);
                if let Some(pool) = self.scopes.pool.as_mut() {
                    pool.settle(size);
                }
            }
            OpenScope::Painting { group, scope, space, slot, frame, size, extent } => {
                self.scope_programs();
                let pictures = match scope.effect {
                    Some(effect) => self.scope_filter(slot, extent, space, effect, self.dpr * frame.scale, (scope.revision != 0).then_some(scope.revision))?,
                    None => None,
                };
                self.scope_composite(group, scope, space, frame, Some((slot, extent)), pictures)?;
                if let Some(pictures) = pictures {
                    if pictures.key.is_some() {
                        self.scopes.remembered.push((pictures, true));
                    }
                    self.scope_retain(pictures);
                }
                self.scope_release(slot, None);
                if let Some(pool) = self.scopes.pool.as_mut() {
                    pool.settle(size);
                }
            }
        }
        Ok(())
    }

    fn scope_retain(&mut self, pictures: Pictures) {
        self.scope_release(pictures.content.slot, pictures.key);
        if let Some(shadow) = pictures.shadow {
            self.scope_release(shadow.slot, pictures.key.map(|key| key ^ SHADOW_KEY));
        }
    }
}
