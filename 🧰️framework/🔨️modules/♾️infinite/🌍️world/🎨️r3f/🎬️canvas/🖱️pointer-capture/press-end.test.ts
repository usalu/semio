/** 🛑️ Laws of the orbit gesture's end on the neutral press-release cases, with three's own orbit controls in jsdom. */
import { describe, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { PerspectiveCamera } from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import fixture from "./press-release-cases.json";
import { endWorldOrbitPressesV1 } from "./🟦️.ts";

type Case = { name: string; steps: (string | number)[][]; ends: number; cancels: number; button?: number; pointerType?: string; enabled?: boolean };

describe.each(fixture.cases as Case[])("orbit gesture end", ({ name, steps, ends, cancels, button = 0, pointerType = "mouse", enabled = true }) => {
  test(name, async () => {
    const { window } = new JSDOM('<div id="canvas"></div><div id="shell"><div id="pane"></div></div>');
    class PointerEvent extends window.MouseEvent {
      readonly pointerId: number;
      readonly pointerType: string;
      constructor(type: string, init: MouseEventInit & { pointerId?: number; pointerType?: string }) {
        super(type, init);
        this.pointerId = init.pointerId ?? 0;
        this.pointerType = init.pointerType ?? "";
      }
    }
    Object.assign(window, { PointerEvent });
    const canvas = window.document.getElementById("canvas")!;
    const pane = window.document.getElementById("pane")!;
    Object.assign(canvas, { setPointerCapture: () => undefined, releasePointerCapture: () => undefined });
    Object.defineProperty(canvas, "clientHeight", { value: 500 });
    for (const type of ["pointerup", "pointercancel"]) window.document.getElementById("shell")!.addEventListener(type, (event) => event.stopPropagation());
    const camera = new PerspectiveCamera();
    camera.position.set(0, -10, 5);
    const controls = new OrbitControls(camera, canvas);
    controls.enabled = enabled;
    const dispose = endWorldOrbitPressesV1(controls, canvas);
    let ended = 0;
    controls.addEventListener("end", () => void ended++);
    let cancelled = 0;
    canvas.addEventListener("pointercancel", () => void cancelled++);
    const settle = () => new Promise((resolve) => window.setTimeout(resolve, 0));
    let x = 10;
    for (const [type, at, pointerId] of steps as [string, string, number][]) {
      if (type === "blur") window.dispatchEvent(new window.Event("blur"));
      else (at === "pane" ? pane : canvas).dispatchEvent(new PointerEvent(type, { bubbles: true, button, pointerId, pointerType, clientX: (x += 40), clientY: x }));
      await settle();
    }
    expect([ended, cancelled]).toEqual([ends, cancels]);
    if (ends > 0) {
      const settled = camera.position.toArray();
      window.document.dispatchEvent(new PointerEvent("pointermove", { pointerId: 1, pointerType, clientX: 400, clientY: 300 }));
      expect(camera.position.toArray()).toEqual(settled);
    }
    dispose();
    controls.dispose();
  });
});
