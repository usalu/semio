"""📐 Stage raster submission culling against the exact physical scissor and GPU projection."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-viewport-dec13"
parent = "wgpu-mounted-canvas-empty-raster-scissor-dec13"
parent_sha = "5a107254c5240a855ad6ea29a1064707cdef5cf88da47804618a1467f3b45780"
packed = generated / (parent + ".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old, code.count(old))
    return code.replace(old, new, 1)

geometry = """    /// 📐 Tests physical coverage conservatively using the same logical projection as the UI vertex shader.
    pub fn raster_may_cover(&self, clip: ScissorRect, logical: [f32; 2], target: [u32; 2]) -> bool {
        if clip.w == 0 || clip.h == 0 {
            return false;
        }
        let [x, y, w, h] = self.rect;
        let (horizontal, vertical) = match self.params[2] {
            KIND_RASTER => ([w, 0.0], [0.0, h]),
            KIND_AFFINE_RASTER => ([w, h], [self.params[0], self.params[1]]),
            _ => return true,
        };
        let origins = [x, y];
        let starts = [clip.x, clip.y];
        let extents = [clip.w, clip.h];
        let ends = [u64::from(clip.x) + u64::from(clip.w), u64::from(clip.y) + u64::from(clip.h)];
        if ends.into_iter().zip(target).any(|(end, limit)| end > u64::from(limit)) {
            return true;
        }
        let coverage = [0, 1].map(|axis| raster_axis_may_cover(
            [origins[axis], horizontal[axis], vertical[axis]],
            logical[axis], target[axis], starts[axis], extents[axis],
        ));
        match coverage {
            [Some(x), Some(y)] => x && y,
            _ => true,
        }
    }

"""
axis = """/// 🧮 Expands the projected interval for vertex arithmetic and viewport rounding, including cancellation.
fn raster_axis_may_cover(terms: [f32; 3], logical: f32, target: u32, start: u32, extent: u32) -> Option<bool> {
    if !logical.is_finite() || logical <= 0.0 || terms.iter().any(|term| !term.is_finite()) {
        return None;
    }
    let [origin, horizontal, vertical] = terms.map(f64::from);
    let absolute_sum = origin.abs() + horizontal.abs() + vertical.abs();
    let logical = f64::from(logical);
    if absolute_sum > f64::from(f32::MAX) / 2.0 || absolute_sum / logical > f64::from(f32::MAX) / 4.0 {
        return None;
    }
    let target = f64::from(target);
    let ratio = target / logical;
    let padding = 1.0 + 8.0 * f64::from(f32::EPSILON) * (absolute_sum * ratio + target);
    let first = (origin + horizontal.min(0.0) + vertical.min(0.0)) * ratio;
    let last = (origin + horizontal.max(0.0) + vertical.max(0.0)) * ratio;
    Some(last + padding >= f64::from(start) && first - padding <= f64::from(start) + f64::from(extent))
}

"""
guard_line = """                if scissor.is_some_and(|clip| {
                    !instance.raster_may_cover(self.pipelines.physical_scissor(clip), [width, height], [self.width, self.height])
                }) {
                    return Ok(());
                }
"""
assert sha(packed.read_bytes()) == parent_sha
edits = {}
with ZipFile(packed) as source, ZipFile(generated / (parent + "-final-dependencies-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]

    def read(suffix):
        path, = (p for p in guard["effective"] if p.endswith(suffix))
        baseline = guard["effective"][path]["sha256"]
        if path in manifest["bases"]:
            assert manifest["bases"][path] == baseline
            data = source.read("tree/" + path)
            assert sha(data) == manifest["outputs"][path]
        else:
            data = capture.read("peer/" + baseline)
            assert sha(data) == baseline
        return path, baseline, data.decode()

    path, baseline, code = read("🧱️instance-records-and-clip/🦀️.rs")
    code = once(code, "    fn affine(mut self", geometry + "    fn affine(mut self")
    code = once(code, "#[repr(C)]\n#[derive(Clone, Copy, Debug, Pod, Zeroable)]\npub struct VectorVertex", axis + "#[repr(C)]\n#[derive(Clone, Copy, Debug, Pod, Zeroable)]\npub struct VectorVertex")
    edits[path] = baseline, code

    path, baseline, code = read("🧱️pipeline-state-and-world-passes/🦀️.rs")
    edits[path] = baseline, once(code, "pub(super) fn physical_scissor(&self", "pub fn physical_scissor(&self")

    path, baseline, code = read("🖍️draw-scalar-encoding-and-raster-delegates/🦀️.rs")
    before = '                let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("prepared_raster_scalar") });'
    edits[path] = baseline, once(code, before, guard_line + before)

    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_sha}}
    final["bases"] = {**manifest["bases"], **{path: base for path, (base, _) in edits.items()}}
    final["outputs"] = {**manifest["outputs"], **{path: sha(code.encode()) for path, (_, code) in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for path in sorted(final["outputs"]):
            value = edits[path][1].encode() if path in edits else source.read("tree/" + path)
            assert sha(value) == final["outputs"][path]
            archive.writestr(ZipInfo("tree/" + path), value, compress_type=ZIP_DEFLATED)
print(name, sha(result.read_bytes()), len(edits))
