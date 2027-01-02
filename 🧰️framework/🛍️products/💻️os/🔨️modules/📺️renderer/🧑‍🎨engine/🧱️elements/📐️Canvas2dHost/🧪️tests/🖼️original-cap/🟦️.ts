import { expect, it, vi } from "vitest";
import sharp from "sharp";
import navigation from "./🔣️navigation.json";
import imageRevision from "./🔣️effect-image-revision.json";
import decodeCredits from "./🔣️decode-credits.json";
import previewDemand from "./🔣️preview-demand.json";
import assetOriginal from "./🔣️asset-original.json";
import originalSize from "./🔣️original-size.json";
import supersession from "./🔣️original-supersession.json";
import reentry from "./🔣️original-reentry.json";

const h = vi.hoisted(() => ({ pending: new Map<string, () => void>(), refused: new Map<string, () => void>(), opened: [] as string[], requests: [] as {side: number | undefined; signal: AbortSignal; complete(): void}[], stamps: [] as string[], sharpDraws: 0, imageSize: { width: 1, height: 1 } }));
vi.mock("../../📦️original-port/🟦️.ts", () => ({
  readCanvasOriginal: (_port: unknown, selector: { linkId: string; side?: number }, signal: AbortSignal) => {
    h.opened.push(selector.linkId);
    return new Promise<Uint8Array>((resolve, reject) => {
      const complete = () => resolve(Uint8Array.of(1));
      h.requests.push({side:selector.side,signal,complete});
      h.pending.set(selector.linkId, complete);
      h.refused.set(selector.linkId, () => reject(Error("unavailable")));
    });
  },
  canvasOriginalImageInfo: () => ({ mediaType: "image/png", ...h.imageSize }),
}));
vi.mock("../../🎨️paint/🟦️.ts", async (importOriginal) => ({ ...(await importOriginal<typeof import("../../🎨️paint/🟦️.ts")>()), createRetainedCanvasContentBox: () => () => null, drawCanvasOriginalV1() { h.sharpDraws++; }, drawSceneNode() {}, isDecodedImage: (image: unknown) => !!image, paintCompositedLayers: (ctx: unknown, layers: any[], paint: (ctx: unknown, layer: unknown, index: number) => void, _pool: unknown, options: { stamp: string }) => { h.stamps.push(options.stamp); layers.forEach((layer, index) => paint(ctx, layer, index)); } }));
vi.mock("../../🖍️layer-paint/🟦️.ts", async (importOriginal) => ({ ...(await importOriginal<typeof import("../../🖍️layer-paint/🟦️.ts")>()), canvasLayerDisplayLabel: () => "", drawInfiniteCanvasGrid() {}, drawBoundsLayer() {}, layerColorCss: () => "black", readCanvas2dSurfaceColors: () => ({ clear: "white", grid: "grey" }) }));
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";

function canvasWithContext(context: object): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  Object.defineProperty(canvas, "getContext", {value: () => context});
  return canvas;
}


it("admits the fifth visible original as soon as a completed source releases a slot", async () => {
  h.pending.clear(); h.opened = [];
  vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1; decode() { return Promise.resolve(); } });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:test");
  const revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  let layers = Array.from({ length: 5 }, (_, i) => ({ documentOriginal: { linkId: `image-${i}`, hash: `hash-${i}` }, x: 0, y: 0, width: 1, height: 1 }));
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    expect(h.opened).toEqual(["image-0", "image-1", "image-2", "image-3"]);
    h.pending.get("image-0")!();
    await vi.waitFor(() => expect(h.opened).toContain("image-4"));
    for (const id of ["image-1", "image-2", "image-3", "image-4"]) h.pending.get(id)!();
    await vi.waitFor(() => expect((live as any).originalCacheKeys.size).toBe(5));
    expect((live as any).originalImages.size).toBe(0);
    layers = []; live.renderFrame();
    expect((live as any).originalCacheKeys.size).toBe(0);
  } finally { live.disposeOriginals(); create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});

it("does not install a removed original when the same selector is reintroduced", async () => {
  h.pending.clear(); h.opened = [];
  vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1; decode() { return Promise.resolve(); } });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:test"), revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const layer = { documentOriginal: { linkId: "image", hash: "hash" }, x: 0, y: 0, width: 1, height: 1 };
  let layers = [layer];
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    const old = h.pending.get("image")!;
    layers = []; live.renderFrame(); layers = [layer]; live.renderFrame();
    expect(h.opened).toEqual(["image", "image"]);
    old(); await new Promise(resolve => setTimeout(resolve, 0));
    expect((live as any).originalCacheKeys.size).toBe(0);
    h.pending.get("image")!();
    await vi.waitFor(() => expect((live as any).originalCacheKeys.size).toBe(1));
  } finally { live.disposeOriginals(); create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});

it("admits another original after failure without a retry loop, then retries on scene sync", async () => {
  h.pending.clear(); h.refused.clear(); h.opened = [];
  vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1; decode() { return Promise.resolve(); } });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:test"), revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const layers = Array.from({ length: 5 }, (_, i) => ({ documentOriginal: { linkId: `image-${i}`, hash: `hash-${i}` }, x: 0, y: 0, width: 1, height: 1 }));
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    h.refused.get("image-0")!();
    await vi.waitFor(() => expect(h.opened).toContain("image-4"));
    live.renderFrame(); live.renderFrame();
    expect(h.opened.filter(id => id === "image-0")).toHaveLength(1);
    live.syncLayersJson(); h.pending.get("image-1")!();
    await vi.waitFor(() => expect(h.opened.filter(id => id === "image-0")).toHaveLength(2));
  } finally { live.disposeOriginals(); create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});

it("does not rescan unchanged vector records and follows picture and camera changes", async () => {
  h.pending.clear(); h.opened = [];
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const vectors = Array.from({ length: navigation.vectorCount }, (_, id) => ({ id: "vector-" + id }));
  let layers: object[] = vectors;
  let instrumented: object[] = [];
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers), navigation.nearCamera, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    let inspections = 0;
    instrumented = (live as any).parseLayers();
    for (const layer of instrumented) Object.defineProperty(layer, "documentOriginal", { configurable: true, get: () => { inspections++; return undefined; } });
    live.updateCamera(navigation.farCamera); live.renderFrame();
    live.updateCamera(navigation.nearCamera); live.renderFrame();
    expect(inspections).toBe(0);
    layers = [...vectors, navigation.image];
    live.updateCamera(navigation.farCamera); live.renderFrame();
    expect(h.opened).toEqual([]);
    live.updateCamera(navigation.nearCamera); live.renderFrame();
    expect(h.opened).toEqual(["navigation"]);
    const first = h.pending.get("navigation")!;
    live.updateCamera(navigation.farCamera); live.renderFrame();
    expect((live as any).originalImages.size).toBe(0);
    live.updateCamera(navigation.nearCamera); live.renderFrame();
    expect(h.opened).toEqual(["navigation", "navigation"]);
    first();
    await new Promise(resolve => setTimeout(resolve, 0));
    expect((live as any).originalCacheKeys.size).toBe(0);
    layers = vectors; live.renderFrame();
    expect((live as any).originalImages.size).toBe(0);
  } finally {
    for (const layer of instrumented) delete (layer as { documentOriginal?: unknown }).documentOriginal;
    live.disposeOriginals();
  }
});


it("changes the effect cache stamp when a sharper original becomes paintable", async () => {
  h.pending.clear(); h.stamps = [];
  vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1; decode() { return Promise.resolve(); } });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:sharp"), revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const layers = [{ documentOriginal: { linkId: "image", hash: "hash" }, x: 0, y: 0, width: 1, height: 1 }];
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    const before = h.stamps.at(-1);
    h.pending.get("image")!();
    await vi.waitFor(() => expect((live as any).originalCacheKeys.size).toBe(1));
    live.renderFrame();
    const loaded = h.stamps.at(-1);
    expect(loaded !== before).toBe(imageRevision.loadChangesStamp);
    live.renderFrame();
    expect(h.stamps.at(-1) !== loaded).toBe(imageRevision.stablePaintChangesStamp);
    live.updateCamera({ x: 10000, y: 0, zoom: 1 }); live.renderFrame();
    const evicted = h.stamps.at(-1);
    expect(evicted !== loaded).toBe(imageRevision.evictChangesStamp);
    live.updateCamera({ x: 0, y: 0, zoom: 1 }); live.renderFrame();
    h.pending.get("image")!();
    await vi.waitFor(() => expect((live as any).originalCacheKeys.size).toBe(1));
    live.renderFrame();
    expect(h.stamps.at(-1) !== evicted).toBe(imageRevision.reloadChangesStamp);
  } finally { live.detachGpu(); create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});


it("reserves original pixel credits while decodes overlap and retries after cancellation", async () => {
  h.pending.clear(); h.opened = []; h.imageSize = { width: decodeCredits.width, height: decodeCredits.height };
  const decodes: { resolve: () => void; reject: () => void }[] = [];
  vi.stubGlobal("Image", class {
    decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1;
    decode() { return new Promise<void>((resolve, reject) => decodes.push({ resolve, reject: () => reject(Error("cancelled")) })); }
    removeAttribute() {}
  });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:sharp"), revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const layer = (id: string) => ({ documentOriginal: { linkId: id, hash: id }, x: 0, y: 0, width: 1, height: 1 });
  let layers = [layer("one"), layer("two")];
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    expect(decodeCredits.width * decodeCredits.height * 2).toBeGreaterThan(decodeCredits.budget);
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    h.pending.get("one")!(); h.pending.get("two")!();
    await vi.waitFor(() => expect(decodes.length).toBeGreaterThan(0));
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(decodes).toHaveLength(decodeCredits.initialDecodes);
    layers = [layer("two")]; live.renderFrame();
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(h.opened.filter(id => id === "two")).toHaveLength(1);
    expect((live as any).originalReservations.size).toBe(1);
    decodes[0]!.reject();
    await vi.waitFor(() => expect(h.opened.filter(id => id === "two")).toHaveLength(2));
    h.pending.get("two")!();
    await vi.waitFor(() => expect(decodes).toHaveLength(decodeCredits.afterCancelDecodes));
    decodes[1]!.resolve();
    await vi.waitFor(() => expect((live as any).originalCacheKeys.size).toBe(1));
    expect((live as any).originalReservations.size).toBe(0);
  } finally { live.detachGpu(); for (const decode of decodes) decode.reject(); h.imageSize = { width: 1, height: 1 }; create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});


it("does not spin while held pixels fill the budget and releases a stale decode after detach", async () => {
  h.pending.clear(); h.opened = []; h.imageSize = { width: decodeCredits.width, height: decodeCredits.height };
  const decodes: { resolve: () => void; reject: () => void }[] = [];
  vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1; decode() { return new Promise<void>((resolve, reject) => decodes.push({ resolve, reject: () => reject(Error("failed")) })); } removeAttribute() {} });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:sharp"), revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const layer = (id: string) => ({ documentOriginal: { linkId: id, hash: id }, x: 0, y: 0, width: 1, height: 1 });
  let layers = [layer("one"), layer("two")];
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    h.pending.get("one")!(); h.pending.get("two")!();
    await vi.waitFor(() => expect(decodes).toHaveLength(1));
    decodes[0]!.resolve();
    await vi.waitFor(() => expect((live as any).originalCacheKeys.size).toBe(1));
    live.renderFrame(); live.renderFrame();
    expect(h.opened.filter(id => id === "two")).toHaveLength(1);
    layers = [layer("two")]; live.renderFrame();
    await vi.waitFor(() => expect(h.opened.filter(id => id === "two")).toHaveLength(2));
    h.pending.get("two")!();
    await vi.waitFor(() => expect(decodes).toHaveLength(2));
    live.detachGpu();
    expect((live as any).originalReservations.size).toBe(1);
    decodes[1]!.reject();
    await vi.waitFor(() => expect((live as any).originalReservations.size).toBe(0));
    expect((live as any).originalCacheKeys.size).toBe(0);
  } finally { live.detachGpu(); for (const decode of decodes) decode.reject(); h.imageSize = { width: 1, height: 1 }; create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});


it("releases a failed decode reservation without an automatic retry loop", async () => {
  h.pending.clear(); h.opened = []; h.imageSize = { width: decodeCredits.width, height: decodeCredits.height };
  let rejectDecode: (() => void) | undefined;
  vi.stubGlobal("Image", class { decoding = ""; src = ""; decode() { return new Promise<void>((_resolve, reject) => { rejectDecode = () => reject(Error("failed")); }); } removeAttribute() {} });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:sharp"), revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const layer = { documentOriginal: { linkId: "one", hash: "one" }, x: 0, y: 0, width: 1, height: 1 };
  const live = new JsonLayersCanvasSession(() => JSON.stringify([layer]), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    h.pending.get("one")!();
    await vi.waitFor(() => expect(rejectDecode).toBeDefined());
    rejectDecode!();
    await vi.waitFor(() => expect((live as any).originalReservations.size).toBe(0));
    live.renderFrame(); live.renderFrame();
    expect(h.opened).toEqual(["one"]);
    expect((live as any).originalCacheKeys.size).toBe(0);
  } finally { live.detachGpu(); h.imageSize = { width: 1, height: 1 }; create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});


it("requests an original when the transformed visible preview undersamples either axis", async () => {
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  for (const row of previewDemand) {
    h.pending.clear(); h.opened = [];
    const layer = { image: { src: "preview", width: row.width, height: row.height, crop: row.crop, originalWindow: row.originalWindow }, transform: row.transform, documentOriginal: { linkId: row.name, hash: "hash" } };
    const live = new JsonLayersCanvasSession(() => JSON.stringify([layer]), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
    (live as any).imageCache.set("preview", { complete: true, naturalWidth: row.preview[0], naturalHeight: row.preview[1] });
    try {
      await live.attachCanvas(canvasWithContext(context), 640, 480, row.dpr ?? 1);
      expect(h.opened.includes(row.name), row.name).toBe(row.expectRead);
    } finally { live.detachGpu(); }
  }
});

it("uses an asset-backed preview before requesting its original", async () => {
  h.pending.clear(); h.opened = [];
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const row = assetOriginal;
  const metadata = await sharp({ create: { width: row.preview[0]!, height: row.preview[1]!, channels: 3, background: "black" } }).png().metadata();
  expect([metadata.width, metadata.height]).toEqual(row.preview);
  const layer = { image: { assetId: row.asset, width: row.width, height: row.height }, documentOriginal: { linkId: row.link, hash: row.hash } };
  const live = new JsonLayersCanvasSession(() => JSON.stringify([layer]), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never, () => JSON.stringify([[row.asset, row.source]]));
  (live as any).imageCache.set(row.source, { complete: true, naturalWidth: row.preview[0], naturalHeight: row.preview[1] });
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    expect(h.opened.length).toBe(row.sufficientReads);
    live.updateCamera({ x: 0, y: 0, zoom: 3 }); live.renderFrame();
    expect(h.opened.length).toBe(row.zoomedReads);
  } finally { live.detachGpu(); }
});

it("paints a loaded original for an asset-backed image", async () => {
  h.pending.clear(); h.opened = []; h.sharpDraws = 0;
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  const row = assetOriginal;
  const layer = { image: { assetId: row.asset, width: row.width, height: row.height }, documentOriginal: { linkId: row.link, hash: row.hash } };
  const live = new JsonLayersCanvasSession(() => JSON.stringify([layer]), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never, () => JSON.stringify([[row.asset, row.source]]));
  vi.stubGlobal("Image", class { decoding = ""; src = ""; decode() { return Promise.resolve(); } removeAttribute() {} });
  try {
    await live.attachCanvas(canvasWithContext(context), 640, 480, 1);
    h.sharpDraws = 0;
    (live as any).originalCacheKeys.set(row.hash + " " + row.link + " full", { image: { removeAttribute() {} }, url: "blob:sharp", pixels: 1 });
    live.renderFrame();
    expect(h.sharpDraws).toBe(row.sharpDraws);
  } finally { live.detachGpu(); vi.unstubAllGlobals(); }
});

it("sizes original demand from painted dimensions and zoom magnitude", async () => {
  const metadata = await sharp({ create: { width: originalSize.preview[0]!, height: originalSize.preview[1]!, channels: 3, background: "black" } }).png().metadata();
  expect([metadata.width, metadata.height]).toEqual(originalSize.preview);
  for (const row of originalSize.cases) {
    const layer = row.layer;
    const live = new JsonLayersCanvasSession(() => JSON.stringify([layer]), { x: 0, y: 0, zoom: row.zoom }, () => {});
    (live as any).imageCache.set("preview", { naturalWidth: metadata.width, naturalHeight: metadata.height });
    expect((live as any).neededSide(layer), row.name).toBe(row.expectedSide);
    expect((live as any).outgrowsPreview(layer), row.name).toBe(row.expectedDemand);
  }
});

it.each(supersession.cases)("$name", async row => {
  h.pending.clear(); h.opened = []; h.requests = [];
  const [width,height] = supersession.thumbnail as [number,number];
  const info = await sharp({create:{width,height,channels:3,background:"black"}}).png().metadata();
  vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 4096; naturalHeight = 2560; decode() { return Promise.resolve(); } removeAttribute() {} });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValueOnce("blob:first").mockReturnValue("blob:replacement");
  const revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, {get:() => () => {},set:() => true});
  const layer = { image:{src:"thumb",...supersession.base},documentOriginal:{linkId:"image",hash:"hash"} };
  const camera = (zoom:number) => ({x:0,y:0,zoom});
  const live = new JsonLayersCanvasSession(() => JSON.stringify([layer]),camera(row.start),() => {},undefined,undefined,undefined,undefined,{isCurrent:() => true} as never);
  (live as any).imageCache.set("thumb",{naturalWidth:info.width,naturalHeight:info.height});
  const resolutions = () => h.requests.map(request => request.side === undefined ? "full" : "preview");
  try {
    await live.attachCanvas(canvasWithContext(context),640,480,1);
    expect(h.requests).toHaveLength(1);
    const first = h.requests[0]!;
    if (row.completeFirst) {
      first.complete();
      await vi.waitFor(() => expect((live as any).originalCacheKeys.size).toBe(1));
    }
    live.updateCamera(camera(row.finish)); live.renderFrame();
    if (row.rejectFirst) {
      h.refused.get("image")!();
      await vi.waitFor(() => expect(h.requests).toHaveLength(2));
    }
    expect(resolutions()).toEqual(row.expectedRequests);
    expect(first.signal.aborted).toBe(row.abortsFirst);
    if (!row.completeFirst) {
      if (!row.rejectFirst) first.complete();
      await new Promise(resolve => setTimeout(resolve,0));
      expect(create).not.toHaveBeenCalled();
    }
    const replacement = h.requests[1];
    if (replacement) {
      if (row.retiresFirst) expect(revoke).not.toHaveBeenCalled();
      if (row.fullSide) h.imageSize = {width:row.fullSide,height:row.fullSide};
      replacement.complete();
      await vi.waitFor(() => expect((live as any).originalImages.size).toBe(0));
    }
    expect(revoke.mock.calls.map(([url]) => url)).toEqual(row.retiresFirst ? ["blob:first"] : []);
    expect((live as any).originalCacheKeys.size).toBe(row.completeFirst || replacement ? 1 : 0);
  } finally { live.detachGpu(); h.imageSize = {width:1,height:1}; create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});

it("keeps cancelled decodes charged to their worker slots until they settle", async () => {
  h.pending.clear(); h.opened = []; h.requests = [];
  const {active,retiring,waiting} = supersession.decodeWindow;
  const decodes: (() => void)[] = [];
  vi.stubGlobal("Image", class {
    decoding = ""; src = "";
    decode() { return new Promise<void>((_resolve,reject) => decodes.push(() => reject(Error("cancelled")))); }
    removeAttribute() {}
  });
  const create = vi.spyOn(URL,"createObjectURL").mockReturnValue("blob:decode"), revoke = vi.spyOn(URL,"revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, {get:() => () => {},set:() => true});
  const layer = (id:string) => ({documentOriginal:{hash:id,linkId:id},x:0,y:0,width:1,height:1});
  let layers = [...retiring,waiting].map(layer);
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers),{x:0,y:0,zoom:1},() => {},undefined,undefined,undefined,undefined,{isCurrent:() => true} as never);
  try {
    await live.attachCanvas(canvasWithContext(context),640,480,1);
    expect(h.opened).toEqual(retiring);
    for (const id of retiring) h.pending.get(id)!();
    await vi.waitFor(() => expect(decodes).toHaveLength(active));
    layers = [layer(waiting)];
    live.renderFrame();
    expect(h.requests.slice(0, active).every(request => request.signal.aborted)).toBe(true);
    expect(h.opened).toEqual(retiring);
    decodes[0]!();
    await vi.waitFor(() => expect(h.opened).toEqual([...retiring,waiting]));
  } finally { live.detachGpu(); for (const decode of decodes) decode(); create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});

it("retries a failed original after it leaves and re-enters view",async()=>{
 h.pending.clear();h.refused.clear();h.opened=[];
 vi.stubGlobal("Image",class{decoding="";src="";naturalWidth=1;naturalHeight=1;decode(){return Promise.resolve();}});
 const create=vi.spyOn(URL,"createObjectURL").mockReturnValue("blob:reentry"),revoke=vi.spyOn(URL,"revokeObjectURL").mockImplementation(()=>{});
 const context=new Proxy({}, {get:()=>()=>{},set:()=>true});
 const layer={documentOriginal:{linkId:reentry.linkId,hash:reentry.hash},x:0,y:0,width:reentry.width,height:reentry.height};
 const shared={...layer,x:reentry.sharedX};
 const live=new JsonLayersCanvasSession(()=>JSON.stringify([layer,shared]),reentry.visibleCamera,()=>{},undefined,undefined,undefined,undefined,{isCurrent:()=>true} as never);
 try{
  await live.attachCanvas(canvasWithContext(context),reentry.viewport[0]!,reentry.viewport[1]!,1);
  expect(h.opened.filter(id=>id===reentry.linkId)).toHaveLength(reentry.initialReads);
  h.refused.get(reentry.linkId)!();await vi.waitFor(()=>expect((live as any).failedOriginals.size).toBe(1));
  live.renderFrame();expect(h.opened.filter(id=>id===reentry.linkId)).toHaveLength(reentry.initialReads);
  live.updateCamera(reentry.sharedCamera);live.renderFrame();expect(h.opened.filter(id=>id===reentry.linkId)).toHaveLength(reentry.initialReads);
  live.updateCamera(reentry.awayCamera);live.renderFrame();live.updateCamera(reentry.visibleCamera);live.renderFrame();
  expect(h.opened.filter(id=>id===reentry.linkId)).toHaveLength(reentry.reenteredReads);
  h.pending.get(reentry.linkId)!();await vi.waitFor(()=>expect((live as any).originalCacheKeys.size).toBe(1));
 }finally{live.disposeOriginals();create.mockRestore();revoke.mockRestore();vi.unstubAllGlobals();}
});
