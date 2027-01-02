/** ✨️ A filtered scope is moved by a pan, scaled during a zoom and filtered again only when its content or scale changes. */
import { DatabaseSync } from "node:sqlite";
import { afterEach, expect, it, vi } from "vitest";
import viewportCases from "./viewport-cases.json";
import recoveryCase from "./recovery-case.json";
import effectRemoval from "./effect-removal.json";
import surfaceBudget from "./surface-budget.json";
import retainedBounds from "./retained-content-bounds.json";
import offscreenRetention from "./offscreen-retention.json";
import { CanvasEffectCache, effectFilter, EFFECT_SETTLE_MILLISECONDS, surfaceEffect, type EffectView } from "../../🎨️paint/✨️effects/🟦️.ts";
import { canvasContentBox, createRetainedCanvasContentBox, paintCompositedLayers, type CanvasSceneNode } from "../../🎨️paint/🟦️.ts";

afterEach(() => vi.useRealTimers());

function surface(width = 0, height = 0, filter = true): CanvasRenderingContext2D {
  const canvas = { width, height };
  let matrix = { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 };
  return {
    canvas, ...(filter ? { filter: "none" } : {}), drawImage: vi.fn(), putImageData: vi.fn(), save: vi.fn(), restore: vi.fn(), clearRect: vi.fn(),
    setTransform: (a: number, b: number, c: number, d: number, e: number, f: number) => { matrix = { a, b, c, d, e, f }; },
    getTransform: () => matrix,
    getImageData: (_x: number, _y: number, w: number, h: number) => ({ width: w, height: h, data: new Uint8ClampedArray(w * h * 4) }),
  } as unknown as CanvasRenderingContext2D;
}
const square = (x: number, id: string, effect = true): CanvasSceneNode => ({
  groups: effect ? [{ id: `${id}#effect`, opacity: 1, blendMode: "normal", effect: { blur: 2 } }] : [],
  segments: [{ kind: "move", to: [x, 10] }, { kind: "line", to: [x + 20, 10] }, { kind: "line", to: [x + 20, 30] }, { kind: "close" }],
});

it("scales effects by the camera and writes the SVG filter order", () => {
  const effect = surfaceEffect({ blur: 1, shadow: { dx: 2, dy: 3, blur: 0.5, color: [0, 0, 0, 0.5] } }, { a: 2, b: 0, c: 0, d: 2 });
  expect(effectFilter(effect)).toBe("blur(2px) drop-shadow(4px 6px 1px rgba(0,0,0,0.5))");
});

it("filters nothing on a pan, once after a zoom, nothing for an edit elsewhere and once for an edit inside", () => {
  vi.useFakeTimers();
  const root = surface(200, 100), pool: CanvasRenderingContext2D[] = [];
  const cache = new CanvasEffectCache(() => surface(), () => paint());
  let zoom = 1, pan = 0, layers = [square(10, "a"), square(100, "b", false)];
  const paint = () => {
    root.setTransform(zoom, 0, 0, zoom, pan, 0);
    paintCompositedLayers(root, layers, () => undefined, (depth, width, height) => {
      pool[depth] ??= surface();
      pool[depth]!.canvas.width = width;
      pool[depth]!.canvas.height = height;
      return pool[depth]!;
    }, { cache, draft: false, stamp: "" });
  };
  const counted = (change: () => void): number => {
    const before = cache.runs;
    change();
    paint();
    vi.runAllTimers();
    return cache.runs - before;
  };
  expect(counted(() => undefined)).toBe(1);
  expect(counted(() => { pan = 37; })).toBe(0);
  expect(counted(() => { pan = -5; })).toBe(0);
  const before = cache.runs;
  for (const step of [1.2, 1.4, 1.6]) { zoom = step; paint(); vi.advanceTimersByTime(EFFECT_SETTLE_MILLISECONDS / 2); }
  expect(cache.runs - before).toBe(0);
  vi.runAllTimers();
  expect(cache.runs - before).toBe(1);
  expect(counted(() => { layers = [structuredClone(layers[0]!), square(110, "b", false)]; })).toBe(0);
  expect(counted(() => { layers = [square(12, "a"), layers[1]!]; })).toBe(1);
});

it("keeps a window around the view for a scope wider than it", () => {
  const cache = new CanvasEffectCache(() => surface(), () => undefined), sources = [{}];
  const request = (left: number): EffectView => ({ sources, effect: { blur: 1 }, scaleX: 1, scaleY: 1, view: [left, 0, left + 100, 100], content: [-1000, 0, 1000, 50], draft: false, stamp: "" });
  cache.show("wide", request(0), () => undefined);
  cache.show("wide", request(30), () => undefined);
  expect(cache.runs).toBe(1);
  cache.show("wide", request(400), () => undefined);
  expect(cache.runs).toBe(2);
});

it("shows a reduced result at once and the exact one later without canvas filter", () => {
  vi.useFakeTimers();
  const refined = vi.fn(), created: CanvasRenderingContext2D[] = [];
  const cache = new CanvasEffectCache(() => { const next = surface(0, 0, false); created.push(next); return next; }, refined);
  const shown = cache.show("a", { sources: [{}], effect: { blur: 4 }, scaleX: 1, scaleY: 1, view: [0, 0, 600, 400], content: null, draft: false, stamp: "" }, () => undefined);
  expect(shown).not.toBeNull();
  expect(refined).not.toHaveBeenCalled();
  expect(created[2]!.canvas.width * created[2]!.canvas.height).toBeLessThan(70000);
  expect(created[1]!.drawImage).toHaveBeenCalledWith(created[2]!.canvas, 0, 0, expect.any(Number), expect.any(Number));
  vi.runAllTimers();
  expect(refined).toHaveBeenCalledOnce();
  expect(created[1]!.putImageData).toHaveBeenCalledOnce();
});

it("covers a large viewport when the prefetch window exceeds the bitmap limit", () => {
  for (const { view } of viewportCases) {
    const cache = new CanvasEffectCache(() => surface(), () => undefined), sources = [{}];
    const request: EffectView = { sources, effect: { blur: 1 }, scaleX: 1, scaleY: 1, view: [view[0]!, view[1]!, view[2]!, view[3]!], content: null, draft: false, stamp: "" };
    const result = cache.show("wide", request, () => undefined)!;
    expect(result.region[0]).toBeLessThanOrEqual(view[0]!);
    expect(result.region[1]).toBeLessThanOrEqual(view[1]!);
    expect(result.region[2]).toBeGreaterThanOrEqual(view[2]!);
    expect(result.region[3]).toBeGreaterThanOrEqual(view[3]!);
    expect(result.bitmap.width).toBeLessThanOrEqual(8192);
    expect(result.bitmap.height).toBeLessThanOrEqual(8192);
    cache.show("wide", request, () => undefined);
    expect(cache.runs).toBe(1);
  }
});

it("retries a failed filtered scope on the next paint instead of reusing its blank surface", () => {
  let fail = true;
  const cache = new CanvasEffectCache(() => {
    const ctx = surface();
    ctx.drawImage = vi.fn(() => { if (fail) { fail = false; throw new Error(recoveryCase.error); } });
    return ctx;
  }, () => undefined);
  const root = surface(100, 100), layers = [square(10, "a")], paint = vi.fn();
  const draw = () => paintCompositedLayers(root, layers, paint, () => surface(), { cache, draft: false, stamp: "" });
  expect(draw).toThrow(recoveryCase.error);
  expect(draw).not.toThrow();
  expect(paint).toHaveBeenCalledTimes(recoveryCase.expected.paintCalls);
  expect(cache.runs).toBe(recoveryCase.expected.filterRuns);
  expect(root.drawImage).toHaveBeenCalledTimes(recoveryCase.expected.rootDraws);
});

it("reuses dense scene bounds across pans and measures each changed placement or path once", () => {
  const count = retainedBounds.samples;
  const originals = Array.from({ length: count }, (_, i) => [10 + 20 * i / (count - 1), i % 2 === 0 ? 10 : 30] as const);
  const replacement = originals.map(([x, y]) => [x * 2, y] as const);
  let sweeps = 0;
  const observe = (points: readonly (readonly [number, number])[]) => {
    const segments = points.map((to, i) => ({ kind: i === 0 ? "move" as const : "line" as const, to }));
    const iterate = segments[Symbol.iterator].bind(segments);
    Object.defineProperty(segments, Symbol.iterator, { value: () => { sweeps++; return iterate(); } });
    return segments;
  };
  const collections = { original: observe(originals), replacement: observe(replacement) };
  const root = surface(200, 100), cache = new CanvasEffectCache(() => surface(), () => undefined);
  const contentBounds = createRetainedCanvasContentBox(), show = vi.spyOn(cache, "show");
  const source = square(10, "dense");
  using database = new DatabaseSync(":memory:");
  const measure = database.prepare("select min(json_extract(value, '$[0]')) + ? as left, min(json_extract(value, '$[1]')) as top, max(json_extract(value, '$[0]')) + ? as right, max(json_extract(value, '$[1]')) as bottom from json_each(?)");
  const snapshot = { original: originals, replacement };
  for (const row of retainedBounds.rows) {
    const key = row.path as keyof typeof collections;
    root.setTransform(1, 0, 0, 1, row.pan, 0);
    const [width, height] = row.image ?? [];
    const layer: CanvasSceneNode = {
      ...source, segments: collections[key], transform: [1, 0, 0, 1, row.offset, 0],
      stroke: row.stroke === undefined ? undefined : { width: row.stroke, join: row.join, cap: row.cap, miterLimit: row.miterLimit },
      image: width && height ? { width, height } : undefined,
    };
    paintCompositedLayers(root, [layer], () => undefined, () => surface(), { cache, contentBounds, draft: false, stamp: "" });
    const window = show.mock.calls.at(-1)?.[1];
    const points = width && height ? [...snapshot[key], [0, 0], [width, height]] : snapshot[key];
    const box = measure.get(row.offset, row.offset, JSON.stringify(points)) as { left: number; top: number; right: number; bottom: number };
    const pad = row.strokePad ?? (row.stroke ?? 0) * 5 * Math.SQRT2;
    expect(window?.content).toEqual([box.left - pad, box.top - pad, box.right + pad, box.bottom + pad]);
    expect(sweeps, row.name).toBe(row.sweeps);
  }
  collections.original[0] = { kind: "move", to: [-50, 10] };
  expect(canvasContentBox([{ ...source, segments: collections.original }])).toEqual([-50, 10, 30, 30]);
  expect(sweeps).toBe(retainedBounds.rows.at(-1)!.sweeps + 1);
});

it("bounds the pixel allocation without dropping visible coverage or needlessly reducing its scale", () => {
  for (const row of surfaceBudget.rows) {
    const cache = new CanvasEffectCache(() => surface(), () => undefined), sources = [{}];
    const view = row.view as unknown as EffectView["view"];
    const request: EffectView = { sources, effect: { blur: row.blur ?? 0 }, scaleX: row.scale, scaleY: row.scale, view, content: null, draft: false, stamp: "" };
    const seen: number[][] = [];
    const result = cache.show(row.name, request, context => {
      const current = context.getTransform();
      seen.push([current.a, current.d]);
    })!;
    const pad = row.spread ?? 0;
    assertVisible(result.region, [view[0] - pad, view[1] - pad, view[2] + pad, view[3] + pad]);
    expect(result.bitmap.width * result.bitmap.height, row.name).toBeLessThanOrEqual(surfaceBudget.maximumPixels);
    expect(cache.show(row.name, request, () => { throw Error("unchanged scope repainted"); })?.bitmap).toBe(result.bitmap);
    expect(seen).toHaveLength(1);
    expect(seen[0]![0]).toBe(seen[0]![1]);
    if (row.fullResolution) expect(seen[0]![0]).toBe(row.scale);
    else expect(seen[0]![0]).toBeLessThan(row.scale);
  }
});

function assertVisible(region: EffectView["view"], view: EffectView["view"]): void {
  expect(region[0]).toBeLessThanOrEqual(view[0]);
  expect(region[1]).toBeLessThanOrEqual(view[1]);
  expect(region[2]).toBeGreaterThanOrEqual(view[2]);
  expect(region[3]).toBeGreaterThanOrEqual(view[3]);
}

it("releases effects removed from the scene while retaining active peers", () => {
  vi.useFakeTimers();
  const root = surface(effectRemoval.width, effectRemoval.height), refined = vi.fn();
  const cache = new CanvasEffectCache(() => surface(0, 0, false), refined);
  const a = square(10, "a"), b = square(30, "b");
  const byScope: Record<string, CanvasSceneNode> = {
    a, b, "hidden-a": { ...a, visible: false },
    "plain-b": { ...b, groups: b.groups?.map(group => ({ ...group, effect: undefined })) },
  };
  const pass = { cache, draft: false, stamp: "", contentBounds: (): EffectView["view"] => [0, 0, effectRemoval.width, effectRemoval.height] };
  for (const row of effectRemoval.rows) {
    paintCompositedLayers(root, row.scopes.map(scope => byScope[scope]!), () => {}, () => surface(), pass);
    expect(vi.getTimerCount(), row.name).toBe(row.pending);
    expect(cache.runs, row.name).toBe(row.runs);
  }
  vi.runAllTimers();
  expect(refined).toHaveBeenCalledOnce();
});

it("composes a refined nested effect after its peer closes", () => {
  vi.useFakeTimers();
  const root = surface(effectRemoval.width, effectRemoval.height), refined = vi.fn();
  const cache = new CanvasEffectCache(() => surface(0, 0, false), refined);
  const a = square(10, "a"), b = square(30, "b"), outer = square(10, "outer").groups![0]!;
  const inner = { ...a, groups: [outer, ...a.groups!] };
  const pass = { cache, draft: false, stamp: "", contentBounds: (): EffectView["view"] => [0, 0, effectRemoval.width, effectRemoval.height] };
  const draw = (layers: readonly CanvasSceneNode[]) => paintCompositedLayers(root, layers, () => {}, () => surface(), pass);
  const { both, nested, rebuilt } = effectRemoval.nested;
  draw([inner, b]);
  expect(vi.getTimerCount()).toBe(both);
  draw([inner]);
  expect(vi.getTimerCount()).toBe(nested);
  vi.runAllTimers();
  draw([inner]);
  expect(cache.runs).toBe(rebuilt);
  vi.runAllTimers();
  expect(refined).toHaveBeenCalledTimes(nested);
  draw([inner]);
  expect(cache.runs).toBe(rebuilt);
});

it("cancels a pending exact effect outside the viewport and keeps finished work", () => {
  vi.useFakeTimers();
  const root = surface(effectRemoval.width, effectRemoval.height), refined = vi.fn();
  const cache = new CanvasEffectCache(() => surface(0, 0, false), refined);
  const a = square(10, "a");
  const pass = { cache, draft: false, stamp: "", contentBounds: (): EffectView["view"] => [0, 0, effectRemoval.width, effectRemoval.height] };
  const paint = (pan: number) => {
    root.setTransform(1, 0, 0, 1, pan, 0);
    paintCompositedLayers(root, [a], () => {}, () => surface(), pass);
  };
  for (const row of effectRemoval.offscreen.rows) {
    paint(row.pan);
    if (row.settle) vi.runAllTimers();
    expect(vi.getTimerCount(), row.name).toBe(row.pending);
    expect(cache.runs, row.name).toBe(row.runs);
    expect(refined, row.name).toHaveBeenCalledTimes(row.completed);
  }
});

it("evicts the oldest offscreen bitmap under pressure and keeps the recent and visible scopes", () => {
  const [width, height] = offscreenRetention.viewport as [number, number];
  using db = new DatabaseSync(":memory:");
  const count = db.prepare("SELECT ?1 * ?2 AS pixels, 2 * ?1 * ?2 AS two_bitmaps").get(width, height)!;
  expect(Number(count.pixels)).toBeLessThan(offscreenRetention.maximumOffscreenPixels);
  expect(Number(count.two_bitmaps)).toBeGreaterThan(offscreenRetention.maximumOffscreenPixels);
  const root = surface(width, height);
  const cache = new CanvasEffectCache(() => surface(), () => undefined);
  const layers: CanvasSceneNode[] = offscreenRetention.scopes.map(({ id, x }) => ({
    groups: [{ id, opacity: 1, blendMode: "normal", effect: { blur: 0 } }],
    segments: [{ kind: "move", to: [x, 0] }, { kind: "line", to: [x + width, height] }],
  }));
  try {
    const bitmaps = new Map<string, HTMLCanvasElement>();
    const show = vi.spyOn(cache, "show");
    for (const { id, runs, retired } of offscreenRetention.visits) {
      const { x } = offscreenRetention.scopes.find(scope => scope.id === id)!;
      root.setTransform(1, 0, 0, 1, -x, 0);
      paintCompositedLayers(root, layers, () => {}, () => surface(), { cache, draft: false, stamp: "" });
      const result = show.mock.results.findLast((result, index) => show.mock.calls[index]?.[0] === id && result.type === "return");
      bitmaps.set(id, result!.value.bitmap);
      expect(cache.runs, id).toBe(runs);
      if (retired) {
        const bitmap = bitmaps.get(retired)!;
        expect([bitmap.width, bitmap.height]).toEqual([0, 0]);
      }
    }
  } finally { cache.clear(); }
});

for (const row of effectRemoval.nestedOffscreen) it(`pauses a nested filter after panning away: ${row.name}`, () => {
  vi.useFakeTimers();
  const root = surface(effectRemoval.width, effectRemoval.height), refined = vi.fn();
  let allocated = 0;
  const cache = new CanvasEffectCache(() => surface(0, 0, ++allocated % 5 !== 3 && !row.softwareParent), refined);
  const a = square(10, "a"), outer = square(10, "outer").groups![0]!;
  const layer = { ...a, groups: [outer, ...a.groups!] };
  const pass = { cache, draft: false, stamp: "", contentBounds: (): EffectView["view"] => [0, 0, effectRemoval.width, effectRemoval.height] };
  const paint = (pan: number) => {
    root.setTransform(1, 0, 0, 1, pan, 0);
    paintCompositedLayers(root, [layer], () => {}, () => surface(), pass);
  };
  try {
    paint(0);
    expect(cache.runs).toBe(row.runsBeforeReturn);
    expect(vi.getTimerCount()).toBe(row.pending);
    paint(1000);
    expect(vi.getTimerCount()).toBe(0);
    vi.runAllTimers();
    expect(refined).not.toHaveBeenCalled();
    paint(0);
    expect(cache.runs).toBe(row.runsAfterReturn);
    expect(vi.getTimerCount()).toBe(row.pending);
    vi.runAllTimers();
    expect(refined).toHaveBeenCalled();
  } finally { cache.clear(); }
});
