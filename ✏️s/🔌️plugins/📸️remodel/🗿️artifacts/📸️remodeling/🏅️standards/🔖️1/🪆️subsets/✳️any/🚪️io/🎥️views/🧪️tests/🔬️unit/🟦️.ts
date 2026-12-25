/** 📷️ three.js oracle of the camera view fixture the Rust `remodeling_camera_view` is held to. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { PerspectiveCamera, Quaternion, Vector3 } from "three";

type Vec = [number, number, number];
type Case = { name: string; center: Vec; rotationWxyz: [number, number, number, number]; halfTangents: [number, number]; focus: Vec; nearest: number; view: { position: Vec; target: Vec; up: Vec; fovDegrees: number } };

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🔣️.json", import.meta.url), "utf8")) as { cases: Case[] };
const near = (actual: number, expected: number, what: string): void => assert.ok(Math.abs(actual - expected) < 1e-5, `${what}: ${actual} is not ${expected}`);

for (const row of fixture.cases) {
  const [w, x, y, z] = row.rotationWxyz;
  const turn = new Quaternion(x, y, z, w).normalize();
  const center = new Vector3(...row.center);
  const forward = new Vector3(0, 0, 1).applyQuaternion(turn);
  const up = new Vector3(0, -1, 0).applyQuaternion(turn);
  const depth = Math.max(new Vector3(...row.focus).sub(center).dot(forward), row.nearest);
  const target = center.clone().addScaledVector(forward, depth);
  for (let axis = 0; axis < 3; axis++) {
    near(row.view.position[axis]!, center.getComponent(axis), `${row.name} position`);
    near(row.view.target[axis]!, target.getComponent(axis), `${row.name} target`);
    near(row.view.up[axis]!, up.getComponent(axis), `${row.name} up`);
  }
  const [hx, hy] = row.halfTangents;
  near(row.view.fovDegrees, (2 * Math.atan(hy) * 180) / Math.PI, `${row.name} fov`);
  const camera = new PerspectiveCamera(row.view.fovDegrees, hx / hy, 0.001, 1000);
  camera.position.set(...row.view.position);
  camera.up.set(...row.view.up);
  camera.lookAt(new Vector3(...row.view.target));
  camera.updateMatrixWorld(true);
  for (const [px, py] of [[-1, -1], [1, -1], [1, 1], [-1, 1]] as const) {
    const corner = new Vector3(px * hx, py * hy, 1).applyQuaternion(turn).add(center).project(camera);
    near(corner.x, px, `${row.name} image x`);
    near(corner.y, -py, `${row.name} image y`);
  }
}
console.log(`camera view oracle: ${fixture.cases.length} cases`);
