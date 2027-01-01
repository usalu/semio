import { expect, test } from "bun:test";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./effect-custody.json";

for (const row of fixture.cases) test(`mounted canvas effect custody: ${row.name}`, async () => {
  const timers = new Map<number, () => void>();
  const frames = new Map<number, FrameRequestCallback>();
  const reads: number[] = [];
  const writes: number[] = [];
  const scheduled = globalThis.setTimeout, cleared = globalThis.clearTimeout;
  const frame = globalThis.requestAnimationFrame, cancelFrame = globalThis.cancelAnimationFrame;
  let next = 0;
  globalThis.setTimeout = ((callback: () => void) => {
    timers.set(++next, callback);
    return next;
  }) as unknown as typeof setTimeout;
  globalThis.clearTimeout = ((handle: number) => timers.delete(handle)) as typeof clearTimeout;
  globalThis.requestAnimationFrame = (callback) => { frames.set(++next, callback); return next; };
  globalThis.cancelAnimationFrame = (handle) => { frames.delete(handle); };

  const matrix = { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 };
  const makeCanvas = (width = 0, height = 0) => {
    const canvas = {
      width, height,
      ownerDocument: { defaultView: null, createElement: () => makeCanvas() },
      getContext: () => ctx,
      closest: () => null,
    };
    const ctx = new Proxy({
      canvas,
      getTransform: () => matrix,
      getImageData(_x: number, _y: number, columns: number, rows: number) {
        reads.push(columns * rows);
        return { width: columns, height: rows, data: new Uint8ClampedArray(columns * rows * 4) };
      },
      putImageData(image: ImageData) { writes.push(image.width * image.height); },
    }, {
      get: (target, key) => Reflect.has(target, key) ? Reflect.get(target, key) : () => {},
    });
    return canvas;
  };
  const session = new JsonLayersCanvasSession(
    () => JSON.stringify([fixture.layer]), { x: fixture.width / 2, y: fixture.height / 2, zoom: 1 }, () => {},
  );
  try {
    await session.attachCanvas(makeCanvas(fixture.width, fixture.height) as unknown as HTMLCanvasElement, fixture.width, fixture.height, 1);
    const original = Math.max(...reads);
    expect(original).toBeGreaterThan(fixture.previewPixels);
    expect(writes).toHaveLength(1);
    expect(timers.size).toBe(1);
    if (row.detach) {
      session.detachGpu();
      expect(timers.size).toBe(0);
    }
    let turns = 0;
    while (timers.size) {
      const [id, callback] = timers.entries().next().value!;
      timers.delete(id);
      callback();
      if (++turns > 100) throw Error("the effect did not settle");
    }
    expect(writes.filter(pixels => pixels === original)).toHaveLength(row.exactWrites);
    expect(frames.size).toBe(row.frames);
  } finally {
    session.detachGpu();
    globalThis.setTimeout = scheduled;
    globalThis.clearTimeout = cleared;
    globalThis.requestAnimationFrame = frame;
    globalThis.cancelAnimationFrame = cancelFrame;
  }
});
