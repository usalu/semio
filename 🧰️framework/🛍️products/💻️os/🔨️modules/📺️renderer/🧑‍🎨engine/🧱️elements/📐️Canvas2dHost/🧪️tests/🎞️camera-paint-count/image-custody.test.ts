import { afterEach, beforeEach, expect, test } from "bun:test";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./image-custody.json";

const requestAnimationFrame = globalThis.requestAnimationFrame;
const cancelAnimationFrame = globalThis.cancelAnimationFrame;
beforeEach(() => {
  globalThis.requestAnimationFrame = (callback) => Number(setTimeout(() => callback(performance.now()), 0));
  globalThis.cancelAnimationFrame = (handle) => clearTimeout(handle);
});
afterEach(() => {
  globalThis.requestAnimationFrame = requestAnimationFrame;
  globalThis.cancelAnimationFrame = cancelAnimationFrame;
});

function recordingCanvas(painted: string[]): HTMLCanvasElement {
  const context = new Proxy({
    drawImage(image: HTMLImageElement) { painted.push(image.src); },
    getTransform: () => ({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 }),
  }, {
    get: (target, key) => Reflect.get(target, key) ?? (() => {}),
  });
  return { width: 100, height: 100, ownerDocument: { defaultView: null }, getContext: () => context } as unknown as HTMLCanvasElement;
}

test("the active scene retains one decode per source and abandons superseded images", async () => {
  const started: string[] = [];
  const cancelled: string[] = [];
  const active = new Map<string, { resolve: () => void; reject: () => void }[]>();
  const OriginalImage = globalThis.Image;
  class ControlledImage {
    src = "";
    decoding = "";
    decode(): Promise<void> {
      started.push(this.src);
      return new Promise((resolve, reject) => {
        const decoders = active.get(this.src) ?? [];
        decoders.push({ resolve, reject: () => reject(new Error("invalid image")) });
        active.set(this.src, decoders);
      });
    }
    removeAttribute(name: string): void {
      if (name === "src") cancelled.push(this.src);
    }
  }
  globalThis.Image = ControlledImage as unknown as typeof Image;
  try {
    let json = "[]";
    const session = new JsonLayersCanvasSession(() => json, { x: 0, y: 0, zoom: 1 }, () => {});
    const preload = Reflect.get(session, "preloadImages").bind(session) as () => void;
    const cache = Reflect.get(session, "imageCache") as ReadonlyMap<string, HTMLImageElement>;
    for (const step of fixture.steps) {
      json = JSON.stringify(step.sources.map((src) => ({ image: { src } })));
      preload();
      for (const action of step.actions) {
        const decoder = active.get(action.source)?.shift();
        expect(decoder).toBeDefined();
        if (action.outcome === "success") decoder?.resolve();
        else decoder?.reject();
      }
      await new Promise<void>((resolve) => setTimeout(resolve, 0));
      expect(started).toEqual(step.started);
      expect(cancelled).toEqual(step.cancelled);
      expect([...cache.keys()]).toEqual(step.paintable);
    }
  } finally {
    globalThis.Image = OriginalImage;
  }
});

test("the mounted Canvas2d session preloads and paints the asset selected by its raster lane", async () => {
  const started: string[] = [];
  const painted: string[] = [];
  const OriginalImage = globalThis.Image;
  class DecodedImage {
    src = "";
    decoding = "";
    complete = true;
    naturalWidth = 1;
    decode(): Promise<void> {
      started.push(this.src);
      return Promise.resolve();
    }
  }
  globalThis.Image = DecodedImage as unknown as typeof Image;
  try {
    const fixture = await Bun.file(new URL("./raster-lane.tsv", import.meta.url)).text();
    for (const row of fixture.trimEnd().split("\n")) {
      const [name, lane, assetId, src, expected] = row.split("\t");
      const image = assetId === "-" ? { src } : { assetId, src };
      const json = JSON.stringify([{ image }]);
      const session = new JsonLayersCanvasSession(
        () => json, { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, () => lane,
      );
      await session.attachCanvas(recordingCanvas(painted), 100, 100, 1);
      await Promise.resolve();
      await new Promise<void>((resolve) => setTimeout(resolve, 0));
      const sources = expected === "-" ? [] : [expected];
      expect(started.splice(0), name).toEqual(sources);
      expect(painted.splice(0), name).toEqual(sources);
    }
  } finally {
    globalThis.Image = OriginalImage;
  }
});

test("canvas attachment, first paint and detach do not wait for a later decode", async () => {
  const cancelled: string[] = [];
  const painted: string[] = [];
  const OriginalImage = globalThis.Image;
  const finishDecode = new Map<string, () => void>();
  class DeferredImage {
    src = "";
    decoding = "";
    complete = true;
    naturalWidth = 1;
    decode(): Promise<void> {
      return new Promise((resolve) => { finishDecode.set(this.src, resolve); });
    }
    removeAttribute(name: string): void {
      if (name === "src") cancelled.push(this.src);
    }
  }
  globalThis.Image = DeferredImage as unknown as typeof Image;
  try {
    const { sources, readyBeforeSecondDecode } = fixture.progressivePaint;
    const json = JSON.stringify(sources.map((src) => ({ image: { src } })));
    const session = new JsonLayersCanvasSession(() => json, { x: 0, y: 0, zoom: 1 }, () => {});
    let attached = false;
    const mounting = session.attachCanvas(recordingCanvas(painted), 100, 100, 1).then(() => { attached = true; });
    await Promise.resolve();
    expect(attached).toBe(true);
    expect(painted).toEqual([]);
    finishDecode.get(sources[0])?.();
    await Promise.resolve();
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    expect(painted).toEqual(readyBeforeSecondDecode);
    session.detachGpu();
    finishDecode.get(sources[1])?.();
    await mounting;
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    expect(cancelled).toEqual(sources.slice(1));
    expect(painted).toEqual(readyBeforeSecondDecode);
  } finally {
    for (const finish of finishDecode.values()) finish();
    globalThis.Image = OriginalImage;
  }
});
