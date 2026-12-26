import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as THREE from "three";
import { calibrateGumball } from "./gumball-calibration";

const cases = JSON.parse(readFileSync(new URL("./gumball-calibration.json", import.meta.url), "utf8"));
for (const c of cases) {
  const camera = new THREE.PerspectiveCamera(c.fov, c.width / c.height, 0.1, 1000);
  camera.position.fromArray(c.position);
  camera.up.fromArray(c.up);
  camera.lookAt(new THREE.Vector3().fromArray(c.target));
  camera.updateMatrixWorld();
  const project = (distance: number) => {
    const point = new THREE.Vector3(c.pivot[0] + distance, c.pivot[1], c.pivot[2]).project(camera);
    return { x: (point.x + 1) * c.width / 2, y: (1 - point.y) * c.height / 2 };
  };
  const estimate = camera.position.distanceTo(new THREE.Vector3().fromArray(c.pivot)) / 8;
  const actual = calibrateGumball(project, project(0), project(estimate * c.size * 0.85), estimate);
  assert.ok(Math.abs(actual - estimate * c.size) < 1e-4);
}
console.log("Three.js projection calibration: " + cases.length + " cases passed");
