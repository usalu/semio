/** ✨️ Canvas2d scope effects: the surface-space filter, and filtered bitmaps kept per content and scale so a pan or an edit
 * elsewhere paints and filters nothing again. */
import { EffectFilterJob, type CompositeEffect } from "@semio-tech/framework/pixels/compositing";

/** 🔬️ Pixels a browser without canvas `filter` filters before showing a first, reduced result. */
export const EFFECT_PREVIEW_PIXELS = 65536;
const CHUNK = 65536;

/** ✨️ A scope effect in surface pixels: the offset follows the camera's linear part, deviations its mean scale. */
export function surfaceEffect(effect: CompositeEffect, camera: { readonly a: number; readonly b: number; readonly c: number; readonly d: number }): CompositeEffect {
  const scale = Math.sqrt(Math.abs(camera.a * camera.d - camera.b * camera.c)), shadow = effect.shadow;
  return { blur: effect.blur * scale, ...(shadow ? { shadow: { dx: camera.a * shadow.dx + camera.c * shadow.dy, dy: camera.b * shadow.dx + camera.d * shadow.dy, blur: shadow.blur * scale, color: shadow.color } } : {}) };
}

/** 📐️ Conservative output padding on the left, top, right and bottom of the source. */
export function effectOutsets(effect: CompositeEffect): readonly [number, number, number, number] {
  const blur = Math.ceil(3 * effect.blur), shadow = effect.shadow;
  if (!shadow) return [blur, blur, blur, blur];
  const padding = 3 * shadow.blur;
  const extent = (offset: number) => blur + Math.max(0, Math.ceil(padding + offset) + 1);
  return [extent(-shadow.dx), extent(-shadow.dy), extent(shadow.dx), extent(shadow.dy)];
}

/** ✨️ The canvas `filter` of a surface-space effect; `drop-shadow` takes a standard deviation as its third length. */
export function effectFilter(effect: CompositeEffect): string {
  const shadow = effect.shadow, parts = effect.blur > 0 ? [`blur(${effect.blur}px)`] : [];
  if (shadow) parts.push(`drop-shadow(${shadow.dx}px ${shadow.dy}px ${shadow.blur}px rgba(${shadow.color.slice(0, 3).map((channel) => Math.round(channel * 255)).join(",")},${shadow.color[3]}))`);
  return parts.join(" ") || "none";
}

const reduced = (effect: CompositeEffect, factor: number): CompositeEffect => ({ blur: effect.blur * factor, ...(effect.shadow ? { shadow: { dx: effect.shadow.dx * factor, dy: effect.shadow.dy * factor, blur: effect.shadow.blur * factor, color: effect.shadow.color } } : {}) });
const jobOf = (image: ImageData, effect: CompositeEffect): EffectFilterJob => new EffectFilterJob({ width: image.width, height: image.height, pixels: new Uint8Array(image.data.buffer) }, effect);

/** 🐢️ Filters a painted surface on the CPU in one turn, for hosts that keep no effect cache. */
export function filterSurface(ctx: CanvasRenderingContext2D, effect: CompositeEffect): void {
  const image = ctx.getImageData(0, 0, ctx.canvas.width, ctx.canvas.height), job = jobOf(image, effect);
  while (!job.done()) job.advance(CHUNK);
  image.data.set(job.result().pixels);
  ctx.putImageData(image, 0, 0);
}

/** 📦️ An axis-aligned box `[left, top, right, bottom]` in the scene's own coordinates. */
export type EffectBox = readonly [number, number, number, number];
export type EffectView = {
  readonly sources: readonly unknown[];
  readonly effect: CompositeEffect;
  readonly scaleX: number;
  readonly scaleY: number;
  readonly view: EffectBox;
  readonly content: EffectBox | null;
  readonly draft: boolean;
  readonly stamp: string;
  readonly parentScope?: string;
};
export type EffectBitmap = { readonly bitmap: HTMLCanvasElement; readonly region: EffectBox };

/** ⏱️ Quiet time after the last zoom step before the exact result is filtered. */
export const EFFECT_SETTLE_MILLISECONDS = 120;
const MAX_EXTENT = 8192;
const MAX_PIXELS = 16_777_216;
const DRAFT_SCALE = 0.5;

/** 📐️ Maximum uniform scale with two device pixels of rounding space per dimension. */
const fitPreviewArea = (width: number, height: number): number => {
  const area = MAX_PIXELS - 4, padding = 2 * (width + height);
  return 2 * area / (padding + Math.sqrt(padding * padding + 4 * area * width * height));
};

const serials = new WeakMap<object, string>();
const serialOf = (source: unknown): string => {
  if (typeof source !== "object" || source === null) return String(source);
  let serial = serials.get(source);
  if (serial === undefined) serials.set(source, (serial = JSON.stringify(source)));
  return serial;
};
const overlap = (a: EffectBox, b: EffectBox): EffectBox => [Math.max(a[0], b[0]), Math.max(a[1], b[1]), Math.min(a[2], b[2]), Math.min(a[3], b[3])];
const empty = (box: EffectBox): boolean => !(box[2] > box[0] && box[3] > box[1]);
const contains = (outer: EffectBox, inner: EffectBox): boolean => outer[0] <= inner[0] && outer[1] <= inner[1] && outer[2] >= inner[2] && outer[3] >= inner[3];

type Entry = {
  sources: readonly unknown[];
  parentScope: string | undefined;
  content: string;
  key: string;
  scaleX: number;
  scaleY: number;
  region: EffectBox;
  surface: CanvasRenderingContext2D;
  stale: boolean;
  settling: string | null;
  settled: string | null;
  timer: ReturnType<typeof setTimeout> | null;
  refinement: ReturnType<typeof setTimeout> | null;
};

/** 🗃️ One filtered bitmap per scope, in the scope's own coordinates: panning only moves it, a zoom shows it scaled until the
 * zoom settles, and only changed content, effect or scale filter again. A scope wider than the view keeps a window of one
 * and a half views around it, shrinking the margin or preview scale to fit the pixel budget. Where the canvas has no `filter`,
 * a reduced result shows at once and the exact one is filtered
 * in chunks between tasks, then announced through `refined`. */
export class CanvasEffectCache {
  private readonly entries = new Map<string, Entry>();
  private readonly visibleScopes = new Set<string>();
  private readonly create: () => CanvasRenderingContext2D;
  private readonly refined: () => void;
  /** 🔢️ How often a scope has been filtered. */
  runs = 0;
  constructor(create: () => CanvasRenderingContext2D, refined: () => void) {
    this.create = create;
    this.refined = refined;
  }
  show(scope: string, request: EffectView, render: (surface: CanvasRenderingContext2D) => void): EffectBitmap | null {
    const factor = request.draft ? DRAFT_SCALE : 1;
    const [padLeft, padTop, padRight, padBottom] = effectOutsets(request.effect), [left, top, right, bottom] = request.view;
    const fringeX = 1 / (request.scaleX * factor), fringeY = 1 / (request.scaleY * factor);
    const content: EffectBox | null = request.content
      ? [request.content[0] - padLeft - fringeX, request.content[1] - padTop - fringeY, request.content[2] + padRight + fringeX, request.content[3] + padBottom + fringeY]
      : null;
    const visible: EffectBox = [left - padRight, top - padBottom, right + padLeft, bottom + padTop];
    const needed = content ? overlap(content, visible) : visible;
    const previous = this.entries.get(scope);
    if (empty(needed)) {
      if (previous && previous.refinement !== null) {
        this.discard(previous);
        this.entries.delete(scope);
      } else if (previous && previous.timer !== null) {
        clearTimeout(previous.timer);
        previous.timer = null;
        previous.settling = null;
      }
      return null;
    }
    this.visibleScopes.add(scope);
    const desiredX = request.scaleX * factor, desiredY = request.scaleY * factor;
    const neededWidth = (needed[2] - needed[0]) * desiredX, neededHeight = (needed[3] - needed[1]) * desiredY;
    const fit = Math.min(1, (MAX_EXTENT - 2) / neededWidth, (MAX_EXTENT - 2) / neededHeight, fitPreviewArea(neededWidth, neededHeight));
    const scaleX = desiredX * fit, scaleY = desiredY * fit;
    const key = JSON.stringify([request.effect, request.draft, request.stamp]);
    const same = previous !== undefined && !previous.stale && previous.key === key && this.unchanged(previous, request.sources);
    if (previous && same && contains(previous.region, needed)) {
      previous.parentScope = request.parentScope;
      if (previous.scaleX === scaleX && previous.scaleY === scaleY) return this.reuse(scope, previous);
      const wanted = `${scaleX}:${scaleY}`;
      if (previous.settled !== wanted) {
        this.settle(previous, wanted);
        return this.reuse(scope, previous);
      }
    }
    const width = (right - left) / 2, height = (bottom - top) / 2;
    const window: EffectBox = [visible[0] - width, visible[1] - height, visible[2] + width, visible[3] + height];
    const bounded = content ? overlap(content, window) : window;
    const minX = Math.floor(bounded[0] * scaleX), minY = Math.floor(bounded[1] * scaleY);
    const rightEdge = Math.ceil(needed[2] * scaleX), bottomEdge = Math.ceil(needed[3] * scaleY);
    const requiredColumns = rightEdge - Math.floor(needed[0] * scaleX);
    const requiredRows = bottomEdge - Math.floor(needed[1] * scaleY);
    const wantedColumns = Math.min(MAX_EXTENT, Math.ceil(bounded[2] * scaleX) - minX);
    const wantedRows = Math.min(MAX_EXTENT, Math.ceil(bounded[3] * scaleY) - minY);
    const marginFit = Math.min(1, Math.sqrt(MAX_PIXELS / (wantedColumns * wantedRows)));
    const columns = Math.min(Math.floor(MAX_PIXELS / requiredRows), Math.max(requiredColumns, Math.floor(wantedColumns * marginFit)));
    const rows = Math.min(wantedRows, Math.floor(MAX_PIXELS / columns));
    const x = Math.max(minX, rightEdge - columns), y = Math.max(minY, bottomEdge - rows);
    const region: EffectBox = [x / scaleX, y / scaleY, (x + columns) / scaleX, (y + rows) / scaleY];
    const painted = this.create();
    painted.canvas.width = columns;
    painted.canvas.height = rows;
    painted.setTransform(scaleX, 0, 0, scaleY, -x, -y);
    render(painted);
    if (previous) { this.discard(previous); this.entries.delete(scope); }
    const surface = previous?.surface ?? this.create();
    const entry: Entry = { sources: request.sources, parentScope: request.parentScope, content: request.sources.map(serialOf).join("\n"), key, scaleX, scaleY, region, surface, stale: false, settling: null, settled: null, timer: null, refinement: null };
    this.entries.set(scope, entry);
    try {
      this.filter(entry, painted, surfaceEffect(request.effect, { a: scaleX, b: 0, c: 0, d: scaleY }));
    } catch (error) {
      this.discard(entry);
      this.entries.delete(scope);
      throw error;
    }
    return { bitmap: surface.canvas, region };
  }
  /** 🧹️ Retires entries for effects absent from the current visible scene records. */
  retain(scopes: ReadonlySet<string>): void {
    this.visibleScopes.clear();
    for (const [scope, entry] of this.entries) {
      if (scopes.has(scope)) continue;
      this.discard(entry);
      this.entries.delete(scope);
    }
  }
  /** 🧹️ Cancels unneeded filtering and bounds the completed offscreen surfaces retained after a frame. */
  trimOffscreen(): void {
    let pixels = 0;
    for (const [scope, entry] of this.entries) {
      if (this.isVisible(scope)) continue;
      if (entry.refinement !== null || entry.stale) {
        this.invalidateParents(entry);
        this.release(scope, entry);
        continue;
      }
      if (entry.timer !== null) {
        clearTimeout(entry.timer);
        entry.timer = null;
        entry.settling = null;
        this.invalidateParents(entry);
      }
      const { width, height } = entry.surface.canvas;
      pixels += width * height;
    }
    for (const [scope, entry] of this.entries) {
      if (pixels <= MAX_PIXELS) break;
      if (this.isVisible(scope)) continue;
      const { width, height } = entry.surface.canvas;
      pixels -= width * height;
      this.release(scope, entry);
    }
  }

  clear(): void {
    for (const entry of this.entries.values()) this.discard(entry);
    this.entries.clear();
    this.visibleScopes.clear();
  }

  private isVisible(scope: string): boolean {
    let current: string | undefined = scope;
    while (current !== undefined) {
      if (this.visibleScopes.has(current)) return true;
      current = this.entries.get(current)?.parentScope;
    }
    return false;
  }

  private reuse(scope: string, entry: Entry): EffectBitmap {
    this.entries.delete(scope);
    this.entries.set(scope, entry);
    return { bitmap: entry.surface.canvas, region: entry.region };
  }
  private unchanged(entry: Entry, sources: readonly unknown[]): boolean {
    if (entry.sources.length === sources.length && sources.every((source, at) => source === entry.sources[at])) return true;
    if (entry.content !== sources.map(serialOf).join("\n")) return false;
    entry.sources = sources;
    return true;
  }
  private discard(entry: Entry): void {
    entry.stale = true;
    if (entry.timer !== null) clearTimeout(entry.timer);
    if (entry.refinement !== null) clearTimeout(entry.refinement);
    entry.timer = null;
    entry.refinement = null;
  }
  private release(scope: string, entry: Entry): void {
    this.discard(entry);
    this.entries.delete(scope);
    entry.surface.canvas.width = 0;
    entry.surface.canvas.height = 0;
  }
  private invalidateParents(entry: Entry): void {
    let parent = entry.parentScope;
    while (parent !== undefined) {
      const composite = this.entries.get(parent);
      if (!composite || composite.stale) break;
      this.discard(composite);
      parent = composite.parentScope;
    }
  }
  private announce(entry: Entry): void {
    this.invalidateParents(entry);
    this.refined();
  }
  private settle(entry: Entry, scale: string): void {
    if (entry.settling === scale) return;
    if (entry.timer !== null) clearTimeout(entry.timer);
    entry.settling = scale;
    entry.timer = setTimeout(() => {
      entry.timer = null;
      entry.settled = scale;
      this.announce(entry);
    }, EFFECT_SETTLE_MILLISECONDS);
  }
  private filter(entry: Entry, painted: CanvasRenderingContext2D, effect: CompositeEffect): void {
    this.runs += 1;
    const surface = entry.surface, { width, height } = painted.canvas;
    surface.canvas.width = width;
    surface.canvas.height = height;
    if (typeof (surface as { readonly filter?: unknown }).filter === "string") {
      surface.filter = effectFilter(effect);
      surface.drawImage(painted.canvas, 0, 0);
      surface.filter = "none";
      return;
    }
    const factor = Math.min(1, Math.sqrt(EFFECT_PREVIEW_PIXELS / (width * height))), small = this.create();
    small.canvas.width = Math.max(1, Math.round(width * factor));
    small.canvas.height = Math.max(1, Math.round(height * factor));
    small.drawImage(painted.canvas, 0, 0, small.canvas.width, small.canvas.height);
    filterSurface(small, reduced(effect, factor));
    surface.drawImage(small.canvas, 0, 0, width, height);
    if (factor < 1) this.refine(entry, painted.getImageData(0, 0, width, height), effect);
  }
  private refine(entry: Entry, image: ImageData, effect: CompositeEffect): void {
    const job = jobOf(image, effect);
    const turn = (): void => {
      entry.refinement = null;
      if (entry.stale) return;
      job.advance(CHUNK);
      if (!job.done()) {
        entry.refinement = setTimeout(turn, 0);
        return;
      }
      image.data.set(job.result().pixels);
      entry.surface.putImageData(image, 0, 0);
      this.announce(entry);
    };
    entry.refinement = setTimeout(turn, 0);
  }
}
