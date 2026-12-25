#!/usr/bin/env bash
# usage: many-objects-bench.sh <three package folder>   frame time of 1,000 and 5,000 boxes in headless Chrome under three ways of drawing
set -e
out=$(mktemp -d); cp "$1/build/three.module.min.js" "$1/build/three.core.min.js" "$out/"
cat > "$out/bench.html" <<'HTML'
<!doctype html><meta charset="utf-8"><pre id="out">running</pre><script type="module">
import * as THREE from "./three.module.min.js";
const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setSize(1600, 1000);
const gl = renderer.getContext(), pixel = new Uint8Array(4), rows = [];
const info = gl.getExtension("WEBGL_debug_renderer_info");
rows.push(info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : "unknown renderer");
const camera = new THREE.PerspectiveCamera(45, 1.6, 0.1, 2000);
const surface = new THREE.MeshStandardMaterial(), line = new THREE.LineBasicMaterial({ color: 0x202020 });
const box = new THREE.BoxGeometry(1, 1, 1), edges = new THREE.EdgesGeometry(box);
const place = (count, index) => { const side = Math.ceil(Math.sqrt(count)); return [(index % side) * 2 - side, Math.floor(index / side) * 2 - side, 0]; };
const repeat = (geometry, count) => {
  const source = geometry.index ? geometry.toNonIndexed() : geometry, from = source.attributes.position.array, normals = source.attributes.normal?.array;
  const positions = new Float32Array(from.length * count), normal = normals && new Float32Array(from.length * count);
  for (let index = 0; index < count; index += 1) {
    const at = place(count, index);
    for (let vertex = 0; vertex < from.length; vertex += 3) for (let axis = 0; axis < 3; axis += 1) positions[index * from.length + vertex + axis] = from[vertex + axis] + at[axis];
    if (normal) normal.set(normals, index * from.length);
  }
  const merged = new THREE.BufferGeometry();
  merged.setAttribute("position", new THREE.BufferAttribute(positions, 3));
  if (normal) merged.setAttribute("normal", new THREE.BufferAttribute(normal, 3));
  return merged;
};
const scenes = {
  "a node per object": (scene, count) => { for (let index = 0; index < count; index += 1) { const mesh = new THREE.Mesh(box, surface), outline = new THREE.LineSegments(edges, line); mesh.position.set(...place(count, index)); outline.position.copy(mesh.position); scene.add(mesh, outline); } },
  "merged chunks": (scene, count) => scene.add(new THREE.Mesh(repeat(box, count), surface), new THREE.LineSegments(repeat(edges, count), line)),
};
for (const count of [1000, 5000]) for (const [name, fill] of Object.entries(scenes)) {
  const scene = new THREE.Scene();
  scene.add(new THREE.AmbientLight(0xffffff, 1), new THREE.DirectionalLight(0xffffff, 1));
  const built = performance.now();
  fill(scene, count);
  const radius = Math.ceil(Math.sqrt(count)) * 2.4;
  const frame = (step) => { camera.position.set(Math.cos(step / 20) * radius, Math.sin(step / 20) * radius, radius * 0.7); camera.up.set(0, 0, 1); camera.lookAt(0, 0, 0); renderer.render(scene, camera); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel); };
  frame(0);
  const first = performance.now() - built;
  for (let step = 0; step < 10; step += 1) frame(step);
  const start = performance.now();
  for (let step = 0; step < 90; step += 1) frame(step);
  const each = (performance.now() - start) / 90;
  rows.push(`${count} boxes, ${name}: ${each.toFixed(1)} ms per frame (${Math.min(60, 1000 / each).toFixed(0)} fps at 60 Hz), ${renderer.info.render.calls} draw calls, first frame after ${first.toFixed(0)} ms`);
}
document.getElementById("out").textContent = rows.join("\n");
document.title = "done";
</script>
HTML
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --use-angle=metal --allow-file-access-from-files --user-data-dir="$out/profile" --virtual-time-budget=600000 --dump-dom "file://$out/bench.html" 2>/dev/null | sed -n '/<pre id="out">/,/<\/pre>/p' | sed 's/<[^>]*>//g'
rm -rf "$out"
