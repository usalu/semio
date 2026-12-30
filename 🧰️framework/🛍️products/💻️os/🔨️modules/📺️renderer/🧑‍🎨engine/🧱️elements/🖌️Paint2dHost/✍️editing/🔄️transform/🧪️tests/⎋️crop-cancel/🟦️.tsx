// @vitest-environment jsdom
/** ⎋️ Escape releases a crop pointer even before its first move. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import { mat2d, vec2 } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { TransformOverlay } from "../../🟦️.tsx";
import fixture from "./🔣️.json";

vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

for (const moved of [false, true]) it(`cancels the held crop with prior movement=${moved}`, () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const container = createRef<HTMLDivElement>();
  const camera = { current: { x: 0, y: 0, zoom: 1 }, subscribe: () => () => {} };
  const dispatch = vi.fn();
  const view = render(<div ref={container}><TransformOverlay tool="transformCrop" documentJson={JSON.stringify({ canvas: fixture.canvas, layers: [] })} assetsJson="{}" assetExtentsJson="{}" selectionJson="[]" paintTarget="pixels" camera={camera} container={container} dispatch={dispatch} onWheel={() => {}} onPreview={() => {}} autoSelect={false} pick={() => null} /></div>);
  container.current!.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 100 } as DOMRect);
  const surface = view.getByRole("application", { name: "Crop" });
  surface.setPointerCapture = () => {}; surface.releasePointerCapture = () => {}; surface.hasPointerCapture = () => true;
  fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: fixture.press[0], clientY: fixture.press[1] });
  if (moved) fireEvent.pointerMove(surface, { pointerId: 1, clientX: fixture.move[0], clientY: fixture.move[1] });
  const escaped = fireEvent.keyDown(surface, { key: "Escape" });
  fireEvent.pointerMove(surface, { pointerId: 1, clientX: fixture.move[0], clientY: fixture.move[1] });
  fireEvent.pointerUp(surface, { pointerId: 1, clientX: fixture.move[0], clientY: fixture.move[1] });
  expect(fireEvent.keyDown(surface, { key: "Escape" })).toBe(true);
  fireEvent.keyDown(surface, { key: "Enter" });
  const origin = vec2.transformMat2d(vec2.create(), [fixture.canvas.x, fixture.canvas.y], mat2d.create());
  expect(dispatch).toHaveBeenCalledWith("cropCanvas", { ...fixture.canvas, x: origin[0], y: origin[1] });
  expect(escaped).toBe(false);
});
