import assert from "node:assert/strict";
import { BufferAttribute, Mesh, MeshBasicMaterial, PlaneGeometry, Raycaster, Vector3 } from "three";
import { markWorldDeformed } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🌲️surface-raycast/🧭️deformed/🟦️.ts";
import { worldSurfaceRaycast } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🌲️surface-raycast/🟦️.ts";

const cells = 240;
const rays = 12;
const material = new MeshBasicMaterial();
const ray = new Raycaster(new Vector3(0.117, 0.329, 10), new Vector3(0, 0, -1));
for (const posed of [false, true, false, true]) {
  const geometry = new PlaneGeometry(4, 4, cells, cells);
  const position = geometry.getAttribute("position");
  const morph = new Float32Array(position.count * 3);
  for (let vertex = 0; vertex < position.count; vertex++) {
    const x = position.getX(vertex);
    const y = position.getY(vertex);
    position.setZ(vertex, 0.1 * Math.sin(x * 2) * Math.cos(y * 3));
    morph[vertex * 3 + 2] = 0.12 + 0.04 * x;
  }
  if (posed) {
    geometry.morphTargetsRelative = true;
    geometry.morphAttributes.position = [new BufferAttribute(morph, 3)];
    markWorldDeformed(geometry, "held");
  }
  geometry.computeBoundingBox();
  geometry.computeBoundingSphere();
  const mesh = new Mesh(geometry, material);
  if (posed) mesh.morphTargetInfluences![0] = 0.5;
  mesh.updateMatrixWorld(true);
  const samples = [];
  let hit: number | undefined;
  for (let i = 0; i <= rays; i++) {
    const intersections: Parameters<Mesh["raycast"]>[1] = [];
    const start = performance.now();
    worldSurfaceRaycast.call(mesh, ray, intersections);
    samples.push(performance.now() - start);
    hit = intersections[0]?.distance;
  }
  const expected: Parameters<Mesh["raycast"]>[1] = [];
  Mesh.prototype.raycast.call(mesh, ray, expected);
  assert.ok(hit !== undefined && expected.length && Math.abs(hit - expected[0]!.distance) < 1e-5);
  const [first, ...later] = samples;
  later.sort((a, b) => a - b);
  console.log(JSON.stringify({ posed, triangles: geometry.index!.count / 3, firstMs: first, warmMedianMs: later[later.length >> 1], peakRssKiB: process.resourceUsage().maxRSS }));
  geometry.dispose();
}
material.dispose();
