/** 🧭️ The viewport owns orbit keys only when it is the event target. */
import { describe, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { PerspectiveCamera } from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import fixture from "./🔣️cases.json";
import { listenWorldOrbitKeysV1, worldOrbitOwnsKeyV1 } from "./🟦️.ts";

describe.each(fixture.cases)("orbit keyboard scope", ({ name, target, key, orbit }) => {
  test(name, () => {
    const { window } = new JSDOM('<div id="viewport" tabindex="0"><input id="range" type="range"><input id="number" type="number"><button id="button">Button</button></div>');
    const viewport = window.document.getElementById("viewport")!;
    Object.defineProperty(viewport, "clientHeight", { value: 500 });
    const camera = new PerspectiveCamera();
    camera.position.set(0, -10, 5);
    const controls = new OrbitControls(camera, viewport);
    const stop = listenWorldOrbitKeysV1(controls, viewport);
    const before = camera.position.toArray();
    const event = new window.KeyboardEvent("keydown", { key, code: key, bubbles: true, cancelable: true });
    window.document.getElementById(target)!.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(orbit);
    expect(camera.position.toArray().some((value, index) => value !== before[index])).toBe(orbit);
    stop();
    const after = camera.position.toArray();
    const later = new window.KeyboardEvent("keydown", { key: "ArrowRight", code: "ArrowRight", bubbles: true, cancelable: true });
    viewport.dispatchEvent(later);
    expect(later.defaultPrevented).toBe(false);
    expect(camera.position.toArray()).toEqual(after);
    controls.dispose();
  });
});

test("the zoom gate leaves focused descendants and already handled keys alone", () => {
  const { window } = new JSDOM('<div id="viewport" tabindex="0"><input id="range" type="range"></div>');
  const viewport = window.document.getElementById("viewport")!;
  const results: boolean[] = [];
  viewport.addEventListener("keydown", (event) => results.push(worldOrbitOwnsKeyV1(viewport, event)));
  window.document.getElementById("range")!.dispatchEvent(new window.KeyboardEvent("keydown", { key: "PageUp", bubbles: true, cancelable: true }));
  const handled = new window.KeyboardEvent("keydown", { key: "+", bubbles: true, cancelable: true });
  handled.preventDefault();
  viewport.dispatchEvent(handled);
  viewport.dispatchEvent(new window.KeyboardEvent("keydown", { key: "PageDown", bubbles: true, cancelable: true }));
  expect(results).toEqual([false, false, true]);
});


test.each(fixture.routedCases)("host receives its routed arrow keys: $key", ({ key, altKey, shiftKey }) => {
  const { window } = new JSDOM("<div id=host><div id=viewport tabindex=0></div></div>");
  const viewport = window.document.getElementById("viewport")!;
  Object.defineProperty(viewport, "clientHeight", { value: 500 });
  const camera = new PerspectiveCamera();
  camera.position.set(0, -10, 5);
  const controls = new OrbitControls(camera, viewport);
  const stop = listenWorldOrbitKeysV1(controls, viewport, true);
  const before = camera.position.toArray();
  let received = false;
  window.document.getElementById("host")!.addEventListener("keydown", (event) => { received = !event.defaultPrevented; });
  viewport.dispatchEvent(new window.KeyboardEvent("keydown", { key, code: key, altKey, shiftKey, bubbles: true, cancelable: true }));
  expect(received).toBe(true);
  expect(camera.position.toArray()).toEqual(before);
  stop();
  controls.dispose();
});


test("captured object nudge remains owned by the host", () => {
  const { window } = new JSDOM("<div id=host><div id=viewport tabindex=0></div></div>");
  const viewport = window.document.getElementById("viewport")!;
  Object.defineProperty(viewport, "clientHeight", { value: 500 });
  const camera = new PerspectiveCamera();
  camera.position.set(0, -10, 5);
  const controls = new OrbitControls(camera, viewport);
  const stop = listenWorldOrbitKeysV1(controls, viewport, true);
  const before = camera.position.toArray();
  window.document.getElementById("host")!.addEventListener("keydown", (event) => { event.preventDefault(); event.stopPropagation(); }, true);
  const event = new window.KeyboardEvent("keydown", { key: "ArrowRight", code: "ArrowRight", bubbles: true, cancelable: true });
  viewport.dispatchEvent(event);
  expect(event.defaultPrevented).toBe(true);
  expect(camera.position.toArray()).toEqual(before);
  stop();
  controls.dispose();
});
