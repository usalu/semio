import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Box3, OrthographicCamera, Ray, Vector3 } from "three";

const [svg, drags] = await Promise.all(process.argv.slice(2).map(async file => JSON.parse(await readFile(file, "utf8"))));
const point = ([x, y]) => new Vector3(x, y, 0);
const { from, to } = svg.entities[0];
const bounds = new Box3().setFromPoints([point(from), point(to)]);
const extent = bounds.getSize(new Vector3());
const center = bounds.getCenter(new Vector3());
const half = Math.max(extent.x, extent.y) / (2 * 0.96);
const camera = new OrthographicCamera(-half, half, half, -half, 0.1, 100);
camera.position.set(center.x, center.y, 1);
camera.updateMatrixWorld(true);
const project = p => { const ndc = point(p).project(camera); return Math.round((ndc.x + 1) * 50) + " " + Math.round((1 - ndc.y) * 50); };
assert.equal("M" + project(from) + "L" + project(to), svg.path);
for (const drag of drags) {
  const start = point(drag.start);
  const raw = point(drag.raw);
  const { x, y } = raw.clone().sub(start);
  const angle = drag.mode === "polar" ? Math.round(Math.atan2(y, x) / (Math.PI / 4)) * (Math.PI / 4) : Math.abs(x) >= Math.abs(y) ? (x >= 0 ? 0 : Math.PI) : (y >= 0 ? Math.PI / 2 : -Math.PI / 2);
  const ray = new Ray(start, new Vector3(Math.cos(angle), Math.sin(angle), 0));
  assert.ok(ray.closestPointToPoint(raw, new Vector3()).distanceTo(point(drag.expected)) < 1e-8);
}
console.log("Three.js verified one retained SVG projection and " + drags.length + " first-drag constraints");
