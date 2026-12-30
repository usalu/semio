import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Color, PerspectiveCamera, Scene, Vector2 } from "three";
import { PNG } from "pngjs";
import { renderWorldPicture } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🟦️.ts";
import fixture from "./current-view-picture-png.json";

const draft = readFileSync(new URL("./current-view-picture-batch.py", import.meta.url), "utf8");
const delimiter = "'".repeat(3), start = draft.indexOf("helper=r" + delimiter) + ("helper=r" + delimiter).length, end = draft.indexOf(delimiter, start);
if (start < 10 || end < start) throw Error("picture helper draft missing");
const text = draft.slice(start, end).replace('import { renderWorldPicture, type WorldPictureView } from "./🟦️.ts";', 'const renderWorldPicture = globalThis.__pictureProbeRender; type WorldPictureView = any;');
(globalThis as any).__pictureProbeRender = renderWorldPicture;
const moduleText = new Bun.Transpiler({ loader: "ts" }).transformSync(text);
const { captureWorldPictureV1 } = await import(`data:text/javascript;base64,${Buffer.from(moduleText).toString("base64")}`);
const contractPath = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📷️capture-contract/🟦️.ts", import.meta.url);
const contract = readFileSync(contractPath, "utf8"), oldAt = draft.indexOf("old=" + delimiter + "    presented("), oldStart = oldAt + ("old=" + delimiter).length, oldEnd = draft.indexOf(delimiter, oldStart), newAt = draft.indexOf("new=" + delimiter, oldEnd), newStart = newAt + ("new=" + delimiter).length, newEnd = draft.indexOf(delimiter, newStart);
if (oldAt < 0 || oldEnd < oldStart || newAt < 0 || newEnd < newStart) throw Error("presented witness draft missing");
const original = draft.slice(oldStart, oldEnd), revised = draft.slice(newStart, newEnd);
if (!contract.includes(original)) throw Error("presented witness source changed");
const stagedContract = new Bun.Transpiler({ loader: "ts" }).transformSync(contract.replace(original, revised));
const { createPresentedCameraV1 } = await import(`data:text/javascript;base64,${Buffer.from(stagedContract).toString("base64")}`);


function setup() {
  const scene = new Scene(); scene.background = new Color("red");
  const camera = new PerspectiveCamera(50, 2), drawing = { current: false }, frames: boolean[] = [];
  let done: ((blob: Blob | null) => void) | undefined, live = true, token = {}, first = token;
  let size = new Vector2(2, 1), ratio = 1, alpha = 1;
  const canvas = { toBlob: (callback: (blob: Blob | null) => void) => { done = callback; } } as unknown as HTMLCanvasElement;
  const gl = { domElement: canvas, capabilities: { maxTextureSize: 4096 }, getPixelRatio: () => ratio, setPixelRatio: (v: number) => { ratio = v; }, getSize: (out: Vector2) => out.copy(size), setSize: (w: number, h: number) => { size = new Vector2(w, h); }, getClearAlpha: () => alpha, setClearAlpha: (v: number) => { alpha = v; }, render: () => frames.push(drawing.current) };
  let view: any = { gl, scene, camera, invalidate: () => {} };
  const signal = new AbortController();
  const picture = () => captureWorldPictureV1({ read: () => view, canvas, camera, current: () => live && token === first, signal: signal.signal, drawing, maximumBytes: 200 << 20 });
  const deliver = () => done?.(new Blob([Buffer.from(fixture.base64, "base64")], { type: "image/png" }));
  return { picture, deliver, frames, drawing, signal, retire: () => { live = false; }, changeToken: () => { token = {}; }, replaceScene: () => { view = { ...view, scene: new Scene() }; } };
}

test("captures exact owned PNG bytes while controlled draws are guarded", async () => {
  const bytes = Buffer.from(fixture.base64, "base64"), decoded = PNG.sync.read(bytes);
  expect([decoded.width, decoded.height, ...decoded.data]).toEqual([fixture.width, fixture.height, ...fixture.rgba]);
  const source = setup(), pending = source.picture();
  expect(source.frames).toEqual([true, true]); expect(source.drawing.current).toBe(false);
  source.deliver(); const png = await pending;
  expect(png?.type).toBe("image/png"); expect(Buffer.from(await png!.arrayBuffer())).toEqual(bytes);
});

test("refuses cancellation, owner, presentation and scene changes while encoding", async () => {
  for (const change of ["abort", "retire", "presentation", "scene"] as const) {
    const source = setup(), pending = source.picture();
    if (change === "abort") { source.signal.abort(); expect(await pending).toBeNull(); source.deliver(); continue; }
    if (change === "retire") source.retire(); else if (change === "scene") source.replaceScene(); else source.changeToken();
    source.deliver(); expect(await pending).toBeNull();
  }
});


test("presented witness survives identical frames but retires across an A to B to A presentation", () => {
  const owner = createPresentedCameraV1((a: { value: number }, b: { value: number }) => a.value === b.value), camera = {};
  owner.presented("scope", camera, { value: 1 }); const first = owner.read("scope", camera, { value: 1 });
  owner.presented("scope", camera, { value: 1 }); expect(owner.read("scope", camera, { value: 1 })).toBe(first);
  owner.presented("scope", camera, { value: 2 }); owner.presented("scope", camera, { value: 1 });
  expect(owner.read("scope", camera, { value: 1 })).not.toBe(first);
  owner.retire(); expect(owner.read("scope", camera, { value: 1 })).toBeNull();
});
