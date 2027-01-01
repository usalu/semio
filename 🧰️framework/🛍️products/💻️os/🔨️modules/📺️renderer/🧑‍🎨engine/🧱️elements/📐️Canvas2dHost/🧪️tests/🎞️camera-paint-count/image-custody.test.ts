import { readFile } from "node:fs/promises";
import { URL } from "node:url";
import { afterEach, beforeEach, expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./image-custody.json";
import baselineDecodes from "./raster-baseline-decodes.json";
import scheduling from "./raster-decode-scheduling.json";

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
  return { width: 100, height: 100, ownerDocument: { defaultView: null }, closest: () => null, getContext: () => context } as unknown as HTMLCanvasElement;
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
  let json = "[]";
  const session = new JsonLayersCanvasSession(() => json, { x: 0, y: 0, zoom: 1 }, () => {});
  try {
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
    session.detachGpu();
    globalThis.Image = OriginalImage;
  }
});

test("a replacement scene starts preview decodes while superseded work is still settling", async () => {
  const { previous, current, beforeRelease, afterRelease } = fixture.supersededDecodes;
  const started: string[] = [], cancelled: string[] = [], painted: string[] = [];
  const originalImage = globalThis.Image;
  const pending = new Map<string, () => void>();
  class DeferredImage {
    src = "";
    complete = true;
    naturalWidth = 1;
    decode(): Promise<void> {
      started.push(this.src);
      return new Promise(resolve => pending.set(this.src, resolve));
    }
    removeAttribute(name: string): void {
      if (name === "src") cancelled.push(this.src);
    }
  }
  globalThis.Image = DeferredImage as unknown as typeof Image;
  let sources = previous;
  const session = new JsonLayersCanvasSession(() => JSON.stringify(sources.map(src => ({ image: { src } }))), { x: 0, y: 0, zoom: 1 }, () => {});
  try {
    await session.attachCanvas(recordingCanvas(painted), 100, 100, 1);
    expect(started).toEqual(previous);
    sources = current;
    session.syncLayersJson();
    expect(cancelled).toEqual(previous);
    expect(started.slice(previous.length)).toEqual(beforeRelease);
    for (const src of previous) pending.get(src)!();
    await Promise.resolve();
    expect(started.slice(previous.length)).toEqual(beforeRelease);
    expect(painted).toEqual([]);
    pending.get(current[0]!)!();
    await Promise.resolve();
    session.renderFrame();
    expect(started.slice(previous.length)).toEqual(afterRelease);
    expect(painted).toEqual([current[0]!]);
  } finally {
    session.detachGpu();
    for (const finish of pending.values()) finish();
    globalThis.Image = originalImage;
  }
});

test("panning to an undecoded picture admits it when all work is now offscreen", async () => {
  const view = fixture.viewportDemand;
  const started: string[] = [], cancelled: string[] = [], painted: string[] = [];
  const originalImage = globalThis.Image;
  const pending = new Map<string, () => void>();
  class DeferredImage {
    src = "";
    complete = true;
    naturalWidth = 1;
    decode(): Promise<void> {
      started.push(this.src);
      return new Promise(resolve => pending.set(this.src, resolve));
    }
    removeAttribute(name: string): void {
      if (name === "src") cancelled.push(this.src);
    }
  }
  globalThis.Image = DeferredImage as unknown as typeof Image;
  const layers = JSON.stringify(view.sources.map((src, index) => ({ image: { src, width: 10, height: 10 }, transform: [1, 0, 0, 1, view.centres[index], 0] })));
  const session = new JsonLayersCanvasSession(() => layers, { x: view.initialCameraX, y: 0, zoom: 1 }, () => {});
  try {
    await session.attachCanvas(recordingCanvas(painted), view.width, view.width, 1);
    expect(started).toEqual(view.initialDecodes);
    const late = pending.get(view.cancelled[0]!)!;
    session.updateCamera({ x: view.nextCameraX, y: 0, zoom: 1 });
    session.renderFrame();
    expect(started).toEqual([...view.initialDecodes, ...view.painted]);
    expect(cancelled).toEqual(view.cancelled);
    session.renderFrame();
    late();
    await Promise.resolve();
    expect(started).toEqual([...view.initialDecodes, ...view.painted]);
    expect(painted).toEqual([]);
    pending.get(view.painted[0]!)!();
    await Promise.resolve();
    session.renderFrame();
    expect(painted).toEqual(view.painted);
    expect(started.at(-1)).toBe(view.cancelled[0]!);
  } finally {
    session.detachGpu();
    for (const finish of pending.values()) finish();
    globalThis.Image = originalImage;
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
    const rasterLane = "./raster-lane.tsv";
    const fixture = await readFile(new URL(rasterLane, import.meta.url), "utf8");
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

test("current raster-lane images recover from one decode failure without retrying removed or persistently broken sources", async () => {
  const { recover, broken, removed, replacement, unaffected, delay } = fixture.retry;
  const nativeImage = globalThis.Image;
  const starts = new Map<string, number>();
  const painted: string[] = [];
  class RetriableImage {
    src = "";
    complete = true;
    naturalWidth = 1;
    decode(): Promise<void> {
      const count = (starts.get(this.src) ?? 0) + 1;
      starts.set(this.src, count);
      const rejected = this.src === broken || this.src === removed || (this.src === recover && count === 1);
      return rejected ? Promise.reject(new Error("preview decode failed")) : Promise.resolve();
    }
    removeAttribute() {}
  }
  globalThis.Image = RetriableImage as unknown as typeof Image;
  let lane = JSON.stringify([["recover", recover], ["broken", broken], ["removed", removed], ["unaffected", unaffected]]);
  const picture = JSON.stringify(["recover", "broken", "removed", "unaffected"].map(assetId => ({ image: { assetId } })));
  const session = new JsonLayersCanvasSession(
    () => picture, { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, () => lane,
  );
  try {
    await session.attachCanvas(recordingCanvas(painted), 100, 100, 1);
    await new Promise<void>(resolve => setTimeout(resolve, 0));
    expect(painted).toContain(unaffected);
    expect(starts.get(recover)).toBe(1);
    lane = JSON.stringify([["recover", recover], ["broken", broken], ["removed", replacement], ["unaffected", unaffected]]);
    session.syncLayersJson();
    await new Promise<void>(resolve => setTimeout(resolve, delay));
    expect(starts.get(recover)).toBe(2);
    expect(painted).toContain(recover);
    expect(starts.get(removed)).toBe(1);
    expect(painted).not.toContain(removed);
    expect(painted).toContain(replacement);
    expect(starts.get(broken)).toBe(2);
    expect(painted).not.toContain(broken);
    session.syncLayersJson();
    await new Promise<void>(resolve => setTimeout(resolve, delay));
    expect(starts.get(broken)).toBe(2);
    expect(starts.get(unaffected)).toBe(1);
  } finally {
    session.detachGpu();
    globalThis.Image = nativeImage;
  }
});

test("raster quality replacement keeps only the same owner's decoded asset until the new decode", async () => {
 const cases = (await import("./raster-upgrade.json")).default;
 const nativeImage = globalThis.Image;
 const decoders = new Map<string, () => void>();
 class DeferredImage {
  src = ""; decoding = ""; complete = true; naturalWidth = 1;
  decode(): Promise<void> { return new Promise(resolve => decoders.set(this.src, resolve)); }
  removeAttribute() {}
 }
 globalThis.Image = DeferredImage as unknown as typeof Image;
 try {
  for (const row of cases) {
   const painted:string[]=[]; let owner:string|null=row.first, source="preview";
   const layers=()=>JSON.stringify([...(owner===null?[]:[{role:"meta",rasterOwner:owner}]),{image:row.kind==="asset"?{assetId:"picture"}:{src:source}}]);
   const lane=()=>JSON.stringify([["picture",source]]);
   const session=new JsonLayersCanvasSession(layers,{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,lane);
   await session.attachCanvas(recordingCanvas(painted),100,100,1);
   decoders.get("preview")!(); await Promise.resolve(); session.renderFrame();
   expect(painted,row.name).toContain("preview"); painted.length=0;
   owner=row.next;source="detail";
   if (row.first !== row.next) { session.renderFrame(); expect(painted,row.name).toEqual([]); }
   session.syncLayersJson();
   expect(painted,row.name).toEqual(row.expected);
   decoders.get("detail")!();await Promise.resolve();session.renderFrame();
   expect(painted.at(-1),row.name).toBe("detail");
   const cache=Reflect.get(session,"imageCache") as Map<string,HTMLImageElement>;
   expect(cache.has("preview"),row.name).toBe(false);
   session.detachGpu();expect(cache.size,row.name).toBe(0);decoders.clear();
  }
 } finally { globalThis.Image=nativeImage; }
});

test("a refused quality decode keeps its owned preview only while the asset remains",async()=>{
 const nativeImage=globalThis.Image,painted:string[]=[];let source="preview",shown=true;
 class ImageWithFailure {src="";decoding="";complete=true;naturalWidth=1;decode():Promise<void>{return this.src==="preview"?Promise.resolve():Promise.reject(new Error("unavailable"));}removeAttribute(){}}
 globalThis.Image=ImageWithFailure as unknown as typeof Image;
 const layers=()=>JSON.stringify([{role:"meta",rasterOwner:"drawing"},...(shown?[{image:{assetId:"picture"}}]:[])]);
 const session=new JsonLayersCanvasSession(layers,{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,()=>JSON.stringify([["picture",source]]));
 try {
  await session.attachCanvas(recordingCanvas(painted),100,100,1);await Promise.resolve();session.renderFrame();
  source="broken";session.syncLayersJson();await new Promise<void>(resolve=>setTimeout(resolve,150));session.renderFrame();
  expect(painted.at(-1)).toBe("preview");
  const cache=Reflect.get(session,"imageCache") as Map<string,HTMLImageElement>;expect(cache.has("preview")).toBe(true);
  shown=false;painted.length=0;session.syncLayersJson();expect(painted).toEqual([]);expect(cache.has("preview")).toBe(false);
 } finally {session.detachGpu();globalThis.Image=nativeImage;}
});

test("initial raster decodes register paintable previews without rescanning the scene", async () => {
  const priorImage = globalThis.Image;
  const completes = new Map<string, () => void>();
  const painted: string[] = [];
  class RasterImage {
    src = "";
    complete = true;
    naturalWidth = 1;
    naturalHeight = 1;
    decode(): Promise<void> {
      return new Promise(resolve => completes.set(this.src, resolve));
    }
    removeAttribute(name: string): void { if (name === "src") this.src = ""; }
  }
  globalThis.Image = RasterImage as unknown as typeof Image;
  const { owner, assets, expectedSceneSweeps } = baselineDecodes;
  const layers = JSON.stringify([
    { id: "meta:utility", role: "meta", rasterOwner: owner },
    ...assets.map(assetId => ({ image: { assetId, width: 10, height: 10 } })),
  ]);
  let lane = JSON.stringify(assets.map(asset => [asset, asset]));
  const session = new JsonLayersCanvasSession(
    () => layers, { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, () => lane,
  );
  let sceneSweeps = 0;
  const original = Reflect.get(session, "preloadImages").bind(session) as () => void;
  Reflect.set(session, "preloadImages", () => { sceneSweeps++; original(); });
  try {
    await session.attachCanvas(recordingCanvas(painted), 100, 100, 1);
    expect([...completes.keys()]).toEqual(assets);
    for (const complete of completes.values()) complete();
    await Promise.resolve();
    await new Promise<void>(resolve => setTimeout(resolve, 0));
    expect(new Set(painted)).toEqual(new Set(assets));
    expect(sceneSweeps).toBe(expectedSceneSweeps);

    lane = JSON.stringify(assets.map(asset => [asset, asset + "-sharp"]));
    painted.length = 0;
    session.syncLayersJson();
    expect(painted).toEqual(assets);
  } finally {
    session.detachGpu();
    globalThis.Image = priorImage;
  }
});


test("complete mixed raster tiers keep each asset while the other decodes", async () => {
  const { default: mixed } = await import("./raster-mixed.json");
  const nativeImage = globalThis.Image;
  const decoders = new Map<string, () => void>();
  const started: string[] = [];
  const painted: string[] = [];
  class DeferredImage {
    src = ""; decoding = ""; complete = true; naturalWidth = 1;
    decode(): Promise<void> { started.push(this.src); return new Promise(resolve => decoders.set(this.src, resolve)); }
    removeAttribute() {}
  }
  globalThis.Image = DeferredImage as unknown as typeof Image;
  const layers = JSON.stringify([{ role: "meta", rasterOwner: mixed.owner }, ...mixed.assets.map(assetId => ({ image: { assetId } }))]);
  let lane = JSON.stringify(mixed.stages[0]!.lane);
  const session = new JsonLayersCanvasSession(() => layers, { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, () => lane);
  const frame = () => { painted.length = 0; session.renderFrame(); return [...painted]; };
  try {
    await session.attachCanvas(recordingCanvas(painted), 100, 100, 1);
    for (const [, source] of mixed.stages[0]!.lane) { expect(decoders.has(source!)).toBe(true); decoders.get(source!)!(); }
    await Promise.resolve();
    expect(frame()).toEqual(mixed.stages[0]!.ready);
    for (const stage of mixed.stages.slice(1)) {
      lane = JSON.stringify(stage.lane);
      session.syncLayersJson();
      expect(frame()).toEqual(stage.held);
      const changed = stage.ready.filter((source, index) => source !== stage.held[index]);
      for (const source of changed) expect(decoders.has(source)).toBe(true);
      if ("intermediate" in stage) {
        decoders.get(changed[1]!)!();
        await Promise.resolve();
        expect(frame()).toEqual(stage.intermediate);
        decoders.get(changed[0]!)!();
      } else decoders.get(changed[0]!)!();
      await Promise.resolve();
      expect(frame()).toEqual(stage.ready);
    }
    expect(started).toEqual(["first-base", "second-base", "first-detail", "first-base", "second-detail"]);
  } finally {
    session.detachGpu();
    globalThis.Image = nativeImage;
  }
});

test("prioritizes newly visible decodes even while a visible decode is already running", async () => {
  const view = scheduling.mixedViewport;
  using sql = new Database(":memory:");
  const visible = sql.query<{id:string},[string,number,number]>(`
    select json_extract(value,'$[0]') as id from json_each(?1)
    where json_extract(value,'$[1]') <= ?2 + ?3 and json_extract(value,'$[1]') + 10 >= ?2 - ?3
    order by key
  `).all(JSON.stringify(view.sources), view.nextCameraX, view.width / 2).map(row => row.id);
  const added = visible.filter(id => !view.initial.includes(id));
  const preempted = view.initial.filter(id => !visible.includes(id)).slice(0, added.length);
  expect(added).toEqual(view.added);
  expect(preempted).toEqual(view.preempted);
  const started: string[] = [], cancelled: string[] = [], painted: string[] = [];
  const originalImage = globalThis.Image;
  const pending = new Map<string, () => void>();
  class DeferredImage {
    src = "";
    complete = true;
    naturalWidth = 1;
    decode(): Promise<void> {
      started.push(this.src);
      return new Promise(resolve => pending.set(this.src, resolve));
    }
    removeAttribute(name: string): void {
      if (name === "src") cancelled.push(this.src);
    }
  }
  globalThis.Image = DeferredImage as unknown as typeof Image;
  const layers = JSON.stringify(view.sources.map(([src,centre]) => ({image:{src,width:10,height:10},transform:[1,0,0,1,centre,0]})));
  const session = new JsonLayersCanvasSession(() => layers,{x:view.initialCameraX,y:0,zoom:1},() => {});
  try {
    await session.attachCanvas(recordingCanvas(painted),view.width,view.width,1);
    expect(started).toEqual(view.initial);
    session.updateCamera({x:view.nextCameraX,y:0,zoom:1});
    session.renderFrame();
    expect(cancelled).toEqual(view.preempted);
    expect(started).toEqual([...view.initial,...view.added]);
    pending.get(view.preempted[0]!)!();
    await Promise.resolve();
    expect(painted).toEqual([]);
    pending.get(view.added[0]!)!();
    await Promise.resolve();
    session.renderFrame();
    expect(painted).toEqual([view.added[0]!]);
  } finally {
    session.detachGpu();
    for (const finish of pending.values()) finish();
    globalThis.Image = originalImage;
  }
});

test("repeated picture replacements bound live and cancelled decodes together", async () => {
  const row = scheduling.replace;
  using sql = new Database(":memory:");
  const schedule = [row.first, row.second, row.latest].map(batch => batch.length);
  const loads = sql.query<{admitted:number},[string,number,number]>(`
    with demand as (
      select value as count, coalesce(sum(value) over (order by key rows between unbounded preceding and 1 preceding),0) as older
      from json_each(?1)
    )
    select max(0,min(count,?2,?3-older)) as admitted from demand
  `).all(JSON.stringify(schedule), row.currentLimit, row.totalLimit).map(step => step.admitted);
  expect(loads).toEqual([row.first.length, row.second.length, 0]);
  const started: string[] = [], cancelled: string[] = [], painted: string[] = [];
  const originalImage = globalThis.Image;
  const pending = new Map<string, () => void>();
  class DeferredImage {
    src = "";
    complete = true;
    naturalWidth = 1;
    decode(): Promise<void> {
      started.push(this.src);
      return new Promise(resolve => pending.set(this.src, resolve));
    }
    removeAttribute(name: string): void {
      if (name === "src") cancelled.push(this.src);
    }
  }
  globalThis.Image = DeferredImage as unknown as typeof Image;
  let sources = row.first;
  const session = new JsonLayersCanvasSession(() => JSON.stringify(sources.map(src => ({image:{src}}))),{x:0,y:0,zoom:1},() => {});
  try {
    await session.attachCanvas(recordingCanvas(painted),row.width,row.width,1);
    expect(started).toHaveLength(row.currentLimit);
    sources = row.second;
    session.syncLayersJson();
    expect(started).toHaveLength(row.totalLimit);
    sources = row.latest;
    session.syncLayersJson();
    expect(started).toEqual([...row.first,...row.second]);
    expect(cancelled).toEqual([...row.first,...row.second]);
    pending.get(row.first[0]!)!();
    await Promise.resolve();
    expect(started.at(-1)).toBe(row.latest[0]!);
    expect(painted).toEqual([]);
    pending.get(row.latest[0]!)!();
    await Promise.resolve();
    session.renderFrame();
    expect(painted).toEqual([row.latest[0]!]);
  } finally {
    session.detachGpu();
    for (const finish of pending.values()) finish();
    globalThis.Image = originalImage;
  }
});
