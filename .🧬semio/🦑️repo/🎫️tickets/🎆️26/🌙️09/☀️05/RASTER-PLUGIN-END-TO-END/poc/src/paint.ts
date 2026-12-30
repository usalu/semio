/** 🖌️ Retained, time-budgeted brush, eraser, mask and clone strokes with the coverage law of the first-party pressure module. */
import { segmentCoverage, quantizePressure, type StrokePen } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🟦️.ts";
import { readRect, type Layer, type Mask, type Patch, type Pixels, type Rect } from "./doc.ts";

export type Brush = { size: number; hardness: number; opacity: number; color: [number, number, number]; erase: boolean; target: "pixels" | "mask"; clone?: { dx: number; dy: number } };
type Tile = { rect: Rect; before: Pixels | null; coverage: Uint8Array };
type Point = [number, number, number];
const SIDE = 128;

export function union(a: Rect | null, b: Rect): Rect {
  if (!a) return { ...b };
  const x = Math.min(a.x, b.x), y = Math.min(a.y, b.y);
  return { x, y, w: Math.max(a.x + a.w, b.x + b.w) - x, h: Math.max(a.y + a.h, b.y + b.h) - y };
}

export class Stroke {
  private tiles = new Map<number, Tile>();
  private raw: Point[] = [];
  private tail: Point | null = null;
  private queue: [Point, Point][] = [];
  private head = 0;
  private dirty: Rect | null = null;
  private source: Pixels | null = null;
  private maskBefore: Uint8Array<ArrayBuffer> | null = null;
  private layer: Layer;
  private brush: Brush;
  private selection: Mask | null;
  private pressure: boolean;
  private canvas: { width: number; height: number };
  constructor(layer: Layer, brush: Brush, selection: Mask | null, pressure: boolean, canvas: { width: number; height: number }) {
    this.canvas = canvas;
    this.layer = layer;
    this.brush = brush;
    this.selection = selection;
    this.pressure = pressure;
    if (brush.clone) this.source = layer.data.slice();
    if (brush.target === "mask" && layer.mask) {
      this.maskBefore = layer.mask;
      layer.mask = layer.mask.slice();
    }
  }
  get pending(): boolean {
    return this.head < this.queue.length;
  }
  add(x: number, y: number, force: number): void {
    const point: Point = [x - this.layer.x, y - this.layer.y, force];
    const previous = this.raw.at(-1);
    this.raw.push(point);
    if (!previous) {
      this.queue.push([point, point]);
      this.tail = point;
      return;
    }
    const mid: Point = [(previous[0] + x) / 2, (previous[1] + y) / 2, (previous[2] + force) / 2];
    const from = this.tail!;
    const length = Math.hypot(previous[0] - from[0], previous[1] - from[1]) + Math.hypot(mid[0] - previous[0], mid[1] - previous[1]);
    const steps = Math.max(1, Math.min(256, Math.ceil(length / Math.max(8, this.brush.size / 4))));
    let last = from;
    for (let s = 1; s <= steps; s++) {
      const t = s / steps, u = 1 - t;
      const next: Point = [u * u * from[0] + 2 * u * t * previous[0] + t * t * mid[0], u * u * from[1] + 2 * u * t * previous[1] + t * t * mid[1], u * u * from[2] + 2 * u * t * previous[2] + t * t * mid[2]];
      this.queue.push([last, next]);
      last = next;
    }
    this.tail = mid;
  }
  advance(budget: number): Rect | null {
    const until = performance.now() + budget;
    while (this.head < this.queue.length) {
      const [a, b] = this.queue[this.head++]!;
      this.segment(a, b);
      if (performance.now() >= until) break;
    }
    const dirty = this.dirty;
    this.dirty = null;
    if (!dirty) return null;
    this.layer.flush(dirty);
    return { ...dirty, x: dirty.x + this.layer.x, y: dirty.y + this.layer.y };
  }
  finish(): Patch[] {
    const end = this.raw.at(-1);
    if (end && this.tail) this.queue.push([this.tail, end]);
    this.advance(Infinity);
    if (this.brush.target === "mask") return [];
    return [...this.tiles.values()].map(t => ({ layer: this.layer, rect: t.rect, before: t.before!, after: readRect(this.layer.data, this.layer.width, t.rect) }));
  }
  abort(): void {
    if (this.maskBefore) this.layer.mask = this.maskBefore;
    else
      for (const { rect, before } of this.tiles.values())
        for (let y = 0; y < rect.h; y++) this.layer.data.set(before!.subarray(y * rect.w * 4, (y + 1) * rect.w * 4), ((rect.y + y) * this.layer.width + rect.x) * 4);
    this.layer.flush();
  }
  private tile(tx: number, ty: number): Tile {
    const key = ty * 4096 + tx;
    let tile = this.tiles.get(key);
    if (!tile) {
      const rect = { x: tx * SIDE, y: ty * SIDE, w: Math.min(SIDE, this.layer.width - tx * SIDE), h: Math.min(SIDE, this.layer.height - ty * SIDE) };
      this.tiles.set(key, (tile = { rect, before: this.brush.target === "pixels" ? readRect(this.layer.data, this.layer.width, rect) : null, coverage: new Uint8Array(rect.w * rect.h) }));
    }
    return tile;
  }
  private segment(a: Point, b: Point): void {
    const { size, hardness, opacity, color, erase, target, clone } = this.brush;
    const { width, height, data } = this.layer;
    const reach = size / 2 + 1;
    const { x: ox, y: oy } = this.layer;
    const left = Math.max(0, -ox, Math.floor(Math.min(a[0], b[0]) - reach)), right = Math.min(width - 1, this.canvas.width - 1 - ox, Math.ceil(Math.max(a[0], b[0]) + reach));
    const top = Math.max(0, -oy, Math.floor(Math.min(a[1], b[1]) - reach)), bottom = Math.min(height - 1, this.canvas.height - 1 - oy, Math.ceil(Math.max(a[1], b[1]) + reach));
    if (right < left || bottom < top) return;
    const points: [number, number][] = [[a[0], a[1]], [b[0], b[1]]];
    const pen: StrokePen | undefined = this.pressure ? { pressures: [quantizePressure(a[2]), quantizePressure(b[2])], size: true, opacity: false } : undefined;
    const selection = this.selection?.data;
    const mask = this.layer.mask;
    const level = erase ? 0 : Math.round(0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]);
    for (let ty = Math.floor(top / SIDE); ty <= Math.floor(bottom / SIDE); ty++)
      for (let tx = Math.floor(left / SIDE); tx <= Math.floor(right / SIDE); tx++) {
        const { rect, before, coverage } = this.tile(tx, ty);
        for (let y = Math.max(top, rect.y); y <= Math.min(bottom, rect.y + rect.h - 1); y++)
          for (let x = Math.max(left, rect.x); x <= Math.min(right, rect.x + rect.w - 1); x++) {
            const local = (y - rect.y) * rect.w + (x - rect.x);
            if (coverage[local] === 255) continue;
            let amount = segmentCoverage(points, pen, size, hardness, x + 0.5, y + 0.5, 1);
            if (amount && selection) amount = Math.round((amount * selection[(y + oy) * this.canvas.width + x + ox]!) / 255);
            if (amount <= coverage[local]!) continue;
            coverage[local] = amount;
            const sa = (amount / 255) * opacity;
            if (target === "mask") {
              const index = y * width + x;
              mask![index] = this.maskBefore![index]! * (1 - sa) + level * sa + 0.5;
              continue;
            }
            const at = (y * width + x) * 4, from = local * 4;
            const da = before![from + 3]! / 255;
            if (erase) {
              data[at + 3] = before![from + 3]! * (1 - sa);
              continue;
            }
            let r = color[0], g = color[1], bl = color[2], alphaSource = sa;
            if (clone) {
              const cx = x + clone.dx, cy = y + clone.dy;
              if (cx < 0 || cy < 0 || cx >= width || cy >= height) continue;
              const c = (cy * width + cx) * 4;
              r = this.source![c]!;
              g = this.source![c + 1]!;
              bl = this.source![c + 2]!;
              alphaSource = sa * (this.source![c + 3]! / 255);
            }
            const alpha = alphaSource + da * (1 - alphaSource);
            data[at] = alpha ? (r * alphaSource + before![from]! * da * (1 - alphaSource)) / alpha : 0;
            data[at + 1] = alpha ? (g * alphaSource + before![from + 1]! * da * (1 - alphaSource)) / alpha : 0;
            data[at + 2] = alpha ? (bl * alphaSource + before![from + 2]! * da * (1 - alphaSource)) / alpha : 0;
            data[at + 3] = alpha * 255;
          }
      }
    this.dirty = union(this.dirty, { x: left, y: top, w: right - left + 1, h: bottom - top + 1 });
  }
}

