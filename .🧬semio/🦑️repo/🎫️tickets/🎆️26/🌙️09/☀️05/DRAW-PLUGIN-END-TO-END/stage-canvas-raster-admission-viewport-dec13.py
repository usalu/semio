"""📷 Stage viewport-qualified raster requests before upload admission."""
from hashlib import sha256
import json
from pathlib import Path
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = sys.argv[3] if len(sys.argv) > 3 else "wgpu-mounted-canvas-raster-admission-viewport-dec13"
packed = generated / f"{sys.argv[1]}.zip"
parent_sha = sys.argv[2]

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old, code.count(old))
    return code.replace(old, new, 1)

assert sha(packed.read_bytes()) == parent_sha
with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    edits = {}

    def read(suffix):
        path, = (p for p in manifest["outputs"] if p.endswith(suffix))
        data = source.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path, data.decode()

    path, code = read("📋️draw-list-and-retained-output/🦀️.rs")
    assert "pub fn raster_viewport(" in code and "logical_bits" in code and "scale_bits" in code

    path, code = read("🧱️instance-records-and-clip/🦀️.rs")
    edits[path] = once(code, "impl ScissorRect {\n", """impl ScissorRect {
    /// 📏 Converts a logical clip to the physical scissor set on a render pass.
    pub fn to_physical(self, scale: f32) -> Self {
        if self.w == 0 || self.h == 0 {
            return Self { x: 0, y: 0, w: 0, h: 0 };
        }
        Self {
            x: (self.x as f32 * scale) as u32,
            y: (self.y as f32 * scale) as u32,
            w: ((self.w as f32 * scale).round() as u32).max(1),
            h: ((self.h as f32 * scale).round() as u32).max(1),
        }
    }

""")
    path, code = read("🧱️pipeline-state-and-world-passes/🦀️.rs")
    start = code.index("    if scissor.w == 0", code.index("pub fn physical_scissor_rect"))
    end = code.index("\n}", start)
    edits[path] = code[:start] + "    scissor.to_physical(scale)" + code[end:]

    path, code = read("🖊️draw-list-queries-and-push/🦀️.rs")
    anchor = "    pub fn push_scissor(&mut self, rect: semio_ui_theme::geometry::Rect) {"
    edits[path] = once(code, anchor, """    /// 🖼️ Checks image coverage before requesting raster allocation or transfer.
    pub fn raster_may_request(&self, rect: [f32; 4], affine: Option<[f32; 6]>) -> bool {
        if self.has_empty_scissor() {
            return false;
        }
        let Some(viewport) = self.raster_viewport() else { return true };
        let logical = viewport.logical_bits.map(f32::from_bits);
        let [width, height] = viewport.physical;
        let clip = match (self.scissor_stack.last(), self.clip_stack.is_empty()) {
            (Some(scissor), true) => {
                let surface = ScissorRect { x: 0, y: 0, w: logical[0] as u32, h: logical[1] as u32 };
                scissor.intersect(&surface).to_physical(f32::from_bits(viewport.scale_bits))
            }
            _ => ScissorRect { x: 0, y: 0, w: width, h: height },
        };
        let instance = match affine {
            Some(matrix) => UiInstance::raster_affine(rect, [0.0; 4], 1.0, matrix),
            None => UiInstance::raster(rect, [0.0; 4], 1.0),
        };
        instance.raster_may_cover(clip, logical, viewport.physical)
    }

""" + anchor)

    path, code = read("🖼️scene-nodes-and-image-upload/🦀️.rs")
    code = once(code, '        .filter(|src| src.starts_with("data:") && !ctx.draw.has_empty_scissor())',
                '        .filter(|src| src.starts_with("data:"))')
    anchor = "            use std::borrow::Cow;"
    code = once(code, anchor, """            let image = layer.image.as_ref();
            let width = image.and_then(|image| image.width).or((layer.width != 0.0).then_some(layer.width)).unwrap_or(CANVAS_SCENE_IMAGE_EXTENT);
            let height = image.and_then(|image| image.height).or((layer.height != 0.0).then_some(layer.height)).unwrap_or(CANVAS_SCENE_IMAGE_EXTENT);
            let rect = [0.0, 0.0, width as f32, height as f32];
            let matrix = map.0.map(|value| value as f32);
            let uv = [0.0, 0.0, 1.0, 1.0];
            if !ctx.draw.raster_may_request(rect, Some(matrix)) {
                return Ok(());
            }
""" + anchor)
    begin = code.index("                let image = layer.image.as_ref();", code.index("let raster_result"))
    end = code.index("\n            }", begin)
    replacement = """                layer_order.quad(ctx.draw);
                ctx.draw.push_raster_quad_affine(&key, rect, uv, opacity, matrix);"""
    edits[path] = code[:begin] + replacement + code[end:]

    path, code = read("🔷️shape-fills-and-render/🦀️.rs")
    begin = """            if let Some(data_url) = layer.data_url.as_deref()
                .filter(|src| src.starts_with("data:") && !ctx.draw.has_empty_scissor()) {"""
    projection = """                let (sx, sy) = viewport.world_to_screen(layer.x as f32, layer.y as f32, inner);
                let width = (layer.width as f32 * viewport.zoom).max(1.0);
                let height = (layer.height as f32 * viewport.zoom).max(1.0);
                let rect = [sx, sy, width, height];
                let uv = [0.0, 0.0, 1.0, 1.0];
                if !ctx.draw.raster_may_request(rect, None) {
                    continue;
                }
"""
    line = """            if let Some(data_url) = layer.data_url.as_deref().filter(|src| src.starts_with("data:")) {
"""
    ordinary = """                if let Some(key) = queue_canvas_image_upload(&scene.host_id, &layer.id, data_url) {
                    let (sx, sy) = viewport.world_to_screen(layer.x as f32, layer.y as f32, inner);
                    let w = layer.width as f32 * viewport.zoom;
                    let h = layer.height as f32 * viewport.zoom;
                    order.quad(ctx.draw);
                    ctx.draw.push_raster_quad(&key, [sx, sy, w.max(1.0), h.max(1.0)], [0.0, 0.0, 1.0, 1.0], opacity);
                }"""
    ordinary_out = """                if let Some(key) = queue_canvas_image_upload(&scene.host_id, &layer.id, data_url) {
                    order.quad(ctx.draw);
                    ctx.draw.push_raster_quad(&key, rect, uv, opacity);
                }"""
    prepared = """                { let key = requests.collect(&scene.host_id, &layer.id, data_url).map_err(CanvasCandidatePaintError::Raster)?;
                    let (sx, sy) = viewport.world_to_screen(layer.x as f32, layer.y as f32, inner);
                    let w = layer.width as f32 * viewport.zoom;
                    let h = layer.height as f32 * viewport.zoom;
                    order.quad(ctx.draw);
                    ctx.draw.push_raster_quad(&key, [sx, sy, w.max(1.0), h.max(1.0)], [0.0, 0.0, 1.0, 1.0], opacity);
                }"""
    prepared_out = """                let key = requests.collect(&scene.host_id, &layer.id, data_url).map_err(CanvasCandidatePaintError::Raster)?;
                order.quad(ctx.draw);
                ctx.draw.push_raster_quad(&key, rect, uv, opacity);"""
    code = once(code, begin + "\n" + ordinary, line + projection + ordinary_out)
    edits[path] = once(code, begin + "\n" + prepared, line + projection + prepared_out)

    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_sha}}
    final["outputs"] = {**manifest["outputs"], **{path: sha(code.encode()) for path, code in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for path in sorted(final["outputs"]):
            value = edits[path].encode() if path in edits else source.read("tree/" + path)
            assert sha(value) == final["outputs"][path]
            archive.writestr(ZipInfo("tree/" + path), value, compress_type=ZIP_DEFLATED)
print(name, sha(result.read_bytes()), len(edits))
