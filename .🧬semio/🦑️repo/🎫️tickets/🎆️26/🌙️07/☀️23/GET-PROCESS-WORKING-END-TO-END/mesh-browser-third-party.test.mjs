// 🧪 Check replay fixtures with Three.js and execute the authored preview assertions.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { OBJLoader } from "three/addons/loaders/OBJLoader.js";
import { STLLoader } from "three/addons/loaders/STLLoader.js";

const cases = JSON.parse(readFileSync(new URL("./process-actions-machines-import.json", import.meta.url)));
for (const fmt of ["obj", "stl"]) for (const capability of ["cut", "drill"]) {
  const steps = cases.filter(s => s.name.startsWith(`I-mesh-${fmt}-${capability}`));
  const file = steps.find(s => s.files).files.paths[0];
  const bytes = readFileSync(new URL(file, import.meta.url));
  const geometry = fmt === "obj" ? new OBJLoader().parse(bytes.toString()).children[0].geometry : new STLLoader().parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
  geometry.computeBoundingBox();
  const size = geometry.boundingBox.max.clone().sub(geometry.boundingBox.min);
  assert.ok(Math.abs(size.x * size.y * size.z - 0.045 * 0.045 * 0.02) < 1e-10);
  assert.equal(geometry.attributes.position.count, 36);
  const js = steps.find(s => s.name.includes("adds one step")).js;
  const guard = js.match(/h\.ok\((Number\.isFinite\(b\.vol\).*?!a\.preview),/)[1];
  const decrease = js.match(/h\.ok\((a\.vol<b\.vol\*\(1-1e-5\)),/)[1];
  const check = new Function("a", "b", `return (${guard}) && (${decrease})`);
  assert.equal(check({vol: 0.5}, {vol: 1}), true);
  for (const a of [{vol: null, preview: "Preview failed"}, {vol: 1}, {vol: NaN}, {vol: 0.5, preview: "Preview failed"}]) assert.equal(check(a, {vol: 1}), false);
  assert.equal(check({vol: 0.5}, {vol: null}), false);
}
