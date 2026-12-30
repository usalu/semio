// @vitest-environment jsdom
/** 🫥️ A picked picture appears on the real surface host while it is imported, at the size it arrives, and leaves when its transfer
 * settles; only the surface's session and the browser's decoder are stood in for. */
import { readFileSync } from "node:fs";
import ownership from "./ownership.json" with { type: "json" };
import { PendingPictureTargetContext, PendingPictureV1, PendingPictureWindowV1, showPendingImportV1 } from "../../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
import { dirname, join, resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { Paint2dHost } from "../../🟦️.tsx";
import { Paint2dPendingImports } from "../../🫥️pending-import/🟦️.tsx";
import { observedCameraRefV1 } from "../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import type { RasterWasmSession } from "../../../🪪️WasmSessionLoader/🟦️.tsx";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { parsePaint2dAssets } from "../../🖼️images/🟦️.ts";

const createRasterSession = vi.hoisted(() => vi.fn(() => new Promise<RasterWasmSession>(() => {})));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (load) => ({ ...await load<Record<string, unknown>>(), createRasterSession }));

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

const png = (width: number, height: number): File => {
  const head = new Uint8Array(33);
  const view = new DataView(head.buffer);
  view.setBigUint64(0, 0x89504e470d0a1a0an);
  view.setUint32(8, 13);
  view.setUint32(12, 0x49484452);
  view.setUint32(16, width);
  view.setUint32(20, height);
  const file = new File([head], "photo.png", { type: "image/png" });
  file.slice = () => ({ arrayBuffer: async () => head.buffer }) as unknown as Blob;
  return file;
};

it("keeps shared asset parses until the last surface closes", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const scene = { documentSyncJson: '{"canvas":{"width":1,"height":1},"layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: "[]", activeUtility: "", editingOptions: { filterKind: "brightness" as const, filterAmount: 0 } };
  const host = <Paint2dHost node={{ type: "componentScene", surfaceId: "cache-test", controllerId: "raster", componentKind: "paint2d", paint2d: scene as never }} onAction={() => {}} />;
  const first = render(host), second = render(host);
  const json = '{"cache-test":{"digest":"d","data":"AAAA"}}';
  const cached = parsePaint2dAssets(json);
  first.unmount();
  expect(parsePaint2dAssets(json)).toBe(cached);
  second.unmount();
  await Promise.resolve();
  expect(parsePaint2dAssets(json)).not.toBe(cached);
});

it("keeps the import visible through unrelated same-size edits until its transfer settles", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal("createImageBitmap", vi.fn(async () => ({ width: 1024, height: 768, close: () => {} })));
  const drawImage = vi.fn();
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(function (this: HTMLCanvasElement) {
    return this.hasAttribute("data-paint2d-pending-picture") ? { drawImage } as unknown as CanvasRenderingContext2D : null;
  } as typeof HTMLCanvasElement.prototype.getContext);
  const [plugin, app, instance] = ownership.program as [string, string, number];
  const shell = {};
  const owner = { plugin, app, instance, window: ownership.window };
  const scene = (layers: readonly unknown[], assets: unknown) => ({ documentSyncJson: JSON.stringify({ schema: "raster.document", id: "d1", canvas: { width: 512, height: 512 }, layers }), assetsJson: JSON.stringify(assets), cameraJson: JSON.stringify({ x: 0, y: 0, zoom: 1 }), selectionJson: "[]", activeUtility: "", editingOptions: { filterKind: "brightness" as const, filterAmount: 0 } });
  const host = (value: unknown, target = owner) => <PendingPictureTargetContext.Provider value={{ shell, owner: target }}><Paint2dHost node={{ type: "componentScene", surfaceId: "1:raster-composite", controllerId: ownership.uiRecord, componentKind: "paint2d", paint2d: value as never }} onAction={() => {}} /></PendingPictureTargetContext.Provider>;
  const otherOwner = { ...owner, plugin: ownership.otherPlugin };
  const sibling = render(host(scene([], {}), { ...owner, window: ownership.peer }));
  const otherView = render(host(scene([], {}), otherOwner));
  const view = render(host(scene([], {})));
  let transfer: ReturnType<typeof showPendingImportV1>;
  await act(async () => { transfer = showPendingImportV1({ file: png(4000, 3000), name: "photo.png", shell, owner, maximumPixels: 4_194_304, current: () => true, cancel: () => {} }); await new Promise((done) => setTimeout(done, 20)); });
  expect(view.container.querySelector("[data-paint2d-pending-picture]")?.getAttribute("data-paint2d-pending-picture")).toBe("2364x1773");
  expect(view.container.querySelector("[data-paint2d-pending-import] [role=status]")?.textContent).toContain("photo.png");
  expect(otherView.container.querySelector("[data-paint2d-pending-picture]")).toBeNull();
  expect(sibling.container.querySelector("[data-paint2d-pending-import]")).toBeNull();
  const working = view.container.querySelector("[data-paint2d-pending-import] progress")!;
  expect([working.getAttribute("data-slot"), working.getAttribute("value")]).toEqual(["progress-bar", "0"]);
  await act(async () => { transfer.sent(1); });
  expect(view.container.querySelector("[data-paint2d-pending-import] progress")!.hasAttribute("value"), "the program reports no share").toBe(false);
  expect(drawImage).toHaveBeenCalledOnce();
  view.rerender(host({ ...scene([], {}), documentSyncJson: '{"id":"other","layers":[]}' }));
  expect(view.container.querySelector("[data-paint2d-pending-import]")).toBeNull();
  view.rerender(host(scene([], {})));
  expect(view.container.querySelector("[data-paint2d-pending-import]")).not.toBeNull();
  const styles = readFileSync(join(import.meta.dirname, "../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css"), "utf8");
  expect(styles).toContain('[data-slot="progress-bar"]:indeterminate::-webkit-progress-bar');
  const layer = { id: "l1", kind: "pixel", name: "Imported Image", visible: true, imageKey: "k1", width: 2364, height: 1773, opacity: 1, blendMode: "normal", transform: [1, 0, 0, 1, 0, 0] };
  await act(async () => { view.rerender(host(scene([layer], { k1: { mime: "image/png", width: 2364, height: 1773, data: "AAAA" } }))); });
  expect(view.container.querySelector("[data-paint2d-pending-picture]")).not.toBeNull();
  await act(async () => transfer.drop());
  expect(view.container.querySelector("[data-paint2d-pending-picture]")).toBeNull();
});

it("does not repaint a sibling window during transfer or late decode", async () => {
  const [plugin, app, instance] = ownership.program as [string, string, number];
  const shell = {};
  const owner = { plugin, app, instance, window: ownership.window };
  const renders = vi.fn();
  const close = vi.fn();
  const cancel = vi.fn();
  let resolve!: (image: object) => void;
  vi.stubGlobal("createImageBitmap", vi.fn(() => new Promise(done => { resolve = done; })));
  const view = render(<>
    <PendingPictureV1 shell={shell} owner={owner} locale="en" />
    <React.Profiler id="peer" onRender={renders}>
      <PendingPictureV1 shell={shell} owner={{ ...owner, window: ownership.peer }} locale="en" />
    </React.Profiler>
  </>);
  renders.mockClear();
  await act(async () => {
    const handle = showPendingImportV1({ shell, owner, name: "photo.png", file: png(4000, 3000), current: () => true, cancel });
    handle.sent(0.5);
  });
  fireEvent.click(view.getByRole("button", { name: "Cancel import · photo.png" }));
  await act(async () => resolve({ width: 1024, height: 768, close }));
  expect(close).toHaveBeenCalledOnce();
  expect(cancel).toHaveBeenCalledOnce();
  expect(view.queryByRole("progressbar")).toBeNull();
  expect(renders).not.toHaveBeenCalled();
});

it("renders one progress strip for a pending picture in the window and paint surface", async () => {
  const [plugin, app, instance] = ownership.program as [string, string, number];
  const target = { shell: {}, owner: { plugin, app, instance, window: ownership.window } };
  const cancel = vi.fn();
  const close = vi.fn();
  vi.stubGlobal("createImageBitmap", vi.fn(async () => ({ width: 12, height: 9, close })));
  const drawImage = vi.fn();
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation((() => ({ drawImage })) as unknown as typeof HTMLCanvasElement.prototype.getContext);
  const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
  const view = render(<PendingPictureWindowV1 {...target} locale="en">
    <Paint2dPendingImports documentId="own-document" camera={camera} locale="en" />
  </PendingPictureWindowV1>);
  await act(async () => {
    showPendingImportV1({ ...target, file: png(12, 9), name: "photo.png", current: () => true, cancel });
    await new Promise(resolve => setTimeout(resolve, 20));
  });
  expect(view.container.querySelectorAll("[data-paint2d-pending-import]")).toHaveLength(1);
  expect(view.container.querySelectorAll("[data-paint2d-pending-picture]")).toHaveLength(1);
  fireEvent.click(view.getByRole("button", { name: "Cancel import · photo.png" }));
  expect(cancel).toHaveBeenCalledOnce();
  expect(close).toHaveBeenCalledOnce();
  expect(view.container.querySelector("[data-paint2d-pending-picture]")).toBeNull();
});

it("keeps all pending actions reachable in the originating pane", async () => {
  const [plugin, app, instance] = ownership.program as [string, string, number];
  const target = { shell: {}, owner: { plugin, app, instance, window: ownership.window } };
  const handles = Array.from({ length: 10 }, (_, index) => showPendingImportV1({
    ...target, name: "image".repeat(12) + index + ".png", current: () => true, cancel: () => {},
  }));
  const view = render(<PendingPictureV1 {...target} locale="de" />);
  const stylesPath = resolve(import.meta.dirname, "../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css");
  const compiler = await compile(readFileSync(stylesPath, "utf8"), { base: dirname(stylesPath), from: stylesPath, onDependency: () => {} });
  const css = compiler.build([...new Set([...view.container.querySelectorAll("[class]")].flatMap(element => [...element.classList]))]);
  const browser = await launchChromium();
  try {
    for (const { width, height, touch, minimum } of ownership.layouts) {
      const page = await browser.newPage({ viewport: { width, height }, hasTouch: touch });
      await page.setContent(`<div class="semio-scope" style="position:relative;width:100vw;height:100vh">${view.container.innerHTML}</div>`);
      await page.addStyleTag({ content: css });
      const observed = await page.evaluate(() => {
        const panel = document.querySelector<HTMLElement>("[data-paint2d-pending-import]")!;
        const box = panel.getBoundingClientRect();
        const actions = [...panel.querySelectorAll("button")];
        const rows = [...panel.children].map(element => element.getBoundingClientRect());
        panel.scrollTop = panel.scrollHeight;
        const last = actions.at(-1)!.getBoundingClientRect();
        return {
          edges: [box.left, box.right, box.bottom],
          height: box.height,
          joined: rows.every((row, i) => row.width === panel.clientWidth && (!i || row.top === rows[i-1]!.bottom)),
          size: Math.min(...actions.map(action => Math.min(action.offsetWidth, action.offsetHeight))),
          scroll: panel.scrollTop > 0 && panel.scrollWidth === panel.clientWidth && last.top >= box.top && last.bottom <= box.bottom,
        };
      });
      expect(observed.edges).toEqual([0, width, height]);
      expect(observed.height).toBeLessThanOrEqual(height / 2);
      expect(observed.joined).toBe(true);
      expect(observed.size).toBeGreaterThanOrEqual(minimum);
      expect(observed.scroll).toBe(true);
      await page.close();
    }
  } finally {
    view.unmount();
    handles.forEach(handle => handle.drop());
    await browser.close();
  }
}, 90000);
