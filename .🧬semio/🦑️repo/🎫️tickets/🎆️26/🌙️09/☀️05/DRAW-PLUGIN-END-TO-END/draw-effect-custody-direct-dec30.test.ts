import { expect,test } from "bun:test";
import { CanvasEffectCache } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/✨️effects/🟦️.ts";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🎞️camera-paint-count/effect-custody.json";

const source = await Bun.file("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts").text();
const body = source.match(/^  detachGpu\(\): void \{\n([\s\S]*?)^  \}/m)?.[1];
if (!body) throw Error("Canvas detachGpu implementation missing");
const detach = new Function(body);
for (const row of fixture.cases) test(row.name, () => {
  const timers = new Map<number, () => void>();
  const writes: number[] = [];
  let id = 0, frames = 0;
  const make = () => ({
    canvas: { width: 0, height: 0 },
    getImageData(_x: number, _y: number, width: number, height: number) {
      return { width, height, data: new Uint8ClampedArray(width * height * 4) };
    },
    putImageData(image: ImageData) { writes.push(image.width * image.height); },
    drawImage() {},
    setTransform() {},
    clearRect() {},
  }) as unknown as CanvasRenderingContext2D;
  const savedSet = globalThis.setTimeout, savedClear = globalThis.clearTimeout;
  globalThis.setTimeout = ((fn: () => void) => { timers.set(++id, fn); return id; }) as typeof setTimeout;
  globalThis.clearTimeout = ((key: number) => timers.delete(key)) as typeof clearTimeout;
  const effects = new CanvasEffectCache(make, () => frames++);
  const session = {
    effects, compositeSurfaces: [make()], imageLoads: new Map(), imageCache: new Map(), failedImageSources: new Set(),
    commitNudge() {}, clearPendingSelection() {}, disposeOriginals() {}, frame: { cancel() {} },
  };
  try {
    const view = [0, 0, fixture.width, fixture.height] as const;
    const result = effects.show("line", { effect: { blur: 1 }, view, content: view, scaleX: 1, scaleY: 1, sources: [], draft: false }, () => {});
    const original = result!.bitmap.width * result!.bitmap.height;
    expect(original).toBeGreaterThan(fixture.previewPixels);
    expect(writes).toHaveLength(1);
    expect(timers.size).toBe(1);
    if (row.detach) {
      detach.call(session);
      expect(timers.size).toBe(0);
      expect(session.compositeSurfaces).toHaveLength(0);
    }
    for (let turn = 0; timers.size; turn++) {
      if (turn > 100) throw Error("refinement did not settle");
      const [id, fn] = timers.entries().next().value!;
      timers.delete(id);
      fn();
    }
    expect(writes.filter(pixels => pixels === original)).toHaveLength(row.exactWrites);
    expect(frames).toBe(row.frames);
  } finally {
    effects.clear();
    globalThis.setTimeout = savedSet;
    globalThis.clearTimeout = savedClear;
  }
});
