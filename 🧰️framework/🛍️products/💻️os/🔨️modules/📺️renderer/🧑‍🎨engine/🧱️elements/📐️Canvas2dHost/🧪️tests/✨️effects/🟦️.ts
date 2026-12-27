/** ✨️ A filtered scope is moved by a pan, scaled during a zoom and filtered again only when its content or scale changes. */
import { afterEach, expect, it, vi } from "vitest";
import { CanvasEffectCache, effectFilter, EFFECT_SETTLE_MILLISECONDS, surfaceEffect, type EffectView } from "../../🎨️paint/✨️effects/🟦️.ts";
import { paintCompositedLayers, type CanvasSceneNode } from "../../🎨️paint/🟦️.ts";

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
