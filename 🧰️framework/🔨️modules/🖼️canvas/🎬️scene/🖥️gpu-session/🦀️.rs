//! 🖥️ The browser canvas session: WebGPU surface bring-up, resize, detach and the frame render that blits a `Scene` onto the attached canvas, and the same scenes on a 2D canvas where the browser has no graphics device.

// #region 🔖️GpuSession
use super::canvas_2d_session::Canvas2dSession;
use super::renderer::vello_backend::{util, vello, wgpu};
use super::frame_gate::RevisionCache;
use super::{Color, Scene};
pub use wasm_bindgen::prelude::JsValue;
pub use web_sys::HtmlCanvasElement;

struct RetainedTexture { texture: wgpu::Texture, handle: vello::peniko::ImageData, width: u32, height: u32, uploaded: Option<u64> }

#[derive(Default)]
pub struct CanvasGpuSession {
    #[allow(dead_code, reason = "Retains canvas for the WebGPU surface lifetime.")]
    canvas: Option<HtmlCanvasElement>,
    render_ctx: Option<util::RenderContext>,
    renderer: Option<vello::Renderer>,
    surface: Option<util::RenderSurface<'static>>,
    backend_scene: RevisionCache<vello::Scene>,
    flat: Option<Canvas2dSession>,
    retained: Option<RetainedTexture>,
}

/// 🔌️ Owned admission result for attaching the Canvas GPU backend.
pub struct CanvasAttachSession(CanvasGpuSession);

impl CanvasGpuSession {
    pub fn gpu_ready(&self) -> bool {
        self.surface.is_some() || self.flat.is_some()
    }

    /// 🆕️ WebGPU surface bring-up; returns `String` (not `CanvasError`) because every call site is a wasm-bindgen boundary fn that immediately erases the error into a `JsValue` for JS — see `render_frame` below for the same convention.
    ///
    /// The adapter is acquired BEFORE the canvas is touched, and that order is the contract, not
    /// a preference: `Instance::create_surface` binds a `webgpu` context to the element, a canvas
    /// admits exactly one context kind for its whole life, and a bring-up that binds the context
    /// and only then discovers there is no adapter leaves an element on which the deviceless 2D
    /// fallback can never paint either. Measured on a headless browser, which exposes
    /// `navigator.gpu` and hands out no adapter: `No available adapters` followed by a node-graph
    /// canvas whose `getContext("2d")` was null for the rest of the session.
    pub async fn create_canvas_surface(canvas: HtmlCanvasElement, pw: u32, ph: u32) -> Result<CanvasAttachSession, String> {
        let mut render_ctx = util::RenderContext::new();
        if render_ctx.device(None).await.is_none() {
            return Err("no WebGPU adapter".to_string());
        }
        let surface = render_ctx.create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()), pw, ph, wgpu::PresentMode::AutoVsync).await.map_err(|err| format!("{err:?}"))?;
        let dev = &render_ctx.devices[surface.dev_id].device;
        let renderer =
            vello::Renderer::new(dev, vello::RendererOptions { use_cpu: false, antialiasing_support: vello::AaSupport::area_only(), num_init_threads: std::num::NonZeroUsize::new(1), pipeline_cache: None }).map_err(|err| format!("{err:?}"))?;
        Ok(CanvasAttachSession(Self { canvas: Some(canvas), render_ctx: Some(render_ctx), renderer: Some(renderer), surface: Some(surface), backend_scene: RevisionCache::default(), flat: None, retained: None }))
    }

    /// 🪂️ Draws with WebGPU where the browser hands out an adapter and on the plain 2D canvas everywhere else, so no surface stays empty.
    pub async fn open_canvas(canvas: HtmlCanvasElement, pw: u32, ph: u32) -> Result<CanvasAttachSession, String> {
        let refusal = if browser_has_webgpu() {
            match Self::create_canvas_surface(canvas.clone(), pw, ph).await {
                Ok(admission) => return Ok(admission),
                Err(refusal) => refusal,
            }
        } else {
            "no WebGPU adapter".to_string()
        };
        let flat = Canvas2dSession::new(canvas).map_err(|_| refusal)?;
        flat.resize_surface(pw, ph);
        Ok(CanvasAttachSession(Self { flat: Some(flat), ..Self::default() }))
    }

    pub fn finish_attach(&mut self, admission: CanvasAttachSession) {
        *self = admission.0;
    }

    pub fn resize_surface(&mut self, pw: u32, ph: u32) {
        if let Some(flat) = self.flat.as_ref() {
            flat.resize_surface(pw, ph);
        }
        if let (Some(surface), Some(render_ctx)) = (self.surface.as_mut(), self.render_ctx.as_mut()) {
            let cur_w = surface.config.width;
            let cur_h = surface.config.height;
            if cur_w != pw || cur_h != ph {
                render_ctx.resize_surface(surface, pw, ph);
            }
        }
    }

    pub fn detach(&mut self) {
        if let (Some(renderer), Some(retained)) = (self.renderer.as_mut(), self.retained.take()) { renderer.unregister_texture(retained.handle); }
        self.canvas = None;
        self.render_ctx = None;
        self.renderer = None;
        self.surface = None;
        self.flat = None;
        self.backend_scene.clear();
    }

    /// 🖼️ Submits `scene` to the surface and answers whether a frame was presented (`false`: no surface yet, occluded or timed out, so the caller stays dirty). The replayed `vello::Scene` is built once per `revision` and reused across surface retries and re-presents of the same revision.
    pub fn render_frame(&mut self, revision: u64, scene: &Scene, clear_color: Color) -> Result<bool, JsValue> {
        if let Some(flat) = self.flat.as_mut() {
            return flat.render_frame(scene, clear_color, 1.0).map(|()| true);
        }
        for _attempt in 0..3u8 {
            let (surface, renderer, render_ctx) = match (self.surface.as_mut(), self.renderer.as_mut(), self.render_ctx.as_mut()) {
                (Some(s), Some(r), Some(rc)) => (s, r, rc),
                _ => return Ok(false),
            };
            let dh = &render_ctx.devices[surface.dev_id];
            let pw = surface.config.width.max(1);
            let ph = surface.config.height.max(1);
            let params = vello::RenderParams { base_color: clear_color.to_peniko(), width: pw, height: ph, antialiasing_method: vello::AaConfig::Area };
            let image = scene.retained_image();
            let resized = match (self.retained.as_ref(), image) {
                (Some(held), Some(image)) => held.width != image.width() || held.height != image.height(),
                (None, None) => false,
                _ => true,
            };
            if resized {
                if let Some(held) = self.retained.take() { renderer.unregister_texture(held.handle); }
                self.backend_scene.clear();
                if let Some(image) = image {
                    let extent = wgpu::Extent3d { width: image.width(), height: image.height(), depth_or_array_layers: 1 };
                    if extent.width == 0 || extent.height == 0 { return Err(JsValue::from_str("retained image has zero extent")); }
                    let texture = dh.device.create_texture(&wgpu::TextureDescriptor { label: Some("retained composite"), size: extent, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST, view_formats: &[] });
                    let handle = renderer.register_texture(texture.clone());
                    self.retained = Some(RetainedTexture { texture, handle, width: extent.width, height: extent.height, uploaded: None });
                }
            }
            if let (Some(image), Some(held)) = (image, self.retained.as_mut()) {
                let (id, pixels) = image.texture_source();
                if held.uploaded != Some(id) {
                    let row = held.width.checked_mul(4).ok_or_else(|| JsValue::from_str("retained image extent overflow"))?;
                    let expected = (row as usize).checked_mul(held.height as usize).ok_or_else(|| JsValue::from_str("retained image extent overflow"))?;
                    if pixels.len() != expected { return Err(JsValue::from_str("retained image byte length mismatch")); }
                    dh.queue.write_texture(wgpu::TexelCopyTextureInfo { texture: &held.texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All }, pixels, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(held.height) }, wgpu::Extent3d { width: held.width, height: held.height, depth_or_array_layers: 1 });
                    renderer.mark_override_image_dirty(&held.handle);
                    held.uploaded = Some(id);
                }
            }
            let handle = self.retained.as_ref().map(|held| &held.handle);
            let vello_scene = self.backend_scene.get_or_build(revision, || scene.vello_scene_with_retained(handle));
            renderer.render_to_texture(&dh.device, &dh.queue, vello_scene, &surface.target_view, &params).map_err(|err| JsValue::from_str(&format!("{err:?}")))?;

            let surface_tex = match surface.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(frame) | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                wgpu::CurrentSurfaceTexture::Outdated => {
                    surface.surface.configure(&dh.device, &surface.config);
                    continue;
                }
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => return Ok(false),
                wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Validation => {
                    return Err(JsValue::from_str("surface lost or validation error"));
                }
            };
            let view = surface_tex.texture.create_view(&wgpu::TextureViewDescriptor::default());
            let mut encoder = dh.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("canvas_surface_blit") });
            surface.blitter.copy(&dh.device, &mut encoder, &surface.target_view, &view);
            dh.queue.submit(std::iter::once(encoder.finish()));
            surface_tex.present();
            let _ = dh.device.poll(wgpu::PollType::Poll).ok();
            return Ok(true);
        }
        Ok(false)
    }
}

/// 🔎️ Whether the browser has a WebGPU entry at all.
pub fn browser_has_webgpu() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("navigator"))
        .and_then(|navigator| js_sys::Reflect::get(&navigator, &JsValue::from_str("gpu")))
        .is_ok_and(|gpu| !gpu.is_null() && !gpu.is_undefined())
}
// #endregion 🔖️GpuSession
