// @vitest-environment jsdom

import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { Vector2 } from "three";
import { afterEach, expect, it, vi } from "vitest";
import { Paint2dHost } from "../../🟦️.tsx";
import type { RasterWasmSession } from "../../../🪪️WasmSessionLoader/🟦️.tsx";
import fixture from "../🧫️fixtures/✋️space-pan/🔣️.json";

const createRasterSession = vi.hoisted(() => vi.fn(() => new Promise<RasterWasmSession>(() => {})));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (load) => ({ ...await load<Record<string, unknown>>(), createRasterSession }));

afterEach(() => { cleanup(); vi.restoreAllMocks(); });

it("✋️ holding Space turns a left drag into a camera pan instead of a recentre", async () => {
  const actions: any[] = [];
  const scene = { documentSyncJson: '{"schema":"raster.document","layers":[]}', assetsJson: "{}", cameraJson: JSON.stringify(fixture.camera), selectionJson: "[]", activeUtility: "", editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 512, height: 512, bilinear: false } }, brushSize: 12, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, viewMode: "navigator" as const, compositeCameraJson: JSON.stringify(fixture.camera), compositeWindowId: "composite" };
  const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "space-pan", controllerId: "raster", componentKind: "paint2d", paint2d: scene }} onAction={(action) => { actions.push(action); }} />);
  const host = view.container.querySelector<HTMLElement>('[data-surface-id="space-pan"]')!;
  const [x, y, width, height] = fixture.surface as [number, number, number, number];
  vi.spyOn(host, "getBoundingClientRect").mockReturnValue(new DOMRect(x, y, width, height));
  const input = host.querySelector<HTMLElement>(".z-30")!;
  input.setPointerCapture = () => {};
  input.hasPointerCapture = () => false;
  const pointer = (type: string, [clientX, clientY]: number[]) => input.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerId: 1, button: 0, clientX, clientY }));
  await act(async () => {
    input.focus();
    input.dispatchEvent(new KeyboardEvent("keydown", { key: " ", bubbles: true, cancelable: true }));
    pointer("pointerdown", fixture.down);
    pointer("pointermove", fixture.up);
    pointer("pointerup", fixture.up);
    input.dispatchEvent(new KeyboardEvent("keyup", { key: " ", bubbles: true }));
  });
  const expected = new Vector2(fixture.camera.x, fixture.camera.y).sub(new Vector2(...(fixture.up as [number, number])).sub(new Vector2(...(fixture.down as [number, number]))).divideScalar(fixture.camera.zoom));
  expect(actions.map((action) => action.action)).toEqual(["setCamera"]);
  expect(actions[0].args.camera).toMatchObject({ x: expected.x, y: expected.y, zoom: fixture.camera.zoom });
  expect(actions[0].args.camera).toMatchObject(fixture.expected);
});

for (const row of fixture.focus) it(`✋️ ${row.name}`, async () => {
  const actions: { action: string }[] = [];
  const scene = { documentSyncJson: '{"schema":"raster.document","layers":[]}', assetsJson: "{}", cameraJson: JSON.stringify(fixture.camera), selectionJson: "[]", activeUtility: "", editingOptions: { filterKind: "brightness" as const, filterAmount: 0 }, viewMode: "navigator" as const, compositeWindowId: "composite", documentViewportJson: "{}" };
  const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "space-pan", controllerId: "raster", componentKind: "paint2d", paint2d: scene as never }} onAction={(action) => { actions.push(action); }} />);
  const host = view.container.querySelector<HTMLElement>('[data-surface-id="space-pan"]')!;
  const [x, y, width, height] = fixture.surface as [number, number, number, number];
  vi.spyOn(host, "getBoundingClientRect").mockReturnValue(new DOMRect(x, y, width, height));
  const input = host.querySelector<HTMLElement>(".z-30")!;
  input.setPointerCapture = () => {};
  input.hasPointerCapture = () => false;
  const wrapper = document.createElement("div");
  wrapper.innerHTML = row.markup;
  (row.inside ? host : document.body).append(wrapper);
  const focused = (wrapper.querySelector<HTMLElement>("button,input,textarea,[tabindex]"))!;
  focused.focus();
  const pointer = (type: string, [clientX, clientY]: number[]) => input.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerId: 1, button: 0, clientX, clientY }));
  const press = new KeyboardEvent("keydown", { key: " ", bubbles: true, cancelable: true });
  await act(async () => {
    focused.dispatchEvent(press);
    pointer("pointerdown", fixture.down);
    pointer("pointermove", fixture.up);
    pointer("pointerup", fixture.up);
    focused.dispatchEvent(new KeyboardEvent("keyup", { key: " ", bubbles: true }));
  });
  expect(actions.some((action) => action.action === "setCamera")).toBe(row.pans);
  if (!row.pans) expect(press.defaultPrevented).toBe(false);
  wrapper.remove();
});
