import { Color, PerspectiveCamera, Scene, Vector2 } from "three";
import { renderWorldPicture } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🟦️.ts";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { PNG } from "pngjs";
import { ingestPickedMedia } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/📥️picked/🟦️.ts";
import { MEDIA_MAXIMUM_BYTES, memoryMediaStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/🟦️.ts";
import fixture from "./current-view-picture-png.json";

const draft = readFileSync(new URL("./current-view-media-batch.py", import.meta.url), "utf8");
const delimiter = "'".repeat(3), start = draft.indexOf("source=r" + delimiter) + ("source=r" + delimiter).length, end = draft.indexOf(delimiter, start);
if (start < 10 || end < start) throw Error("media helper draft missing");
const text = draft.slice(start, end).replace('import { ingestPickedMedia } from "../../../../../🏪️store/📦️blob/🎞️media/📥️picked/🟦️.ts";', 'const ingestPickedMedia = globalThis.__mediaProbeIngest;').replace('import { MEDIA_MAXIMUM_BYTES, type MediaStore } from "../../../../../🏪️store/📦️blob/🎞️media/🟦️.ts";', 'const MEDIA_MAXIMUM_BYTES = globalThis.__mediaProbeMaximum; type MediaStore = any;');
(globalThis as any).__mediaProbeIngest = ingestPickedMedia; (globalThis as any).__mediaProbeMaximum = MEDIA_MAXIMUM_BYTES;
const moduleText = new Bun.Transpiler({ loader: "ts" }).transformSync(text);
const { prepareCapturedMediaV1 } = await import(`data:text/javascript;base64,${Buffer.from(moduleText).toString("base64")}`);
const pictureDraft = readFileSync(new URL("./current-view-picture-batch.py", import.meta.url), "utf8"), pictureStart = pictureDraft.indexOf("helper=r" + delimiter) + ("helper=r" + delimiter).length, pictureEnd = pictureDraft.indexOf(delimiter, pictureStart);
if (pictureStart < 10 || pictureEnd < pictureStart) throw Error("picture helper draft missing");
const pictureText = pictureDraft.slice(pictureStart, pictureEnd).replace('import { renderWorldPicture, type WorldPictureView } from "./🟦️.ts";', 'const renderWorldPicture = globalThis.__mediaProbeRender; type WorldPictureView = any;');
(globalThis as any).__mediaProbeRender = renderWorldPicture;
const pictureModule = new Bun.Transpiler({ loader: "ts" }).transformSync(pictureText);
const { captureWorldPictureV1 } = await import(`data:text/javascript;base64,${Buffer.from(pictureModule).toString("base64")}`);

const png = () => new Blob([Buffer.from(fixture.base64, "base64")], { type: "image/png" });

test("the guarded PNG becomes the exact existing content-addressed media descriptor", async () => {
  const store = memoryMediaStore(), signal = new AbortController();
  const result = await prepareCapturedMediaV1({ picture: async () => png(), current: () => true, store, signal: signal.signal });
  expect(result).not.toBeNull();
  expect([result.width, result.height]).toEqual([fixture.width, fixture.height]);
  const parsed = JSON.parse(result.payload), manifest = await store.manifest(result.sha256);
  expect(parsed.uri).toBe(`blob:${result.sha256}`); expect(parsed.byteLength).toBe(png().size);
  const bytes = Buffer.from(await (await store.blob(manifest!)).arrayBuffer());
  const decoded = PNG.sync.read(bytes);
  expect([decoded.width, decoded.height, ...decoded.data]).toEqual([fixture.width, fixture.height, ...fixture.rgba]);
});

test("retirement and cancellation refuse media before any destination claim", async () => {
  const store = memoryMediaStore(), signal = new AbortController(); let live = true, deliver!: (value: Blob) => void;
  const pending = prepareCapturedMediaV1({ picture: () => new Promise<Blob>(resolve => { deliver = resolve; }), current: () => live, store, signal: signal.signal });
  live = false; deliver(png()); expect(await pending).toBeNull();
  signal.abort(); let called = false;
  expect(await prepareCapturedMediaV1({ picture: async () => { called = true; return png(); }, current: () => true, store, signal: signal.signal })).toBeNull();
  expect(called).toBe(false);
});


test("retirement during the media progress callback refuses the descriptor", async () => {
  const store = memoryMediaStore(), signal = new AbortController(); let live = true, seen = false;
  const result = await prepareCapturedMediaV1({ picture: async () => png(), current: () => live, store, signal: signal.signal, progress: () => { seen = true; live = false; } });
  expect(seen).toBe(true); expect(result).toBeNull();
  expect(await store.files()).toEqual([]);
});


test("the guarded renderer output enters the real media store only while its owner remains current", async () => {
  for (const retire of [false, true]) {
    const scene = new Scene(); scene.background = new Color("red"); const camera = new PerspectiveCamera(50, 2);
    const drawing = { current: false }, signal = new AbortController(), store = memoryMediaStore(); let live = true, deliver!: (blob: Blob) => void;
    let size = new Vector2(2, 1), ratio = 1, alpha = 1;
    const canvas = { toBlob: (callback: (blob: Blob) => void) => { deliver = callback; } } as unknown as HTMLCanvasElement;
    const gl = { domElement: canvas, capabilities: { maxTextureSize: 4096 }, getPixelRatio: () => ratio, setPixelRatio: (v: number) => { ratio = v; }, getSize: (out: Vector2) => out.copy(size), setSize: (w: number, h: number) => { size = new Vector2(w, h); }, getClearAlpha: () => alpha, setClearAlpha: (v: number) => { alpha = v; }, render: () => {} };
    const view = { gl, scene, camera, invalidate: () => {} } as never;
    const result = prepareCapturedMediaV1({ picture: (childSignal: AbortSignal) => captureWorldPictureV1({ read: () => view, canvas, camera, current: () => live, signal: childSignal, drawing, maximumBytes: MEDIA_MAXIMUM_BYTES }), current: () => live, store, signal: signal.signal });
    if (retire) live = false;
    deliver(png()); const captured = await result;
    if (retire) { expect(captured).toBeNull(); expect(await store.files()).toEqual([]); }
    else { expect(captured).not.toBeNull(); expect((await store.manifest(captured.sha256))?.byteLength).toBe(png().size); }
  }
});
