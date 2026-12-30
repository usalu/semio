// @vitest-environment jsdom
/** 🚚️ A raster surface receives each image once per page, by content, checked against `sharp` pixels and a BigInt FNV-1a written
 * apart from the implementation. */
import sharp from "sharp";
import { Vector3 } from "three";
import ledgerScale from "../🧫️fixtures/image-ledger-scale.json";
import wheelHandoff from "../🧫️fixtures/camera-wheel-handoff.json";
import rasterBackingStore from "../🧫️fixtures/raster-backing-store.json";
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider, uiI18n } from "@semio-tech/ui-react";
import { WINDOW_RESOURCE, windowResourceOwner, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createElement } from "../../../⚛️react-port/🟦️.ts";
import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../../🗣️Interpreter/🧱️node-tree/🟦️.tsx";
import { GuestDocumentWindowContext } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { TreeWindowContext } from "../../../🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { registerComponentSceneHostV1 } from "../../../🗣️Interpreter/🗺️element-host-registry/🟦️.ts";
import { SCENE_IMAGE_STALL_MILLISECONDS, sceneImageCache, SceneImageCache } from "../../../🗣️Interpreter/🚚️surface-scene-lanes/🗃️images/🟦️.ts";
import { createTreeWindowSchedulerV1 } from "../../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import { awaitSnapshotGestureReleaseV1, runAfterReleaseV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import historyFixture from "../../✍️editing/🧪️tests/🧫️fixtures/🖱️selection-focus/🔣️.json";
import { Paint2dHost } from "../../🟦️.tsx";
import type { RasterWasmSession } from "../../../🪪️WasmSessionLoader/🟦️.tsx";
import { PixelEditingOverlay } from "../../✍️editing/🟦️.tsx";
import { HeldPreviews, type PressLedger } from "../../✍️editing/📌️held-previews/🟦️.ts";
import { DEFAULT_PAINT_TOOLS } from "../../✍️editing/🖌️tools/🟦️.ts";
import { Paint2dImagePlaceholders, PAINT2D_IMAGE_LABELS, PAINT2D_PLACEHOLDER_DELAY_MILLISECONDS } from "../../⏳️image-loading/🟦️.tsx";
import { Paint2dImageLedger, paint2dImageSlots, parsePaint2dAssets, resolvePaint2dAssets, type Paint2dImageSink } from "../../🖼️images/🟦️.ts";
import { observedCameraRefV1 } from "../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import fixture from "../🧫️fixtures/🚚️image-content/🔣️.json";

const createRasterSession = vi.hoisted(() => vi.fn(() => new Promise<RasterWasmSession>(() => {})));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (load) => ({ ...await load<Record<string, unknown>>(), createRasterSession }));

type ImageName = keyof typeof fixture.images;
type AnyRecord = Record<string, any>;

const encoder = new TextEncoder();
const fnv = (bytes: Uint8Array) => {
  let hash = 0xcbf29ce484222325n;
  for (const byte of bytes) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
  return hash.toString(16).padStart(16, "0");
};
const pixelsOf = (name: ImageName) => Buffer.from(Array.from({ length: fixture.images[name].width * fixture.images[name].height }, () => fixture.images[name].rgba).flat());
const images = Object.fromEntries(await Promise.all((Object.keys(fixture.images) as ImageName[]).map(async (name) => {
  const { width, height } = fixture.images[name];
  const data = (await sharp(pixelsOf(name), { raw: { width, height, channels: 4 } }).png().toBuffer()).toString("base64");
  const text = JSON.stringify(data);
  return [name, { digest: `digest-of-${name}`, width, height, data, text, content: `${fnv(encoder.encode(text))}.${text.length}` }] as const;
}))) as Record<ImageName, { digest: string; width: number; height: number; data: string; text: string; content: string }>;

const owner = windowResourceOwner(fixture.window, `${fixture.surface}/${WINDOW_RESOURCE.contentBodyKey}`);
const address = (content: string) => `${WINDOW_RESOURCE.prefix}${owner}.${content}`;
const frame = (content: string, text: string, page = 1) => `${address(content)}.${page} ${encoder.encode(text).length}\n${text}`;
const nameOf = (key: string) => (Object.keys(images) as ImageName[]).find((name) => address(images[name].content) === key)!;
const style = { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" };
const accessibility = { label: "raster", description: null, live: "off", shortcut: null, hidden: false };
const node = (id: number, key: string, component: AnyRecord, children: number[] = []): AnyRecord => ({ id, key, component, layout: { kind: "leaf", width: "hug", height: "hug" }, style, activity: "idle", disabled: false, transition: null, accessibility, bindings: [], menu: null, children });
const container = { type: "container", role: "plain", label: null, description: null, required: null, error: null, defaultOpen: null, dropOverlay: null };
const pack = (value: unknown): number[] => {
  const varint = (count: number): number[] => (count < 0x80 ? [count] : [(count % 0x80) | 0x80, ...varint(Math.floor(count / 0x80))]);
  if (typeof value === "number") return [3, ...varint(value)];
  if (typeof value === "string") return [6, ...varint(encoder.encode(value).length), ...encoder.encode(value)];
  if (Array.isArray(value)) return [10, ...varint(value.length), ...value.flatMap(pack)];
  const entries = Object.entries(value as AnyRecord);
  return [13, ...varint(entries.length), ...entries.flatMap(([key, item]) => [...pack(key), ...pack(item)])];
};

type Scene = Readonly<{ assets: Record<string, AnyRecord>; hidden?: readonly string[]; moved?: number }>;

const entry = (name: ImageName) => ({ digest: images[name].digest, mime: "image/png", width: images[name].width, height: images[name].height, content: images[name].content });
const named = (assets: Record<string, string>) => Object.fromEntries(Object.entries(assets).map(([id, name]) => [id, entry(name as ImageName)]));

/** 🪟️ One mounted paint surface and the guest behind it: what it asked for and what the paint host was given. */
function mount(surfaces = 1) {
  let shown: AnyRecord = {};
  const retire = registerComponentSceneHostV1("paint-2d", () => ({ node: scene }: any) => {
    shown = scene.paint2d;
    return null;
  });
  const panes = Array.from({ length: surfaces }, () => {
    const store = new UiDocumentStore("s");
    const asked = new Map<string, number>();
    const log: string[] = [];
    let revision = 0;
    let view: ReturnType<typeof render> | undefined;
    const setFormPage = (key: string, page: number) => {
      if (page === 0) return void asked.delete(key);
      asked.set(key, page);
      log.push(nameOf(key));
    };
    const publish = (scene: Scene, frames = "") => {
      const documentText = JSON.stringify({ layers: Object.keys(scene.assets).map((id) => ({ id, kind: "pixel", imageKey: id, visible: !scene.hidden?.includes(id), transform: { x: scene.moved ?? 0 } })) });
      const texts = { documentSync: documentText, assets: JSON.stringify(scene.assets) };
      const declared = Object.entries(texts).map(([lane, text]) => ({ lane, bytes: encoder.encode(text).length, hash: windowResourceTextDigest([text]) }));
      const carriers = [...Object.entries(texts).map(([lane, text]) => [`framework.scene.paint2d.${lane}`, text] as const), ...(frames ? [[WINDOW_RESOURCE.contentBodyKey, frames] as const] : [])];
      const records = carriers.flatMap(([key, text], index) => [node(index * 2 + 1, key, container, [index * 2 + 2]), node(index * 2 + 2, "c0", { type: "text", value: text, emphasize: null, dataAttributes: null })]);
      const bytes = pack({ lanes: declared, documentSyncJson: "", assetsJson: "" });
      const surface = node(0, fixture.surface, { type: "surface", kind: "paint-2d", docSchema: "paint-2d@1", doc: { bytes }, bindings: [] }, carriers.map((_, index) => index * 2 + 1));
      act(() => store.loadSnapshot({ surface: "s", revision: revision++, root: 0, nodes: [surface, ...records] as any, layoutEpoch: 0n }));
      view ??= render(createElement(GuestDocumentWindowContext.Provider, { value: fixture.window }, createElement(TreeWindowContext.Provider, { value: { bodyKey: fixture.surface, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage } }, createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } }))));
    };
    const answer = (scene: Scene) => publish(scene, [...asked.keys()].map((key) => frame(images[nameOf(key)].content, images[nameOf(key)].text)).join(""));
    return { asked, log, publish, answer, view: () => view! };
  });
  const settle = () => act(async () => { await Promise.resolve(); });
  return { panes, settle, assets: () => parsePaint2dAssets(shown.assetsJson), retire };
}

const fresh = () => {
  for (const image of Object.values(images)) sceneImageCache.resume([image.digest]);
  (sceneImageCache as unknown as { images: Map<string, string> }).images.clear();
};

afterEach(() => {
  cleanup();
  fresh();
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

it("orders shell history after the mounted raster stroke commits", async () => {
  const scope = createShellScope({ initialLocale: "en", storage: createMemoryStoragePort() });
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(() => new DOMRect(0, 0, 100, 100));
  const events: string[] = [];
  let finishCommit = () => {};
  let committed = false;
  const readSnapshot = vi.fn(() => committed);
  const onAction = (action: { action: string }) => {
    if (action.action !== "paintStroke") return;
    events.push("stroke");
    return new Promise<void>(resolve => { finishCommit = resolve; });
  };
  const paint2d = {
    documentSyncJson: '{"layers":[{"id":"p","kind":"pixel","width":64,"height":64}]}',
    assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: '["p"]',
    activeUtility: "paintBrush", brushSize: 1, brushOpacity: 1, brushColor: "#2878dc", editingOptions: {},
  };
  const view = render(<ShellScopeProvider scope={scope}><div ref={root => { scope.rootRef.current = root; }}>
    <Paint2dHost node={{ type: "componentScene", surfaceId: "history", controllerId: "raster", componentKind: "paint2d", paint2d: paint2d as never }} onAction={onAction as never} />
  </div></ShellScopeProvider>);
  const canvas = view.getByRole("application", { name: "Image editor" });
  canvas.setPointerCapture = () => {};
  canvas.releasePointerCapture = () => {};
  canvas.hasPointerCapture = () => true;
  const point = { pointerId: 1, button: 0, clientX: 50, clientY: 50 };
  fireEvent.pointerDown(canvas, point);
  const snapshot = awaitSnapshotGestureReleaseV1(scope.rootRef, new AbortController().signal).then(readSnapshot);
  const undo = runAfterReleaseV1(scope.rootRef, async () => { events.push("undo"); });
  await act(async () => { await Promise.resolve(); });
  expect(events).toEqual([]);
  expect(readSnapshot).not.toHaveBeenCalled();
  fireEvent.pointerUp(canvas, point);
  await waitFor(() => expect(events).toEqual(["stroke"]));
  expect(readSnapshot).not.toHaveBeenCalled();
  await act(async () => { committed = true; finishCommit(); await undo; });
  expect(await snapshot).toBe(true);
  expect(events).toEqual(historyFixture.historyStrokeOrder);
});

it("refreshes the raster backing store when display scale alone changes", async () => {
  await uiI18n.changeLanguage("en");
  const { width, height } = rasterBackingStore.initial;
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(() => new DOMRect(0, 0, width, height));
  vi.stubGlobal("devicePixelRatio", 1);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const queries: { query: string; notify?: () => void; active: boolean }[] = [];
  vi.stubGlobal("matchMedia", (query: string) => {
    const row: typeof queries[number] = { query, active: false };
    queries.push(row);
    return {
      addEventListener(_type: string, notify: () => void) { row.notify = notify; row.active = true; },
      removeEventListener() { row.active = false; },
    };
  });
  const navigatorScene = {
    documentSyncJson: '{"layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}',
    selectionJson: "[]", activeUtility: "", editingOptions: {}, viewMode: "navigator",
  } as const;
  const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "scale-only", controllerId: "raster", componentKind: "paint2d", paint2d: navigatorScene as never }} onAction={() => {}} />);
  await act(async () => {});
  const canvas = view.container.querySelector("canvas")!;
  const resolution = () => queries.filter(row => row.active && row.query.startsWith("(resolution:"));
  expect(resolution().map(row => row.query)).toEqual(["(resolution: 1dppx)"]);
  for (const scale of rasterBackingStore.scaleOnly) {
    const [prior] = resolution();
    vi.stubGlobal("devicePixelRatio", scale);
    act(() => prior!.notify!());
    expect(resolution().map(row => row.query)).toEqual([`(resolution: ${scale}dppx)`]);
    expect(prior!.active).toBe(false);
    const independent = new Vector3(width, height, 0).multiplyScalar(scale).round();
    expect([canvas.width, canvas.height]).toEqual([independent.x, independent.y]);
    vi.stubGlobal("devicePixelRatio", scale + 1);
    act(() => prior!.notify!());
    expect([canvas.width, canvas.height]).toEqual([independent.x, independent.y]);
  }
  const [last] = resolution();
  const finalBacking = [canvas.width, canvas.height];
  view.unmount();
  expect(resolution()).toEqual([]);
  act(() => last!.notify!());
  expect([canvas.width, canvas.height]).toEqual(finalBacking);
});

for (const wheelCount of wheelHandoff.counts) it(`keeps an active pan private after ${wheelCount} wheel steps`, async () => {
  await uiI18n.changeLanguage("en");
  const frames = new Map<number, FrameRequestCallback>();
  let frameId = 0;
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => { frames.set(++frameId, callback); return frameId; });
  vi.stubGlobal("cancelAnimationFrame", (id: number) => { frames.delete(id); });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(() => new DOMRect(0, 0, wheelHandoff.surface, wheelHandoff.surface));
  const cameras: { x: number; y: number; zoom: number }[] = [];
  const paint2d = {
    documentSyncJson: '{"layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}',
    selectionJson: "[]", activeUtility: "", editingOptions: {}, viewMode: "navigator",
  } as const;
  const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "wheel-pan", controllerId: "raster", componentKind: "paint2d", paint2d: paint2d as never }}
    onAction={action => { if (action.action === "setCamera") cameras.push((action.args as { camera: typeof cameras[number] }).camera); }} />);
  await act(async () => {});
  const surface = view.getByRole("application", { name: "Raster navigator" });
  surface.setPointerCapture = () => {};
  surface.hasPointerCapture = () => false;
  const [x, y] = wheelHandoff.anchor, [dx, dy] = wheelHandoff.pan;
  for (let i = 0; i < wheelCount; i++) fireEvent.wheel(surface, { clientX: x, clientY: y, deltaY: wheelHandoff.delta });
  expect(cameras).toHaveLength(1);
  fireEvent.pointerDown(surface, { pointerId: 1, button: 1, clientX: x, clientY: y });
  fireEvent.pointerMove(surface, { pointerId: 1, buttons: 4, clientX: x + dx, clientY: y + dy });
  act(() => {
    const ready = [...frames.values()];
    frames.clear();
    ready.forEach(frame => frame(performance.now()));
  });
  const publications = Math.min(wheelCount, 2);
  expect(cameras).toHaveLength(publications);
  expect(cameras[publications - 1]!.zoom).toBeCloseTo(1.1 ** wheelCount);
  expect(cameras.every(camera => camera.x === 0 && camera.y === 0)).toBe(true);
  fireEvent.pointerUp(surface, { pointerId: 1, button: 1, clientX: x + dx, clientY: y + dy });
  expect(cameras).toHaveLength(publications + 1);
  const prior = cameras[publications - 1]!, last = cameras[publications]!;
  const independent = new Vector3(dx, dy, 0).divideScalar(prior.zoom).negate();
  expect(last.x).toBeCloseTo(independent.x, 12);
  expect(last.y).toBeCloseTo(independent.y, 12);
  expect(last.zoom).toBe(prior.zoom);
});

for (const count of ledgerScale.counts) it(`indexes equivalent image uploads across ${count} raster layers`, () => {
  const buffers = new Map<string, number>();
  const upload = vi.fn((key: string, bytes: Uint8Array) => { buffers.set(key, Buffer.from(bytes).readUInt16BE()); });
  const share = vi.fn((source: string, key: string) => {
    const value = buffers.get(source);
    if (value === undefined) return false;
    buffers.set(key, value);
    return true;
  });
  const sink: Paint2dImageSink = { uploadRasterImageKey: upload, shareRasterImageKey: share, releaseRasterImageKey: key => { buffers.delete(key); }, holdsRasterImageKey: key => buffers.has(key) };
  const ledger = new Paint2dImageLedger(data => Buffer.from(data, "base64"));
  const assets = Object.fromEntries(Array.from({ length: count }, (_, index) => {
    const body = Buffer.alloc(2);
    body.writeUInt16BE(index);
    return [`layer-${index}`, { digest: fnv(body), data: body.toString("base64") }];
  }));
  let scanned = 0;
  const iterate = Map.prototype[Symbol.iterator];
  const visit = vi.spyOn(Map.prototype, Symbol.iterator).mockImplementation(function (this: Map<unknown, unknown>) {
    scanned += this.size;
    return iterate.call(this);
  });
  try { ledger.sync(sink, assets); }
  finally { visit.mockRestore(); }
  expect(scanned).toBeLessThanOrEqual(count);
  expect(upload).toHaveBeenCalledTimes(count);
  expect(share).not.toHaveBeenCalled();

  const first = assets["layer-0"]!, last = assets[`layer-${count - 1}`]!;
  ledger.sync(sink, { "layer-0": first, copy: { digest: first.digest }, other: { digest: last.digest } });
  expect(share.mock.calls).toEqual([["layer-0", "copy"], [`layer-${count - 1}`, "other"]]);
  ledger.sync(sink, { copy: { digest: first.digest }, other: { digest: last.digest } });
  buffers.delete("copy");
  ledger.forgetUnheld(sink);
  ledger.sync(sink, { copy: first, other: { digest: last.digest }, duplicate: { digest: last.digest } });
  expect(upload).toHaveBeenCalledTimes(count + 1);
  expect(share).toHaveBeenLastCalledWith("other", "duplicate");
  expect([...buffers]).toEqual([["other", count - 1], ["copy", 0], ["duplicate", count - 1]]);
});

describe("raster images by content", () => {
  it("publishes the hash an independent implementation derives", () => {
    for (const image of Object.values(images)) expect(`${windowResourceTextDigest([image.text])}.${image.text.length}`).toBe(image.content);
    const mixed = "Außenwand 🧱".repeat(5000);
    expect(windowResourceTextDigest([mixed, "x"])).toBe(fnv(encoder.encode(`${mixed}x`)));
  });

  it("asks only for what the page lacks across an edit sequence, and the host reads the pixels", async () => {
    const { panes: [pane], settle, assets, retire } = mount();
    for (const step of fixture.steps) {
      const scene = { assets: named(step.assets), hidden: step.hidden, moved: step.moved };
      pane!.log.length = 0;
      pane!.publish(scene);
      expect(pane!.log, step.name).toEqual(step.asks);
      if (step.asks.length > 0) pane!.answer(scene);
      await settle();
      expect(pane!.asked.size, step.name).toBe(0);
      for (const [id, name] of Object.entries(step.assets)) {
        const decoded = await sharp(Buffer.from(assets()[id]!.data!, "base64")).ensureAlpha().raw().toBuffer();
        expect(decoded.equals(pixelsOf(name as ImageName)), `${step.name} ${id}`).toBe(true);
      }
    }
    retire();
  });

  it("asks again on a new page and not in a second window of the same page", async () => {
    const scene = { assets: named({ a: "red" }) };
    const first = mount();
    first.panes[0]!.publish(scene);
    first.panes[0]!.answer(scene);
    await first.settle();
    const second = mount();
    second.panes[0]!.publish(scene);
    expect(second.panes[0]!.log).toEqual([]);
    expect(second.assets().a!.data).toBe(images.red.data);
    cleanup();
    fresh();
    const reloaded = mount();
    reloaded.panes[0]!.publish(scene);
    expect(reloaded.panes[0]!.log).toEqual(["red"]);
    reloaded.retire();
  });

  it("asks anew for an image whose request was never answered, until it arrives", async () => {
    vi.useFakeTimers();
    const scene = { assets: named({ a: "red" }) };
    const { panes: [pane], assets, settle, retire } = mount();
    const wait = (milliseconds: number) => act(async () => { await vi.advanceTimersByTimeAsync(milliseconds); });
    pane!.publish(scene);
    await wait(SCENE_IMAGE_STALL_MILLISECONDS - 1);
    expect(pane!.log).toEqual(["red"]);
    await wait(1);
    expect(pane!.log).toEqual(["red", "red"]);
    pane!.answer(scene);
    await settle();
    expect(assets().a!.data).toBe(images.red.data);
    await wait(SCENE_IMAGE_STALL_MILLISECONDS * 3);
    expect(pane!.log).toEqual(["red", "red"]);
    retire();
  });

  it("takes pushed pages nothing asked for and ignores one it already holds", async () => {
    const { panes: [pane], settle, assets, retire } = mount();
    const scene = { assets: named({ a: "red" }) };
    pane!.publish(scene, frame(images.red.content, images.red.text));
    await settle();
    expect(pane!.log).toEqual([]);
    expect(assets().a!.data).toBe(images.red.data);
    pane!.publish({ assets: named({ a: "red", b: "green" }) }, frame(images.red.content, "tampered") + frame(images.green.content, images.green.text));
    await settle();
    expect(pane!.log).toEqual([]);
    expect(assets().a!.data).toBe(images.red.data);
    expect(assets().b!.data).toBe(images.green.data);
    retire();
  });

  it("keeps the previous picture after gone and asks again with the new render's reference", async () => {
    const { panes: [pane], settle, assets, retire } = mount();
    const session = new Map<string, string>();
    const sink: Paint2dImageSink = { uploadRasterImageKey: (key, bytes) => void session.set(key, Buffer.from(bytes).toString("base64")), shareRasterImageKey: () => false, releaseRasterImageKey: (key) => void session.delete(key), holdsRasterImageKey: (key) => session.has(key) };
    const ledger = new Paint2dImageLedger((data) => Buffer.from(data, "base64"));
    const red = { assets: named({ a: "red" }) };
    pane!.publish(red);
    pane!.answer(red);
    await settle();
    ledger.sync(sink, assets());
    const blue = { assets: named({ a: "blue" }) };
    pane!.publish(blue);
    pane!.publish(blue, `${address(images.blue.content)} gone\n`);
    ledger.sync(sink, assets());
    expect(pane!.asked.size).toBe(0);
    expect(session.get("a")).toBe(images.red.data);
    pane!.log.length = 0;
    pane!.publish({ ...blue, moved: 1 });
    expect(pane!.log).toEqual(["blue"]);
    pane!.answer(blue);
    await settle();
    ledger.sync(sink, assets());
    expect(session.get("a")).toBe(images.blue.data);
    retire();
  });

  it("treats a pending entry and one with nothing as not here: no request, no release, no crash", async () => {
    const { panes: [pane], settle, assets, retire } = mount();
    pane!.publish({ assets: { a: { digest: "not-materialized", mime: "image/png", pending: true }, b: {}, c: { mime: "image/png", width: 1, height: 1 } } });
    await settle();
    expect(pane!.log).toEqual([]);
    const released: string[] = [];
    const uploads: string[] = [];
    const ledger = new Paint2dImageLedger((data) => Buffer.from(data, "base64"));
    const sink: Paint2dImageSink = { uploadRasterImageKey: (key) => void uploads.push(key), shareRasterImageKey: () => false, releaseRasterImageKey: (key) => void released.push(key), holdsRasterImageKey: () => true };
    ledger.sync(sink, { a: { digest: "d", data: images.red.data } });
    ledger.sync(sink, assets());
    expect([uploads, released, ledger.shows("a"), ledger.shows("b")]).toEqual([["a"], [], true, false]);
    retire();
  });

  it("keeps the previous picture of a painted layer, a mask and an uncached undo until the new key's image arrives", () => {
    const session = new Map<string, string>();
    const released: string[] = [];
    const sink: Paint2dImageSink = {
      uploadRasterImageKey: (key, bytes) => void session.set(key, Buffer.from(bytes).toString("base64")),
      shareRasterImageKey: (source, key) => session.has(source) && !!session.set(key, session.get(source)!),
      releaseRasterImageKey: (key) => void (released.push(key), session.delete(key)),
      holdsRasterImageKey: (key) => session.has(key),
    };
    const ledger = new Paint2dImageLedger((data) => Buffer.from(data, "base64"));
    const here = (name: ImageName) => ({ digest: images[name].digest, mime: "image/png", data: images[name].data });
    const coming = (name: ImageName) => entry(name);
    const slots = (layer: string, mask: string) => paint2dImageSlots(JSON.stringify({ layers: [{ id: "group", kind: "group", children: [{ id: "sky", kind: "pixel", imageKey: layer, mask: { imageKey: mask } }] }] }));
    ledger.sync(sink, { red: here("red"), white: here("white") }, slots("red", "white"));
    ledger.sync(sink, { blue: coming("blue"), green: coming("green") }, slots("blue", "green"));
    expect([...session]).toEqual([["blue", images.red.data], ["green", images.white.data]]);
    expect([released.sort(), ledger.shows("blue"), ledger.shows("green")]).toEqual([["red", "white"], true, true]);
    ledger.sync(sink, { late: { digest: "late", mime: "image/png", pending: true }, green: here("green") }, slots("late", "green"));
    expect([session.get("late"), session.get("green")]).toEqual([images.red.data, images.green.data]);
    ledger.sync(sink, { late: here("blue"), green: here("green") }, slots("late", "green"));
    expect(session.get("late")).toBe(images.blue.data);
    ledger.sync(sink, { red: coming("red"), green: here("green") }, slots("red", "green"));
    expect([...session].sort()).toEqual([["green", images.green.data], ["red", images.blue.data]]);
    ledger.sync(sink, { red: here("red"), green: here("green") }, slots("red", "green"));
    expect(session.get("red")).toBe(images.red.data);
    ledger.sync(sink, {}, {});
    expect(session.size).toBe(0);
  });

  it("splits the missing images between two surfaces of one page", () => {
    const big = (index: number) => {
      const digest = `big-${index}`;
      return { digest, mime: "image/png", width: 1, height: 1, content: `${index.toString(16).padStart(16, "0")}.${600 * 1024}` };
    };
    const { panes, retire } = mount(2);
    const asked: string[][] = [];
    for (const pane of panes) {
      const keys: string[] = [];
      asked.push(keys);
      pane!.asked.set = ((key: string) => (keys.push(key), pane!.asked)) as never;
    }
    const scene = { assets: Object.fromEntries([1, 2, 3, 4].map((index) => [`l${index}`, big(index)])) };
    panes[0]!.publish(scene);
    panes[1]!.publish(scene);
    expect(asked.map((keys) => keys.map((key) => Number.parseInt(key.split(".").at(-2)!, 16)))).toEqual([[1, 2], [3, 4]]);
    retire();
  });

  it("asks for the next images in the same turn the answer arrives, and the scheduler sends them as soon as the refresh ends", async () => {
    const sent: string[] = [];
    const scheduler = createTreeWindowSchedulerV1({ refresh: (body) => sent.push(body) });
    const key = (index: number) => `${WINDOW_RESOURCE.prefix}${owner}.000000000000000${index}.9`;
    scheduler.setFormPage("body", key(1), 1);
    await Promise.resolve();
    scheduler.setFormPage("body", key(2), 1);
    await Promise.resolve();
    expect(sent).toEqual(["body"]);
    scheduler.settled("body");
    expect(sent).toEqual(["body", "body"]);
    const { panes: [pane], retire } = mount();
    const half = images.red.text.length / 2;
    const scene = { assets: named({ a: "red", b: "green" }) };
    pane!.publish(scene);
    pane!.publish(scene, frame(images.red.content, images.red.text));
    expect([...pane!.asked.keys()].map(nameOf), `no idle turn after ${half}`).toEqual(["green"]);
    retire();
  });

  it("cancels loading, keeps what is shown, and resumes by button or when the images change", async () => {
    await uiI18n.changeLanguage("de");
    const { panes: [pane], settle, retire } = mount();
    const scene = { assets: named({ a: "red" }) };
    pane!.publish(scene);
    const button = () => pane!.view().container.querySelector<HTMLButtonElement>("[data-paint2d-image-progress] button")!;
    expect(pane!.view().container.querySelector('[role="status"]')!.textContent).toBe(PAINT2D_IMAGE_LABELS.de.loading);
    expect(button().textContent).toBe(PAINT2D_IMAGE_LABELS.de.cancel);
    act(() => button().click());
    await settle();
    expect(pane!.asked.size).toBe(0);
    expect(pane!.view().container.querySelector('[role="status"]')!.textContent).toBe(PAINT2D_IMAGE_LABELS.de.cancelled);
    pane!.publish({ ...scene, moved: 3 });
    expect(pane!.asked.size).toBe(0);
    act(() => button().click());
    await settle();
    expect([...pane!.asked.keys()].map(nameOf)).toEqual(["red"]);
    act(() => button().click());
    await settle();
    pane!.publish({ assets: named({ a: "blue" }) });
    await settle();
    expect([...pane!.asked.keys()].map(nameOf)).toEqual(["blue"]);
    await uiI18n.changeLanguage("en");
    expect(button().textContent).toBe(PAINT2D_IMAGE_LABELS.en.cancel);
    retire();
  });

  it("releases no image while a surface names it, and unused ones only beyond the budget", () => {
    const cache = new SceneImageCache(8);
    const holder = {};
    cache.name(holder, ["kept"]);
    cache.put("kept", "0123456789");
    cache.put("a", "abcd");
    cache.put("b", "efgh");
    cache.get("a");
    cache.put("c", "ijkl");
    expect(["kept", "a", "b", "c"].map((digest) => cache.has(digest))).toEqual([true, true, false, true]);
    cache.forget(holder);
    expect(["kept", "a", "b", "c"].map((digest) => cache.has(digest))).toEqual([false, true, false, true]);
  });

  it("resolves the same lane and images to one string that no reader parses twice", () => {
    const lane = JSON.stringify(named({ a: "red" }));
    const lookup = () => images.red.data;
    const text = resolvePaint2dAssets(lane, lookup);
    expect(resolvePaint2dAssets(lane, lookup)).toBe(text);
    expect(JSON.parse(text)).toEqual(parsePaint2dAssets(text));
    expect(JSON.parse(text).a).toEqual({ digest: "digest-of-red", mime: "image/png", width: 3, height: 2, data: images.red.data });
    const inline = JSON.stringify({ a: { digest: "d", mime: "image/png", width: 3, height: 2, data: images.red.data } });
    expect(resolvePaint2dAssets(inline, () => undefined)).toBe(inline);
  });

  it("shows a placeholder over a layer that never had a picture, and none once it has one", async () => {
    await uiI18n.changeLanguage("en");
    const scene = (assets: AnyRecord) => ({ documentSyncJson: JSON.stringify({ layers: [{ id: "sky", name: "Sky", kind: "pixel", imageKey: "a", width: 8, height: 4 }] }), assetsJson: JSON.stringify(assets), cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: "[]", activeUtility: "", brushSize: 12, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 8, height: 4, bilinear: true } }, viewMode: "navigator" as const });
    const host = (assets: AnyRecord) => <Paint2dHost node={{ type: "componentScene", surfaceId: "blank", controllerId: "raster", componentKind: "paint2d", paint2d: scene(assets) as never }} onAction={() => {}} />;
    vi.useFakeTimers();
    const view = render(host({ a: { digest: "p", mime: "image/png", pending: true } }));
    expect(view.queryByRole("img", { name: /Sky/ })).toBeNull();
    act(() => { vi.advanceTimersByTime(PAINT2D_PLACEHOLDER_DELAY_MILLISECONDS); });
    expect(view.getByRole("img", { name: `Sky: ${PAINT2D_IMAGE_LABELS.en.placeholder}` }).querySelector("polygon")!.getAttribute("points")).toBe("-4,-2 4,-2 4,2 -4,2");
    view.rerender(host({ a: { digest: "digest-of-red", mime: "image/png", width: 3, height: 2, data: images.red.data } }));
    expect(view.queryByRole("img", { name: /Sky/ })).toBeNull();
    view.rerender(host({ a: { digest: "next", mime: "image/png", pending: true } }));
    expect(view.queryByRole("img", { name: /Sky/ })).toBeNull();
  });

  it("only watches the camera while a placeholder may be needed", () => {
    vi.useFakeTimers();
    const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
    const layer = { id: "a", name: "Sky", visible: true, locked: false, width: 1, height: 1, imageKey: "k", matrix: [1, 0, 0, 1, 0, 0], target: "pixels" as const };
    const observe = camera.subscribe;
    const retire = vi.fn();
    const subscribe = vi.spyOn(camera, "subscribe").mockImplementation(listener => {
      const unsubscribe = observe(listener);
      return () => { unsubscribe(); retire(); };
    });
    const view = render(<Paint2dImagePlaceholders layers={[]} camera={camera} />);
    expect(subscribe).not.toHaveBeenCalled();
    view.rerender(<Paint2dImagePlaceholders layers={[layer]} camera={camera} />);
    expect(subscribe).toHaveBeenCalledOnce();
    act(() => { vi.advanceTimersByTime(PAINT2D_PLACEHOLDER_DELAY_MILLISECONDS - 1); });
    view.rerender(<Paint2dImagePlaceholders layers={[]} camera={camera} />);
    expect(retire).toHaveBeenCalledOnce();
    act(() => { vi.advanceTimersByTime(1000); });
    expect(view.queryByRole("img")).toBeNull();
  });

  it("calls nothing missing for the first image of a blank layer or a new mask, and missing for an image a loaded document names", () => {
    const sink: Paint2dImageSink = { uploadRasterImageKey: () => {}, shareRasterImageKey: () => true, releaseRasterImageKey: () => {}, holdsRasterImageKey: () => true };
    const ledger = new Paint2dImageLedger((data) => Buffer.from(data, "base64"));
    const slots = (imageKey?: string, mask?: string) => paint2dImageSlots(JSON.stringify({ layers: [{ id: "sky", kind: "pixel", imageKey, ...(mask ? { mask: { imageKey: mask } } : {}) }] }));
    const coming = { digest: "d", mime: "image/png", pending: true };
    ledger.sync(sink, { a: coming }, slots("a"));
    expect(ledger.first("a")).toBe(false);
    ledger.reset();
    ledger.sync(sink, {}, slots());
    ledger.sync(sink, { b: coming, m: coming }, slots("b", "m"));
    ledger.sync(sink, { b: coming, m: coming }, slots("b", "m"));
    expect([ledger.first("b"), ledger.first("m"), ledger.shows("b")]).toEqual([true, true, false]);
  });

  it.each(["paintBrush", "paintEraser", "paintPencil", "paintGradient"])("keeps the finished %s preview on a blank layer until its image arrives", async (utility) => {
    await uiI18n.changeLanguage("en");
    vi.useFakeTimers();
    vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
    const calls: { canvas: HTMLCanvasElement; name: string }[] = [];
    const contexts = new Map<HTMLCanvasElement, unknown>();
    const spy = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(function (this: HTMLCanvasElement) {
      const canvas = this;
      if (!contexts.has(canvas)) contexts.set(canvas, new Proxy({} as Record<string, unknown>, {
        get: (target, name: string) => (name in target ? target[name] : (...args: unknown[]) => {
          calls.push({ canvas, name });
          if (name === "createImageData" || name === "getImageData") return { data: new Uint8ClampedArray(Number(args.at(-2)) * Number(args.at(-1)) * 4), width: args.at(-2), height: args.at(-1) };
          return { addColorStop: () => {} };
        }),
        set: (target, name: string, value) => ((target[name] = value), true),
      }));
      return contexts.get(canvas) as never;
    } as never);
    const host = document.createElement("div");
    host.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 100 }) as DOMRect;
    const layer = (imageKey?: string) => JSON.stringify({ layers: [{ kind: "pixel", id: "p", width: 8, height: 8, ...(imageKey ? { imageKey } : {}) }] });
    const props = { selectionJson: '["p"]', activeUtility: utility, brushSize: 2, brushOpacity: 1, brushColor: "#2878dc", paintTarget: "pixels" as const, maskValue: 255, paintTools: { ...DEFAULT_PAINT_TOOLS, gradientStops: [{ at: 0, color: "#000000" }, { at: 65536, color: "#ffffff" }] }, camera: { current: { x: 0, y: 0, zoom: 8 } }, container: { current: host }, dispatch: vi.fn(async () => undefined), onWheel: () => {}, onCameraChange: () => {} };
    const overlay = (documentJson: string, assets: AnyRecord) => <PixelEditingOverlay {...props} documentJson={documentJson} assetsJson={JSON.stringify(assets)} assetExtentsJson="{}" />;
    const view = render(overlay(layer(), {}));
    const surface = view.getByRole("application", { name: "Image editor" });
    surface.setPointerCapture = () => {};
    surface.releasePointerCapture = () => {};
    surface.hasPointerCapture = () => true;
    const fire = (type: string, x: number) => act(() => { surface.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerId: 1, button: 0, clientX: x, clientY: 50 })); });
    fire("pointerdown", 40);
    fire("pointermove", 60);
    act(() => { vi.advanceTimersByTime(50); });
    fire("pointerup", 62);
    const live = view.container.querySelector<HTMLCanvasElement>("[data-live-stroke]")!;
    const ink = live.previousElementSibling!.previousElementSibling as HTMLCanvasElement;
    const gradient = utility === "paintGradient";
    calls.length = 0;
    view.rerender(overlay(layer("new"), { new: { digest: "next", mime: "image/png", pending: true } }));
    await act(async () => { await vi.advanceTimersByTimeAsync(20000); });
    const cleared = () => calls.filter((call) => call.canvas === (gradient ? ink : live) && call.name === "clearRect").length;
    const filled = () => calls.filter((call) => call.canvas === ink && call.name === "fillRect").length;
    if (gradient) expect(calls.filter((call) => call.canvas === ink && (call.name === "clearRect" || call.name === "fillRect")).at(-1)?.name).toBe("fillRect");
    else expect(cleared()).toBe(0);
    if (gradient) {
      calls.length = 0;
      view.rerender(<PixelEditingOverlay {...props} activeUtility="paintBrush" documentJson={layer("new")} assetsJson={JSON.stringify({ new: { digest: "next", mime: "image/png", pending: true } })} assetExtentsJson="{}" />);
      await act(async () => { await vi.advanceTimersByTimeAsync(100); });
      expect(calls.filter((call) => call.canvas === ink && (call.name === "clearRect" || call.name === "fillRect")).at(-1)?.name).toBe("fillRect");
      view.rerender(overlay(layer("new"), { new: { digest: "next", mime: "image/png", pending: true } }));
      await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    }
    calls.length = 0;
    view.rerender(overlay(layer("new"), { new: { digest: "next", mime: "image/png", data: images.red.data } }));
    await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    expect(cleared()).toBeGreaterThan(0);
    if (gradient) expect(filled()).toBe(0);
    spy.mockRestore();
    vi.unstubAllGlobals();
  });

  it("holds every finished stroke, drops each when its image shows and a refused one at once", async () => {
    await uiI18n.changeLanguage("en");
    vi.useFakeTimers();
    vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
    const spy = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation((() => new Proxy({} as Record<string, unknown>, { get: (target, name: string) => (name in target ? target[name] : (...args: unknown[]) => ({ data: new Uint8ClampedArray(name === "createImageData" ? Number(args[0]) * Number(args[1]) * 4 : 0) })), set: (target, name: string, value) => ((target[name] = value), true) })) as never);
    const host = document.createElement("div");
    host.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 100 }) as DOMRect;
    const sent: Record<string, unknown>[] = [];
    const dispatch = vi.fn((_action: string, args?: Record<string, unknown>) => { sent.push(args!); return sent.length === 2 ? Promise.resolve({ kind: "refused" }) : new Promise<unknown>(() => {}); });
    const overlay = (imageKey: string | undefined, presses: AnyRecord, assets: AnyRecord) => <PixelEditingOverlay documentJson={JSON.stringify({ presses, layers: [{ kind: "pixel", id: "p", width: 8, height: 8, ...(imageKey ? { imageKey } : {}) }] })} assetsJson={JSON.stringify(assets)} assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintBrush" brushSize={2} brushOpacity={0.5} brushColor="#2878dc" paintTarget="pixels" maskValue={255} camera={{ current: { x: 0, y: 0, zoom: 8 } }} container={{ current: host }} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} />;
    const view = render(overlay(undefined, {}, {}));
    const surface = view.getByRole("application", { name: "Image editor" });
    surface.setPointerCapture = () => {};
    surface.releasePointerCapture = () => {};
    surface.hasPointerCapture = () => true;
    const stroke = () => {
      for (const [type, x] of [["pointerdown", 40], ["pointermove", 60], ["pointerup", 62]] as const) act(() => { surface.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerId: 1, button: 0, clientX: x, clientY: 50 })); });
    };
    const frozen = () => [...view.container.querySelectorAll<HTMLElement>("[data-held-previews] canvas")].map((canvas) => canvas.dataset.heldPress);
    for (let index = 0; index < 4; index++) {
      stroke();
      await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    }
    const press = sent.map((args) => args.press as string);
    expect(new Set(press).size).toBe(4);
    expect(frozen()).toEqual([press[0], press[2]]);
    await act(async () => { await vi.advanceTimersByTimeAsync(20000); });
    expect(frozen()).toEqual([press[0], press[2]]);
    view.rerender(overlay("one", { p: { applied: [press[0]] } }, { one: { digest: "one", pending: true } }));
    await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    expect(frozen()).toEqual([press[0], press[2]]);
    view.rerender(overlay("one", { p: { applied: [press[0]] } }, { one: { digest: "one", mime: "image/png", data: images.red.data } }));
    await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    expect(frozen()).toEqual([press[2]]);
    spy.mockRestore();
    vi.unstubAllGlobals();
  });

  it("holds a keyboard-committed gradient until its image arrives", async () => {
    await uiI18n.changeLanguage("en");
    vi.useFakeTimers();
    vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
    const calls: { canvas: HTMLCanvasElement; name: string }[] = [];
    const spy = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(function (this: HTMLCanvasElement) {
      const canvas = this;
      return new Proxy({} as Record<string, unknown>, { get: (target, name: string) => (name in target ? target[name] : () => (calls.push({ canvas, name }), { addColorStop: () => {} })), set: (target, name: string, value) => ((target[name] = value), true) }) as never;
    } as never);
    const host = document.createElement("div");
    host.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 100 }) as DOMRect;
    const dispatch = vi.fn(async () => undefined);
    const overlay = (imageKey?: string) => <PixelEditingOverlay documentJson={JSON.stringify({ layers: [{ kind: "pixel", id: "p", width: 8, height: 8, ...(imageKey ? { imageKey } : {}) }] })} assetsJson={JSON.stringify(imageKey ? { [imageKey]: { digest: "next", mime: "image/png", pending: true } } : {})} assetExtentsJson="{}" selectionJson='["p"]' activeUtility="paintGradient" paintTools={{ ...DEFAULT_PAINT_TOOLS, gradientStops: [{ at: 0, color: "#000000" }, { at: 65536, color: "#ffffff" }] }} brushSize={2} brushOpacity={1} brushColor="#2878dc" paintTarget="pixels" maskValue={255} camera={{ current: { x: 0, y: 0, zoom: 8 } }} container={{ current: host }} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} />;
    const view = render(overlay());
    const surface = view.getByRole("application", { name: "Image editor" });
    for (const key of ["Enter", "Enter", "ArrowRight", "Enter"]) act(() => { surface.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, key })); });
    calls.length = 0;
    await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    expect(dispatch.mock.calls.map((call: unknown[]) => call[0])).toContain("paintGradient");
    view.rerender(overlay("new"));
    await act(async () => { await vi.advanceTimersByTimeAsync(20000); });
    const ink = view.container.querySelector("[data-live-stroke]")!.previousElementSibling!.previousElementSibling;
    expect(calls.filter((call) => call.canvas === ink && (call.name === "clearRect" || call.name === "fillRect")).at(-1)?.name).toBe("fillRect");
    spy.mockRestore();
    vi.unstubAllGlobals();
  });

  it.each([
    { name: "soft translucent brushes", blend: "over" as const, refused: [] as number[], undone: [] as number[], layers: 1 },
    { name: "an eraser", blend: "dest-out" as const, refused: [] as number[], undone: [] as number[], layers: 1 },
    { name: "a multiply brush", blend: "multiply" as const, refused: [] as number[], undone: [] as number[], layers: 1 },
    { name: "refused strokes", blend: "over" as const, refused: [3, 11], undone: [] as number[], layers: 1 },
    { name: "undo while an image transfers", blend: "over" as const, refused: [] as number[], undone: [8], layers: 1 },
    { name: "two layers interleaved", blend: "over" as const, refused: [5], undone: [12], layers: 2 },
  ])("20 strokes in 2 s with a 500 ms image transfer show every stroke exactly once: $name", { timeout: 60000 }, async ({ blend, refused, undone, layers }) => {
    const side = 24;
    const solid = (color: readonly number[]) => Buffer.from(Array.from({ length: side * side }, () => color).flat());
    const dab = (index: number) => {
      const pixels = Buffer.alloc(side * side * 4);
      const [cx, cy] = [4 + ((index * 7) % 16), 4 + ((index * 5) % 16)];
      for (let at = 0; at < side * side; at++) pixels.set([200, (index * 40) % 255, 30, Math.max(0, Math.round(110 - 18 * Math.hypot((at % side) - cx, Math.floor(at / side) - cy)))], at * 4);
      return pixels;
    };
    const raw = { width: side, height: side, channels: 4 as const };
    const compose = async (strokes: readonly number[]) => sharp(solid([40, 90, 140, 255]), { raw }).composite(strokes.map((index) => ({ input: dab(index), raw, blend }))).raw().toBuffer();
    const show = async (image: readonly number[], previews: readonly number[]) => sharp(await compose(image), { raw }).composite(previews.map((index) => ({ input: dab(index), raw, blend }))).raw().toBuffer();
    const layerOf = (index: number) => `layer-${index % layers}`;
    const held = new HeldPreviews();
    const images = new Map<string, number[]>([["", []]]);
    const state = Object.fromEntries(Array.from({ length: layers }, (_, layer) => [`layer-${layer}`, { applied: [] as number[], ledger: { applied: [] as string[], refused: [] as string[], withdrawn: [] as string[] }, named: "", shown: "", transfer: undefined as { digest: string; done: number } | undefined }]));
    const publication = () => ({ presses: Object.fromEntries(Object.entries(state).map(([id, layer]) => [id, layer.ledger as PressLedger])), picture: (id: string) => ({ named: state[id]!.named, shown: state[id]!.shown }) });
    const drawn: number[] = [];
    const dead = new Set<number>();
    const events: { at: number; run: () => void }[] = [];
    const publish = (id: string) => {
      const layer = state[id]!;
      layer.named = layer.applied.join(",");
      images.set(layer.named, [...layer.applied]);
    };
    for (let index = 0; index < 20; index++) {
      events.push({ at: index * 100, run: () => { drawn.push(index); held.add(`p${index}`, layerOf(index), "pixels", ""); } });
      events.push({ at: index * 100 + 40, run: () => {
        const layer = state[layerOf(index)]!;
        if (refused.includes(index)) { layer.ledger.refused.push(`p${index}`); dead.add(index); return; }
        layer.applied.push(index);
        layer.ledger.applied.push(`p${index}`);
        publish(layerOf(index));
      } });
    }
    for (const index of undone) events.push({ at: index * 100 + 260, run: () => {
      const layer = state[layerOf(index)]!;
      layer.applied = layer.applied.filter((entry) => entry !== index);
      layer.ledger.applied = layer.ledger.applied.filter((press) => press !== `p${index}`);
      layer.ledger.withdrawn.push(`p${index}`);
      dead.add(index);
      publish(layerOf(index));
    } });
    let frames = 0, shownImages = 0;
    for (let now = 0; now <= 4000; now += 20) {
      for (const event of events.filter((event) => event.at === now)) event.run();
      for (const layer of Object.values(state)) {
        if (layer.transfer && now >= layer.transfer.done) { layer.shown = layer.transfer.digest; layer.transfer = undefined; shownImages++; }
        if (!layer.transfer && layer.shown !== layer.named) layer.transfer = { digest: layer.named, done: now + 500 };
      }
      const gone = held.observe(publication());
      if (now % 100 !== 0 && now % 100 !== 40 && gone.length === 0) continue;
      for (const [id, layer] of Object.entries(state)) {
        const previews = held.entries.filter((entry) => entry.layerId === id).map((entry) => Number(entry.press.slice(1)));
        const image = images.get(layer.shown)!;
        const expected = drawn.filter((index) => layerOf(index) === id && !dead.has(index));
        const actual = await show(image, previews);
        const difference = (other: Buffer) => actual.reduce((worst, value, at) => Math.max(worst, Math.abs(value - other[at]!)), 0);
        const stale = image.filter((index) => dead.has(index));
        if (stale.length === 0) expect(difference(await compose(expected)), `${now} ms ${id}: image ${image} previews ${previews}`).toBeLessThanOrEqual(3);
        frames++;
      }
    }
    expect(held.entries).toEqual([]);
    expect(shownImages).toBeGreaterThan(1);
    expect(frames).toBeGreaterThan(40);
    const twice = await show([0, 1], [1]), once = await compose([0, 1]);
    expect(twice.equals(once)).toBe(false);
  });

  it("keeps an uncorrelated preview until other pixels show, and another user's image drops none of a correlated one", () => {
    const held = new HeldPreviews();
    held.add("a", "l", "pixels", "d0");
    expect(held.observe({ picture: () => ({ named: "d0", shown: "d0" }) })).toEqual([]);
    expect(held.observe({ picture: () => ({ named: "d1", shown: undefined }) })).toEqual([]);
    expect(held.observe({ picture: () => ({ named: "d1", shown: "d1" }) }).map((entry) => entry.press)).toEqual(["a"]);
    held.add("b", "l", "pixels", "d1");
    expect(held.observe({ presses: {}, picture: () => ({ named: "theirs", shown: "theirs" }) })).toEqual([]);
    held.add("c", "l", "pixels", "d1");
    expect(held.observe({ presses: { l: { applied: ["c"], oldest: "c" } }, picture: () => ({ named: "d3", shown: undefined }) })).toEqual([]);
    expect(held.observe({ presses: { l: { applied: ["c"], oldest: "c" } }, picture: () => ({ named: "d4", shown: "d3" }) }).map((entry) => entry.press)).toEqual(["b", "c"]);
  });

  it("finishes the image in progress before asking for the newer one, and shows it meanwhile", async () => {
    const big = (digest: string, letter: string) => {
      const text = JSON.stringify(letter.repeat(WINDOW_RESOURCE.pageBytes + 100));
      return { text, record: { digest, mime: "image/png", width: 1, height: 1, content: `${windowResourceTextDigest([text])}.${text.length}` } };
    };
    const old = big("old", "A"), next = big("new", "B");
    const { panes: [pane], settle, assets, retire } = mount();
    const asked: string[] = [];
    const set = pane!.asked.set.bind(pane!.asked);
    pane!.asked.set = ((key: string, page: number) => (asked.push(`${key.includes(old.record.content) ? "old" : "new"}:${page}`), set(key, page))) as never;
    pane!.asked.delete = ((key: string) => Map.prototype.delete.call(pane!.asked, key)) as never;
    const first = { assets: { a: old.record } }, second = { assets: { a: next.record } };
    pane!.publish(first);
    pane!.publish(first, frame(old.record.content, old.text.slice(0, WINDOW_RESOURCE.pageBytes)));
    asked.length = 0;
    pane!.publish(second);
    await settle();
    expect(asked.filter((entry) => entry.startsWith("new"))).toEqual([]);
    pane!.publish(second, frame(old.record.content, old.text.slice(WINDOW_RESOURCE.pageBytes), 2));
    await settle();
    await settle();
    expect(assets().a!.digest).toBe("old");
    expect(asked).toContain("new:1");
    retire();
  });

  it.each(["en", "de"] as const)("shows a named placeholder that follows the camera in %s", async (language) => {
    await uiI18n.changeLanguage(language);
    const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
    const layer = { id: "a", name: "Sky", visible: true, locked: false, width: 10, height: 20, imageKey: "k", matrix: [1, 0, 0, 1, -5, -10], target: "pixels" as const };
    vi.useFakeTimers();
    const view = render(<Paint2dImagePlaceholders layers={[layer]} camera={camera} />);
    act(() => { vi.advanceTimersByTime(PAINT2D_PLACEHOLDER_DELAY_MILLISECONDS); });
    const picture = view.getByRole("img", { name: `Sky: ${PAINT2D_IMAGE_LABELS[language].placeholder}` });
    expect(picture.querySelector("polygon")!.getAttribute("points")).toBe("-5,-10 5,-10 5,10 -5,10");
    act(() => { camera.current = { x: 5, y: 0, zoom: 2 }; });
    expect(picture.querySelector("polygon")!.getAttribute("points")).toBe("-20,-20 0,-20 0,20 -20,20");
  });
});
