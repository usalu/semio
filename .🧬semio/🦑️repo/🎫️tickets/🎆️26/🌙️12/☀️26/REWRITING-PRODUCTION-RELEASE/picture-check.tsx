import { JSDOM } from "jsdom";
import assert from "node:assert/strict";
const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost" });
const w = dom.window;
for (const key of ["window", "document", "navigator", "HTMLElement", "HTMLCanvasElement"]) Object.defineProperty(globalThis, key, { value: key === "window" ? w : (w as any)[key], configurable: true });
const React = await import("react");
const { render, cleanup, act } = await import("@testing-library/react/pure");
const ui = await import("@semio-tech/ui-react");
const { WorldPictureRequest } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🟦️.tsx");
const { Color, PerspectiveCamera, Scene } = ui.sceneHostPort.three;
const scene = new Scene();
scene.background = new Color("red");
const background = scene.background;
const camera = new PerspectiveCamera(45, 1, 0.1, 100);
const canvas = document.createElement("canvas");
let clicked = "", revoked = "", captures = 0, renders = 0, ratio = 2, width = 300, height = 200, alpha = 1;
let failRender = false, deferBlob = false, pending: ((blob: Blob) => void) | undefined;
const originalTarget = {};
let target: unknown = originalTarget;
const color = new Color("blue");
const gl = {
  capabilities: { maxTextureSize: 4096 }, domElement: canvas,
  getRenderTarget: () => target, setRenderTarget: (value: unknown) => { target = value; },
  getClearColor: (out: typeof color) => out.copy(color), getClearAlpha: () => alpha,
  setClearColor: (next: typeof color, nextAlpha: number) => { color.copy(next); alpha = nextAlpha; },
  getSize: (out: { set: (x: number,y: number) => unknown }) => out.set(width,height),
  getPixelRatio: () => ratio, setPixelRatio: (value: number) => { ratio = value; },
  setSize: (x: number,y: number) => { width = x; height = y; },
  clear: () => {},
  render: () => { renders++; if (scene.background === null) { captures++; if (failRender) throw new Error("fixture renderer failure"); } },
};
Object.defineProperty(w.HTMLCanvasElement.prototype, "toBlob", { configurable: true, value: (callback: (blob: Blob) => void) => {
  assert.equal(width, 1); assert.equal(height, 2); assert.equal(ratio, 1);
  if (deferBlob) pending = callback; else setTimeout(() => callback(new Blob(["png"], {type:"image/png"})), 0);
} });
Object.defineProperty(w.HTMLAnchorElement.prototype, "click", { configurable: true, value: function(this: HTMLAnchorElement) { clicked = this.download; } });
URL.createObjectURL = () => "blob:test";
URL.revokeObjectURL = value => { revoked = value; };
const previous = ui.sceneHostPort.fiber.useThree;
(ui.sceneHostPort.fiber as any).useThree = () => ({ gl, scene, camera, size: { width: 300, height: 200 } });
try {
  const request = { id: 1, width: 1, height: 2, transparent: true, filename: "test" };
  const statuses: any[] = [];
  const onStatus = (status: any) => statuses.push(status);
  const view = render(React.createElement(WorldPictureRequest, { request, onStatus }));
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 20)); });
  assert.equal(statuses[0].error, false); assert.equal(statuses.at(-1), null);
  assert.equal(captures, 1); assert.equal(renders, 2); assert.equal(clicked, "test.png");
  assert.equal(scene.background, background); assert.equal(alpha, 1); assert.equal(target, originalTarget);
  assert.deepEqual([width,height,ratio],[300,200,2]);
  view.rerender(React.createElement(WorldPictureRequest, { request: { ...request }, onStatus }));
  assert.equal(captures, 1);
  view.rerender(React.createElement(WorldPictureRequest, { request: { ...request, id: 2 }, onStatus }));
  statuses.at(-1).cancel();
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 10)); });
  assert.equal(captures, 1);
  deferBlob = true;
  view.rerender(React.createElement(WorldPictureRequest, { request: { ...request, id: 3 }, onStatus }));
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 10)); });
  statuses.at(-1).cancel(); clicked = "";
  pending!(new Blob(["png"]));
  assert.equal(clicked, "");
  view.rerender(React.createElement(WorldPictureRequest, { request: { ...request, id: 4, width: 5000 }, onStatus }));
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 10)); });
  assert.equal(statuses.at(-1).error, true); statuses.at(-1).cancel();
  failRender = true;
  view.rerender(React.createElement(WorldPictureRequest, { request: { ...request, id: 5 }, onStatus }));
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 10)); });
  assert.equal(statuses.at(-1).error, true);
  assert.equal(scene.background, background); assert.equal(alpha, 1); assert.equal(target, originalTarget);
  assert.deepEqual([width,height,ratio],[300,200,2]);
  statuses.at(-1).cancel();
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.equal(revoked, "blob:test");
  console.log("picture bridge passed: direct canvas, state restoration, failure, cancellation and deduplication");
} finally { cleanup(); (ui.sceneHostPort.fiber as any).useThree = previous; dom.window.close(); }
