/** 🔁️ Runs the projection-switch law on the source text of the pure pose functions of a tree (argument: its root), without three.js or a test runner. */
import { readFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";

const r3f = `${process.argv[2]}/🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f`;
const read = (path) => readFileSync(`${r3f}/${path}`, "utf8");
const sources = [read("📷️camera-view/🟦️.tsx"), read("📐️projection/🧮️projection-pose/🟦️.ts"), read("📐️projection/🔄️projection-matrices/🟦️.ts")];
const wanted = ["orbitCameraDistance", "orbitCameraZoomForProjection", "halfFovTan", "vec3Len", "vec3Scale","worldProjectionMatchedOrthoZoom", "worldProjectionMatchedPerspectiveDistance", "vec3Normalize", "worldProjectionSnapZoom", "worldProjectionModeFov", "worldProjectionPerspectiveFov", "worldProjectionFamily", "worldProjectionCardinalLook", "worldProjectionCornerLook", "worldProjectionOrientationLook", "computeWorldProjectionPose", "applyWorldProjectionToCameraState", "worldProjectionOrientationsEqual", "worldProjectionTransitionPose"];
const pick = (name) => {
  for (const source of sources) {
    const found = source.match(new RegExp(`^(?:export )?function ${name}\\([\\s\\S]*?^\\}`, "mu"));
    if (found) return found[0].replace(/^export /u, "");
  }
  throw Error(`missing ${name}`);
};
const constants = 'const ORBIT_CAMERA_Z_UP=[0,0,1],ORBIT_CAMERA_VIEW_EPSILON=1e-6,WORLD_PROJECTION_DEFAULT_DISTANCE=600;';
const transition = new Function(`${constants}${stripTypeScriptTypes(wanted.map(pick).join("\n"))};return worldProjectionTransitionPose;`)();

const { cases } = JSON.parse(read("🧫️fixtures/🔁️projection-switch.json"));
let failures = 0;
const near = (what, actual, expected) => {
  if (Math.abs(actual - expected) <= 1e-9) return;
  failures += 1;
  console.log(`${what}: ${actual} != ${expected}`);
};
for (const law of cases) {
  const { viewport, start, expect } = law;
  const parallel = transition(law.parallelSpec, { position: start.position, target: start.target, up: start.up, zoom: start.zoom, isOrthographic: false, projectionSpec: start.spec, viewport });
  near(`${law.name}: parallel zoom`, parallel.zoom, expect.parallelZoom);
  const back = transition(law.backSpec, { position: parallel.position, target: parallel.target, up: parallel.up, zoom: parallel.zoom * law.parallelZoomFactor, isOrthographic: true, projectionSpec: parallel.projectionSpec, viewport });
  near(`${law.name}: perspective zoom`, back.zoom, 1);
  const distance = Math.hypot(...back.position.map((c, axis) => c - start.target[axis]));
  near(`${law.name}: distance`, distance, expect.backDistance);
  near(`${law.name}: visible height`, 2 * distance * Math.tan((law.backSpec.mode.fov * Math.PI) / 360), expect.backVisibleHeight);
  back.target.forEach((c, axis) => near(`${law.name}: target ${axis}`, c, start.target[axis]));
  expect.backPosition?.forEach((c, axis) => near(`${law.name}: position ${axis}`, back.position[axis], c));
}
console.log(`${cases.length} cases, ${failures} failures`);
process.exit(failures ? 1 : 0);
