import { expect, it, vi } from "vitest";

const h = vi.hoisted(() => ({ pending: new Map<string, () => void>(), refused: new Map<string, () => void>(), opened: [] as string[] }));
vi.mock("../../📦️original-port/🟦️.ts", () => ({
  readCanvasOriginal: (_port: unknown, selector: { linkId: string }) => { h.opened.push(selector.linkId); return new Promise<Uint8Array>((resolve, reject) => { h.pending.set(selector.linkId, () => resolve(Uint8Array.of(1))); h.refused.set(selector.linkId, () => reject(Error("unavailable"))); }); },
  canvasOriginalImageInfo: () => ({ mediaType: "image/png", width: 1, height: 1 }),
}));
vi.mock("../../🎨️paint/🟦️.ts", () => ({ drawSceneNode() {}, isDecodedImage: () => true, paintCompositedLayers: (ctx: unknown, layers: any[], paint: (ctx: unknown, layer: unknown, index: number) => void) => layers.forEach((layer, index) => paint(ctx, layer, index)) }));
vi.mock("../../🖍️layer-paint/🟦️.ts", () => ({ canvasLayerDisplayLabel: () => "", drawInfiniteCanvasGrid() {}, drawBoundsLayer() {}, layerBounds() {}, layerColorCss: () => "black", readCanvas2dSurfaceColors: () => ({ clear: "white", grid: "grey" }) }));
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";

it("admits the fifth visible original as soon as a completed source releases a slot", async () => {
  h.pending.clear(); h.opened = [];
  vi.stubGlobal("Image", class { decoding = ""; src = ""; naturalWidth = 1; naturalHeight = 1; decode() { return Promise.resolve(); } });
  const create = vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:test");
  const revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  const context = new Proxy({}, { get: () => () => {}, set: () => true });
  let layers = Array.from({ length: 5 }, (_, i) => ({ documentOriginal: { linkId: `image-${i}`, hash: `hash-${i}` }, x: 0, y: 0, width: 1, height: 1 }));
  const live = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, { isCurrent: () => true } as never);
  try {
    await live.attachCanvas({ width: 640, height: 480, ownerDocument: document, getContext: () => context } as unknown as HTMLCanvasElement, 640, 480, 1);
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
    await live.attachCanvas({ width: 640, height: 480, ownerDocument: document, getContext: () => context } as unknown as HTMLCanvasElement, 640, 480, 1);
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
    await live.attachCanvas({ width: 640, height: 480, ownerDocument: document, getContext: () => context } as unknown as HTMLCanvasElement, 640, 480, 1);
    h.refused.get("image-0")!();
    await vi.waitFor(() => expect(h.opened).toContain("image-4"));
    live.renderFrame(); live.renderFrame();
    expect(h.opened.filter(id => id === "image-0")).toHaveLength(1);
    live.syncLayersJson(); h.pending.get("image-1")!();
    await vi.waitFor(() => expect(h.opened.filter(id => id === "image-0")).toHaveLength(2));
  } finally { live.disposeOriginals(); create.mockRestore(); revoke.mockRestore(); vi.unstubAllGlobals(); }
});
