/** ✌️ With the one-finger press claimed, two fingers orbit like three's own one-finger orbit, their spread zooms and three fingers pan. */
import { OrthographicCamera, PerspectiveCamera, Vector3 } from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { expect, it } from "vitest";
import { applyWorldOrbitClaimedTouch } from "../../../../../../../../../🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/🟦️.tsx";
import { worldCameraReceiptZoomV1 } from "../../../../../../../../../🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/camera-receipt.ts";

const HEIGHT = 600;

function rig() {
  const element = document.createElement("div");
  Object.defineProperties(element, { clientHeight: { value: HEIGHT }, clientWidth: { value: HEIGHT } });
  Object.assign(element, { setPointerCapture: () => {}, releasePointerCapture: () => {} });
  document.body.append(element);
  const camera = new PerspectiveCamera(45, 1, 0.1, 1000);
  camera.up.set(0, 0, 1);
  camera.position.set(10, -10, 8);
  const controls = new OrbitControls(camera, element);
  controls.update();
  return { element, camera, controls };
}

const step = (panX: number, panY: number, scale = 1) => ({ scale, panX, panY, rotation: 0, centroidX: 300, centroidY: 300 });

it("orbits by a two-finger drag as three orbits by one finger", () => {
  const ours = rig();
  applyWorldOrbitClaimedTouch(ours.controls, ours.camera, step(60, -30), 2, HEIGHT);
  const theirs = rig();
  for (const [type, pageX, pageY] of [["pointerdown", 100, 100], ["pointermove", 160, 70]] as const) {
    const event = new MouseEvent(type, { bubbles: true, clientX: pageX, clientY: pageY });
    Object.defineProperties(event, { pointerId: { value: 1 }, pointerType: { value: "touch" }, pageX: { value: pageX }, pageY: { value: pageY } });
    theirs.element.dispatchEvent(event);
  }
  for (const axis of ["x", "y", "z"] as const) expect(ours.camera.position[axis]).toBeCloseTo(theirs.camera.position[axis], 5);
});

it("zooms by the spread and pans with three fingers", () => {
  const zoomed = rig();
  const before = zoomed.camera.position.distanceTo(zoomed.controls.target);
  applyWorldOrbitClaimedTouch(zoomed.controls, zoomed.camera, step(0, 0, 2), 2, HEIGHT);
  expect(zoomed.camera.position.distanceTo(zoomed.controls.target)).toBeCloseTo(before / 2, 5);
  const panned = rig();
  const offset = panned.camera.position.clone().sub(panned.controls.target);
  applyWorldOrbitClaimedTouch(panned.controls, panned.camera, step(60, 0, 2), 3, HEIGHT);
  expect(panned.controls.target.distanceTo(new Vector3())).toBeGreaterThan(0.1);
  expect(panned.camera.position.clone().sub(panned.controls.target).distanceTo(offset)).toBeLessThan(1e-6);
});

it("reports the Three orthographic zoom produced by a claimed pinch", () => {
  const element = document.createElement("div");
  Object.defineProperties(element, { clientHeight: { value: HEIGHT }, clientWidth: { value: HEIGHT } });
  const camera = new OrthographicCamera(-4, 4, 4, -4, 0.1, 1000);
  camera.position.set(10, -10, 8);
  const controls = new OrbitControls(camera, element);
  controls.update();
  const before = camera.projectionMatrix.elements[0]!;
  applyWorldOrbitClaimedTouch(controls, camera, step(0, 0, 2), 2, HEIGHT);
  expect(camera.projectionMatrix.elements[0]! / before).toBeCloseTo(2, 5);
  expect(worldCameraReceiptZoomV1(camera, 1)).toBeCloseTo(2, 5);
  controls.dispose();
});
