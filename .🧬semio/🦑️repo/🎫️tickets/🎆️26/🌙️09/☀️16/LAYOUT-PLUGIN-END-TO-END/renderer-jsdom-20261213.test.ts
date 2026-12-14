import "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/🟦️.ts";
import { expect, it, vi } from "vitest";
import { JsonLayersCanvasSession } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";

it("retains ordered Layout canvas pointer phases through a stalled host dispatch", async () => {
  const actions: { name: string; args: Record<string, unknown> }[] = [];
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const live = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, () => {}, (name, args) => { actions.push({ name, args: args ?? {} }); return actions.length === 1 ? held : undefined; });
  live.setSize(800, 600, 1);
  live.pointerDown(1, 2, 0, false);
  for (let x = 1; x <= 600; x++) live.pointerMove(x, x + 1);
  live.pointerUp(601, 602);
  release(); await held;
  for (let i = 0; i < 10 && live.gestureLane()?.inFlight(); i++) await Promise.resolve();
  expect(actions.map(action => action.name)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerMove", "canvasPointerMove", "canvasPointerUp"]);
  expect(actions.slice(1, -1).flatMap(action => action.args.samples as number[][]).map(point => point[0])).toEqual(Array.from({ length: 600 }, (_, i) => i + 1));
  expect(actions.at(-1)?.args.cancelled).toBe(false);
});

it("cancels the Layout canvas gesture after its ordered owed samples", async () => {
  const actions: { name: string; args: Record<string, unknown> }[] = [];
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const live = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, () => {}, (name, args) => { actions.push({ name, args: args ?? {} }); return actions.length === 1 ? held : undefined; });
  live.setSize(800, 600, 1);
  live.pointerDown(1, 2, 0, false);
  live.pointerMove(2, 3); live.pointerMove(3, 4);
  live.pointerCancel(); live.pointerUp(3, 4);
  expect(live.gestureLane()?.activeGesture()).toBeNull();
  release(); await held;
  for (let i = 0; i < 10 && live.gestureLane()?.inFlight(); i++) await Promise.resolve();
  expect(actions.map(action => action.name)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
  expect(actions[1]?.args.samples).toEqual([[2, 3], [3, 4]]);
  expect(actions[2]?.args.cancelled).toBe(true);
});
