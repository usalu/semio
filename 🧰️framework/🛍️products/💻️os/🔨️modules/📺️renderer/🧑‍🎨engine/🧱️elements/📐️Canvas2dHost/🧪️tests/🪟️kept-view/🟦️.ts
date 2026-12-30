/** 🧪️ A picture that keeps its view (`keepsView`) hears of the views the person sets and no other: none for the opening fit,
 * one per wheel burst, `fitted` for zoom to fit, and a kept fit never overrides the fit at the present canvas size. */
import { cleanup, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🪟️kept-view/🔣️.json" with { type: "json" };
import { canvasInputSessions, bounds, type HostAction } from "../../🔮️oracles/🖱️mounted-input/🟦️.tsx";
import { Canvas2dHost } from "../../🟦️.tsx";
import { CAMERA_SYNC_DEBOUNCE_MS } from "../../🟢️shared/🟦️.tsx";

type Camera = { x: number; y: number; zoom: number };
const host = (camera: Camera, framed: boolean, onAction: (action: HostAction) => Promise<void>, revision = fixture.revision, surfaceId = "kept-view") => createElement(Canvas2dHost, {
  node: { type: "componentScene", surfaceId, controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: camera.x, cameraY: camera.y, zoom: camera.zoom, layersJson: JSON.stringify(fixture.layers.map((layer) => ("keepsView" in layer ? { ...layer, keepsView: revision } : layer))), ...(framed ? { framing: { ...fixture.framing, revision } } : {}) } },
  onAction,
} as never);

beforeEach(() => {
  canvasInputSessions().length = 0;
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.useFakeTimers();
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it("publishes what the person sets, once per burst, and marks a fit", async () => {
  const actions: HostAction[] = [];
  const onAction = (action: HostAction) => { actions.push(action); return Promise.resolve(); };
  const view = render(host(fixture.authored, true, onAction));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  expect(actions).toEqual([]);
  const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
  canvas.getBoundingClientRect = () => bounds;
  for (let turn = 0; turn < 5; turn++) canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 50, clientY: 50, deltaY: -1 }));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  expect(actions.map((action) => action.action)).toEqual(["setCamera"]);
  expect(actions[0]!.args).not.toHaveProperty("fitted");
  const session = canvasInputSessions().at(-1);
  expect(session.fit("all")).toBe(true);
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  expect(actions).toHaveLength(2);
  expect(actions[1]!.args).toMatchObject({ fitted: true, camera: session.camera });
  const fit = { ...session.camera };
  view.rerender(host(fit, true, onAction));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  expect(session.camera).toEqual(fit);
  expect(actions).toHaveLength(2);
});

it("opens at a chosen view and keeps its own fit against a kept fit", async () => {
  const actions: HostAction[] = [];
  const onAction = (action: HostAction) => { actions.push(action); return Promise.resolve(); };
  const view = render(host(fixture.authored, true, onAction));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  const session = canvasInputSessions().at(-1);
  const fit = { ...session.camera };
  view.rerender(host(fixture.stale, true, onAction));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  expect(session.camera).toEqual(fit);
  view.rerender(host(fixture.chosen, false, onAction));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  expect(session.camera).toEqual(fixture.chosen);
  expect(actions).toEqual([]);
});

it("fits another drawing and the one switched back to, and replaces the kept view with that fit", async () => {
  const actions: HostAction[] = [];
  const onAction = (action: HostAction) => { actions.push(action); return Promise.resolve(); };
  const view = render(host(fixture.chosen, false, onAction, fixture.revision, "switched-view"));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  expect(actions).toEqual([]);
  view.rerender(host(fixture.authored, true, onAction, fixture.revision + 1, "switched-view"));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  const session = canvasInputSessions().at(-1);
  expect(actions.map((action) => action.args?.fitted)).toEqual([true]);
  view.rerender(host(fixture.authored, true, onAction, fixture.revision, "switched-view"));
  await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
  expect(actions.map((action) => action.args?.fitted)).toEqual([true, true]);
  expect(actions[1]!.args?.camera).toEqual(session.camera);
  expect(session.camera).not.toEqual(fixture.chosen);
});
