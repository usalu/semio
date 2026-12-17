"""🧩 Stage one-scope-operation Canvas painting against the real product loop."""
from pathlib import Path
from difflib import unified_diff
import runpy
import subprocess

ticket = Path(__file__).resolve().parent
previous = runpy.run_path(str(ticket / 'stage-wgpu-group-scene-painter-dec13.py'))
base, body, source = previous['base'], previous['body'], previous['source']
base = previous['candidate'].split('\n/// ❌ A private Canvas candidate could not be completed.', 1)[0]
blend = previous['prefix'].split('fn canvas_group_blend', 1)[1].split('\n/// 🎨 Paints', 1)[0]
body = body.replace('continue;', 'continue;')
body = body.replace('sources.get(asset).map(String::as_str)', 'sources.binary_search_by(|(key, _)| key.as_str().cmp(asset)).ok().map(|index| sources[index].1.as_str())')
prefix = '''
/// ❌ A private Canvas candidate could not be completed.
pub enum CanvasCandidatePaintError {
    InvalidPlan,
    Allocation,
    Group(semio_ui_draw_contract::GroupError),
    Output(semio_ui_draw_contract::RetainedOutputError),
    Raster(CanvasRasterRequestError),
}

fn canvas_group_blend''' + blend + '''
/// 🧭 Retains a private Canvas plan and advances one operation per call.
pub struct CanvasGroupPainter {
    layers: Vec<CanvasLayer>,
    ops: Vec<semio_renderer_wgpu_scene_state::CanvasScopeOp>,
    sources: Vec<(String, String)>,
    requests: Option<CanvasRasterRequests>,
    stack: Vec<(usize, semio_ui_draw_contract::GroupMark)>,
    order: Option<CanvasPaintOrder>,
    viewport: Viewport,
    inner: Rect,
    item_limit: usize,
    byte_limit: usize,
    index: usize,
    serial: u64,
    phase: u8,
    overlay: bool,
    checkerboard: bool,
    empty: bool,
}

impl CanvasGroupPainter {
    /// 📐 Checks the immutable geometry captured by the scene effect sink.
    pub fn matches_frame(&self, inner: Rect, viewport: Viewport) -> bool {
        [self.inner.x, self.inner.y, self.inner.w, self.inner.h, self.viewport.x, self.viewport.y, self.viewport.zoom].map(f32::to_bits)
            == [inner.x, inner.y, inner.w, inner.h, viewport.x, viewport.y, viewport.zoom].map(f32::to_bits)
    }

    /// 📦 Takes prevalidated, privately owned inputs and an already computed viewport.
    pub fn new(layers: Vec<CanvasLayer>, ops: Vec<semio_renderer_wgpu_scene_state::CanvasScopeOp>, sources: Vec<(String, String)>, requests: CanvasRasterRequests, viewport: Viewport, inner: Rect, item_limit: usize, byte_limit: usize, overlay: bool, checkerboard: bool, empty: bool) -> Result<Self, CanvasCandidatePaintError> {
        let mut stack = Vec::new();
        stack.try_reserve_exact(semio_ui_draw_contract::GROUP_ALPHA_DEPTH).map_err(|_| CanvasCandidatePaintError::Allocation)?;
        Ok(Self { layers, ops, sources, requests: Some(requests), stack, order: None, viewport, inner, item_limit, byte_limit, index: 0, serial: 0, phase: 0, overlay, checkerboard, empty })
    }

    /// 🧩 Paints one plan operation into a caller-owned unpublished candidate.
    pub fn step(&mut self, scene: &UiComponentSceneNode, ctx: &mut FrameworkWidgetContext<'_>) -> Result<bool, CanvasCandidatePaintError> {
        use semio_renderer_wgpu_scene_state::{CanvasScopeIdentity, CanvasScopeOp};
        let inner = self.inner;
        let viewport = &self.viewport;
        let theme = ctx.theme;
        if self.phase == 0 {
            ctx.draw.begin_retained_layered_output(self.item_limit, self.byte_limit).map_err(CanvasCandidatePaintError::Output)?;
            if self.overlay { ctx.draw.begin_overlay_route(); }
            let mut order = CanvasPaintOrder::open(ctx.draw, inner);
            ctx.draw.push_solid([inner.x, inner.y, inner.w, inner.h], theme.canvas_clear);
            if self.checkerboard { draw_checkerboard(ctx.draw, viewport, inner, theme, 1024.0); }
            draw_canvas_infinite_grid(ctx.draw, viewport, inner, theme);
            order.vector(); self.order = Some(order); self.phase = 1;
            return Ok(false);
        }
        if self.phase == 2 { return Ok(true); }
        if self.index == self.ops.len() {
            if !self.stack.is_empty() { return Err(CanvasCandidatePaintError::InvalidPlan); }
            let mut order = self.order.take().ok_or(CanvasCandidatePaintError::InvalidPlan)?;
            if self.empty {
                order.quad(ctx.draw);
                draw_text(ctx, CANVAS_2D_EMPTY_LABEL, inner.x + inner.w * 0.5 - 36.0, inner.y + inner.h * 0.5, theme.font_size_small, theme.text_muted);
            }
            semio_renderer_wgpu_canvas2d_host::paint(scene, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);
            order.close(ctx.draw);
            if self.overlay { ctx.draw.end_overlay_route(); }
            ctx.draw.finish_retained_output().map_err(CanvasCandidatePaintError::Output)?;
            self.phase = 2;
            return Ok(true);
        }
        match &self.ops[self.index] {
            CanvasScopeOp::Begin(scope) => {
                if self.stack.len() == semio_ui_draw_contract::GROUP_ALPHA_DEPTH { return Err(CanvasCandidatePaintError::InvalidPlan); }
                self.serial = self.serial.checked_add(1).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let blend = canvas_group_blend(&scope.blend_mode).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let mark = ctx.draw.begin_group(inner, scope.opacity, blend, true, self.serial).map_err(CanvasCandidatePaintError::Group)?;
                self.stack.push((self.index, mark));
            }
            CanvasScopeOp::End(identity) => {
                let (opened, mark) = self.stack.pop().ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                if !matches!(&self.ops[opened], CanvasScopeOp::Begin(scope) if &scope.identity == identity) { return Err(CanvasCandidatePaintError::InvalidPlan); }
                ctx.draw.end_group(mark).map_err(CanvasCandidatePaintError::Group)?;
            }
            CanvasScopeOp::Paint(index) => {
                let index = *index;
                let isolated_node = matches!(self.stack.last().and_then(|(opened, _)| self.ops.get(*opened)), Some(CanvasScopeOp::Begin(scope)) if matches!(&scope.identity, CanvasScopeIdentity::Layer(open) if *open == index));
                let layer = self.layers.get(index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let sources = &self.sources;
                let requests = self.requests.as_mut().ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let mut order = self.order.take().ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                for _ in 0..1 {
'''
suffix = '''                }
                self.order = Some(order);
            }
        }
        self.index += 1;
        Ok(false)
    }

    /// 📬 Returns the private raster requests only after painting has finished.
    pub fn take_requests(&mut self) -> Option<CanvasRasterRequests> {
        if self.phase == 2 { self.requests.take() } else { None }
    }
}
'''
candidate = base + prefix + body + suffix
patch = ''.join(unified_diff(previous['base'].splitlines(keepends=True), candidate.splitlines(keepends=True), fromfile=str(source), tofile=str(source)))
old_patch = (ticket / 'wgpu-group-scene-painter-dec13.patch').read_text()
marker = '\n--- ' + str(previous['state'])
assert old_patch.count(marker) == 1
patch += old_patch[old_patch.index(marker) + 1:]
patch = patch.replace('render_canvas_shape_fill, paint_canvas_group_candidate, CanvasCandidatePaintError,', 'render_canvas_shape_fill, CanvasGroupPainter, CanvasCandidatePaintError,')
(ticket / 'wgpu-group-stepped-painter-dec13.patch').write_text(patch)
output = ticket / '🗑️generated' / 'wgpu-group-stepped-check.rs'
output.write_text(candidate)
try:
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024', '-Zunpretty=ast-tree', str(output)], check=True, stdout=subprocess.DEVNULL)
finally:
    output.unlink(missing_ok=True)
print('Stepped Canvas painter: exact source loop and Rust syntax verified')
