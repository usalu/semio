import { expect, mock, test } from "bun:test";
import { JSDOM } from "jsdom";
import { createElement, act } from "react";
import { createRoot } from "react-dom/client";
import { resolve } from "node:path";

const base = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
const dom = new JSDOM("<!doctype html><div id='root'></div>");
Object.assign(globalThis, { window: dom.window, document: dom.window.document, IS_REACT_ACT_ENVIRONMENT: true });
let canvas: HTMLCanvasElement = dom.window.document.createElement("canvas") as unknown as HTMLCanvasElement;
mock.module(resolve(base, "🎨️mesh-render/🟦️.tsx"), () => ({ useThree: (select: (state: unknown) => unknown) => select({ gl: { domElement: canvas } }) }));

test("context watch follows a replaced canvas and cleans up on unmount", async () => {
  const { WorldContextWatch } = await import(resolve(base, "🌤️view-environment/🟦️.tsx"));
  const root = createRoot(dom.window.document.getElementById("root")!);
  const seen: boolean[] = [];
  const onChange = (lost: boolean) => seen.push(lost);
  const first = canvas;
  await act(async () => root.render(createElement(WorldContextWatch, { onChange })));
  const lost = new dom.window.Event("webglcontextlost", { cancelable: true });
  first.dispatchEvent(lost);
  expect(lost.defaultPrevented).toBe(true);
  canvas = dom.window.document.createElement("canvas") as unknown as HTMLCanvasElement;
  await act(async () => root.render(createElement(WorldContextWatch, { onChange })));
  first.dispatchEvent(new dom.window.Event("webglcontextrestored"));
  canvas.dispatchEvent(new dom.window.Event("webglcontextrestored"));
  await act(async () => root.unmount());
  canvas.dispatchEvent(new dom.window.Event("webglcontextlost"));
  expect(seen).toEqual([true, false]);
});
