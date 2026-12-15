/** 🧊️ The canvas layer of the 3D scene in a DOM (jsdom): backend fallback, sizing with a capped pixel ratio, pause when hidden or off screen, reduced motion, and the orbit input of pointer, touch, wheel and keyboard.
 * @see ./🥒️.feature — the language-agnostic specification */
// #region 🔌️Adapters
import { JSDOM } from "jsdom";
// #endregion 🔌️Adapters
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { SoftwareBackend } from "@semio-tech/framework-3d-js/model/viewer";
import { COURTS, defaultOrbit, goalOf } from "../../🔨️modules/🎥️camera/🟦️.ts";
import { loadFigure, type FigureModel } from "../../🔨️modules/🧍️figures/🟦️.ts";
import { loadStaffage } from "../../🔨️modules/🧍️figures/🔌️staffage/📥️files/🟦️.ts";
import { sampleTimeline } from "../../🔨️modules/🎞️snapshot/🟦️.ts";
import { createScene3d, type Scene3d } from "../../🔨️modules/🧊️scene3d/🟦️.ts";
import { propsFixture, rallyFixture } from "../🧰️scene-support/🧰️.ts";
import type { Scene3dProps } from "../../🔨️modules/🧊️scene3d/🟦️.ts";

let model: FigureModel;
let props: Scene3dProps;
const frames: ((t: number) => void)[] = [];
const g = globalThis as Record<string, unknown>;
const scenes: Scene3d[] = [];

beforeAll(async () => {
  props = await propsFixture();
  model = await loadFigure({ asset: (await loadStaffage(undefined, undefined, new Set(["basketball-player"]))).assets[0]!, scale: 500, clips: ["idle-breathing"] });
  g["ImageData"] = class { readonly data: Uint8ClampedArray;readonly width: number;readonly height: number;constructor(data: Uint8ClampedArray, width: number, height: number) {this.data=data;this.width=width;this.height=height;} };
  g["requestAnimationFrame"] = (fn: (t: number) => void) => frames.push(fn);
  g["cancelAnimationFrame"] = () => { frames.length = 0; };
  g["matchMedia"] = () => ({ matches: false });
}, 120_000);

afterEach(() => { for (const s of scenes.splice(0)) s.dispose(); frames.length = 0; });

const timeline = rallyFixture();
const snapshot = () => sampleTimeline(timeline, 0.5, { selectedId: "h6" });

function make(options: { reducedMotion?: boolean; maxPixelRatio?: number; dpr?: number; rig?: "orbit" | "top" } = {}) {
  const dom = new JSDOM("<canvas></canvas>", { pretendToBeVisual: true });
  g["document"] = dom.window.document;
  g["devicePixelRatio"] = options.dpr ?? 1;
  const canvas = dom.window.document.querySelector("canvas") as unknown as HTMLCanvasElement;
  Object.defineProperty(canvas, "clientWidth", { value: 320, configurable: true });
  Object.defineProperty(canvas, "clientHeight", { value: 180, configurable: true });
  let backend = "";
  const scene = createScene3d({ canvas, props, net: "men", figures: { indoor: model }, rig: options.rig ?? "broadcast", reducedMotion: options.reducedMotion ?? false, maxPixelRatio: options.maxPixelRatio ?? 2, onBackend: (k) => (backend = k) });
  scenes.push(scene);
  const fire = (type: string, props: Record<string, unknown> = {}): Event => {
    const e = new dom.window.Event(type, { bubbles: true, cancelable: true });
    Object.assign(e, props);
    canvas.dispatchEvent(e);
    return e;
  };
  return { dom, canvas, scene, fire, backend: () => backend };
}

describe("backend and size", () => {
  it("falls back to the software rasteriser when WebGL2 is unavailable and says so", () => {
    const { scene, backend } = make();
    expect(backend()).toBe("software");
    expect(scene.backendKind).toBe("software");
    expect(() => createScene3d({ canvas: scene.options.canvas, props, net: "men", figures: { indoor: model }, backend: "webgl2" })).toThrow();
  });
  it("sizes the backing store to the CSS size at the capped pixel ratio (software at half)", () => {
    const a = make({ dpr: 3, maxPixelRatio: 2 }), sa = a.scene.renderer.backend as SoftwareBackend;
    expect([sa.width, sa.height]).toEqual([320, 180]);
    const b = make({ dpr: 1, maxPixelRatio: 2 }), sb = b.scene.renderer.backend as SoftwareBackend;
    expect([sb.width, sb.height]).toEqual([160, 90]);
    b.scene.resize(640, 360);
    expect([sb.width, sb.height]).toEqual([320, 180]);
  });
  it("draws a frame of a snapshot", () => {
    const { scene } = make();
    scene.draw(snapshot(), 1 / 60);
    expect(scene.frames).toBe(1);
    expect(scene.renderer.drawCalls).toBeGreaterThan(100);
  });
});

describe("loop", () => {
  it("runs on animation frames and sleeps while hidden or off screen", () => {
    const { scene, dom } = make();
    let drawn = 0;
    scene.start(() => { drawn++; return snapshot(); });
    expect(frames.length).toBe(1);
    frames.shift()!(16);
    expect(drawn).toBe(1);
    expect(frames.length).toBe(1);
    Object.defineProperty(dom.window.document, "visibilityState", { value: "hidden", configurable: true });
    dom.window.document.dispatchEvent(new dom.window.Event("visibilitychange"));
    frames.shift()?.(32);
    const afterHidden = frames.length;
    expect(afterHidden).toBe(0);
    Object.defineProperty(dom.window.document, "visibilityState", { value: "visible", configurable: true });
    dom.window.document.dispatchEvent(new dom.window.Event("visibilitychange"));
    expect(frames.length).toBe(1);
    scene.stop();
    expect(frames.length).toBe(0);
  });
});

describe("camera and input", () => {
  it("reduced motion makes a change of rig a jump; otherwise it is a flight", () => {
    const calm = make({ reducedMotion: true }), lively = make({ reducedMotion: false });
    for (const s of [calm.scene, lively.scene]) { s.draw(snapshot(), 1 / 60); s.setRig("top"); s.draw(snapshot(), 1 / 60); }
    const goal = goalOf({ eye: [0, 0, 0], target: [0, 0, 0], up: [0, 1, 0], fovY: 1, ortho: false, orthoHeight: 1, omega: 1 }, "top", snapshot(), 320 / 180);
    expect(calm.scene.rig.pose.eye[1]).toBeCloseTo(goal.eye[1], 6);
    expect(Math.abs(lively.scene.rig.pose.eye[1] - goal.eye[1])).toBeGreaterThan(1);
  });
  it("free orbit starts where the camera was and turns with a pointer drag, only in the orbit rig", () => {
    const { scene, fire } = make();
    scene.draw(snapshot(), 1 / 60);
    const before = { ...scene.rig.orbit };
    fire("pointerdown", { pointerId: 1, clientX: 100, clientY: 100 });
    fire("pointermove", { pointerId: 1, clientX: 140, clientY: 110 });
    expect(scene.rig.orbit).toEqual(before);
    scene.setRig("orbit");
    expect(scene.rig.orbit.distance).toBeGreaterThan(3);
    const start = { ...scene.rig.orbit };
    fire("pointermove", { pointerId: 1, clientX: 180, clientY: 130 });
    expect(scene.rig.orbit.yaw).toBeGreaterThan(start.yaw);
    expect(scene.rig.orbit.pitch).toBeGreaterThan(start.pitch);
    fire("pointerup", { pointerId: 1 });
    const released = { ...scene.rig.orbit };
    fire("pointermove", { pointerId: 1, clientX: 300, clientY: 130 });
    expect(scene.rig.orbit).toEqual(released);
  });
  it("two fingers pinch to zoom and pan", () => {
    const { scene, fire } = make();
    scene.draw(snapshot(), 1 / 60);
    scene.setRig("orbit");
    const d0 = scene.rig.orbit.distance;
    fire("pointerdown", { pointerId: 1, clientX: 100, clientY: 100 });
    fire("pointerdown", { pointerId: 2, clientX: 200, clientY: 100 });
    fire("pointermove", { pointerId: 2, clientX: 260, clientY: 100 });
    expect(scene.rig.orbit.distance).toBeLessThan(d0);
  });
  it("the wheel zooms, arrows turn, plus and minus zoom, double click resets", () => {
    const { scene, fire } = make();
    scene.draw(snapshot(), 1 / 60);
    scene.setRig("orbit");
    const d0 = scene.rig.orbit.distance, e = fire("wheel", { deltaY: -200 });
    expect(scene.rig.orbit.distance).toBeLessThan(d0);
    expect(e.defaultPrevented).toBe(true);
    const yaw = scene.rig.orbit.yaw;
    const k = fire("keydown", { key: "ArrowRight", shiftKey: false });
    expect(scene.rig.orbit.yaw).toBeGreaterThan(yaw);
    expect(k.defaultPrevented).toBe(true);
    const d1 = scene.rig.orbit.distance;
    fire("keydown", { key: "-" });
    expect(scene.rig.orbit.distance).toBeGreaterThan(d1);
    expect(fire("keydown", { key: "q" }).defaultPrevented).toBe(false);
    fire("dblclick");
    expect(scene.rig.orbit).toEqual(defaultOrbit(COURTS.indoor));
  });
  it("the canvas can be focused and takes no browser touch gestures", () => {
    const { canvas } = make();
    expect(canvas.tabIndex).toBe(0);
    expect(canvas.style.touchAction).toBe("none");
  });
});
