// @vitest-environment jsdom
import { createElement } from "react";
import { render, cleanup } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { canvasInputSessions } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔮️oracles/🖱️mounted-input/🟦️.tsx";
import { Canvas2dHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx";
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });
it("observes a replacement host after an absent publication", () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  canvasInputSessions().length = 0;
  const onAction = () => Promise.resolve();
  const scene = (layersJson: string) => createElement(Canvas2dHost, { node: { type: "componentScene", surfaceId: "generation2d.play.generate-preview", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson } }, onAction } as never);
  const view = render(scene("[]"));
  const first = canvasInputSessions().at(-1);
  first.moveCamera({ x: 20, y: -4, zoom: 3 });
  view.rerender(scene("[{\"id\":\"shape\"}]"));
  expect(canvasInputSessions().at(-1)).toBe(first);
  expect(first.camera).toEqual({ x: 20, y: -4, zoom: 3 });
  view.rerender(createElement("span", null, "hint"));
  view.rerender(scene("[]"));
  expect(canvasInputSessions().at(-1)).not.toBe(first);
  expect(canvasInputSessions().at(-1).camera).toEqual({ x: 0, y: 0, zoom: 1 });
});
