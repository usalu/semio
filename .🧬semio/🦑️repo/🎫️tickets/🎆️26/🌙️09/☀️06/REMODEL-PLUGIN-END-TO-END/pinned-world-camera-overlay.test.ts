import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import { Spherical, Vector3 } from "three";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import cases from "./pinned-world-camera-cases.json";
import { keyboardPath, planWorldCameraOverlay } from "./pinned-world-camera-overlay.ts";

test("pinned camera overlay respects actual DOM focus and command ownership", async () => {
  const plan = await planWorldCameraOverlay();
  expect(plan.after).toEqual({
    host: "dbbdd4edda33a241f9085c8a4014953657427b9e65393d003c3fb0e5e7a8cc4a",
    keyboard: "eb659176ad849bb96181ff7892ecb058d407c0b623a3d43d4debeeae2b69df3f",
  });
  const source = plan.keyboard.replace(/from "(\.\.[^"]+)"/g, (_all, path: string) => `from "${pathToFileURL(resolve(dirname(keyboardPath), path)).href}"`);
  const js = new Bun.Transpiler({ loader: "ts" }).transformSync(source);
  const camera = await import("data:text/javascript;base64," + Buffer.from(js).toString("base64"));
  const dom = new JSDOM('<div id="surface" tabindex="0"><input id="input"></div><button id="outside">other</button>');
  const surface = dom.window.document.querySelector("#surface")!, input = dom.window.document.querySelector("#input")!, outside = dom.window.document.querySelector("#outside")!;
  const bindings = [{ keys: "arrowleft", action: { action: "select-left" } }], initial = { position: [4, 3, 0], target: [0, 0, 0] };
  const db = new Database(":memory:");
  for (const row of cases) {
    let next: { position: number[]; target: number[] } | null = null;
    const listener = (event: Event) => {
      const key = event as KeyboardEvent;
      next = camera.worldCameraKeyV1(key, event.target === surface, initial, bindings, new Map([["select-left", row.binding]]));
      if (next) event.preventDefault();
    };
    surface.addEventListener("keydown", listener);
    surface.setAttribute("data-interactive", String(row.interactive));
    const key = new dom.window.KeyboardEvent("keydown", { key: row.key, ctrlKey: row.ctrl === true, isComposing: row.composing === true, bubbles: true, cancelable: true });
    if (row.prevented) key.preventDefault();
    const target = row.target === "surface" ? surface : row.target === "input" ? input : outside;
    target.dispatchEvent(key);
    const oracle = db.query("SELECT CASE WHEN ? <> 'surface' OR ? = 1 OR ? = 1 OR ? = 1 OR lower(?) = ? OR ? NOT IN ('ArrowLeft','ArrowRight','ArrowUp','ArrowDown','+','=','-') THEN 'yield' ELSE 'camera' END AS owner").get(row.target, row.ctrl ? 1 : 0, row.composing ? 1 : 0, row.prevented ? 1 : 0, row.key, row.binding, row.key) as { owner: string };
    expect(oracle.owner).toBe(row.expected);
    expect(next === null ? "yield" : "camera").toBe(oracle.owner);
    if (row.name === "surface orbits") {
      const actual = next as unknown as { position: number[]; target: number[] };
      const start = new Vector3(4, 3, 0), sphere = new Spherical().setFromVector3(new Vector3(3, 0, 4));
      sphere.theta -= Math.PI / 12;
      const oraclePosition = new Vector3().setFromSpherical(sphere);
      expect(actual.position[0]!).toBeCloseTo(oraclePosition.z, 9);
      expect(actual.position[1]!).toBeCloseTo(oraclePosition.x, 9);
      expect(actual.position[2]!).toBeCloseTo(start.z, 9);
    }
    surface.removeEventListener("keydown", listener);
  }
  expect(plan.host).toContain("event.target === event.currentTarget");
  expect(plan.host).toContain("adoptViewportCamera(next, true)");
  expect(plan.host).toContain("dispatchWorldCameraDebounced(next)");
  dom.window.close(); db.close();
});
