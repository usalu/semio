/** 🗂️ Layer tree, document model and event history of the proof of concept. */
import type { Key } from "./i18n.ts";

export type Blend = "normal" | "multiply" | "screen" | "overlay" | "darken" | "lighten" | "colorDodge" | "colorBurn" | "hardLight" | "softLight" | "difference" | "exclusion" | "hue" | "saturation" | "color" | "luminosity";
export const BLENDS: readonly Blend[] = ["normal", "multiply", "screen", "overlay", "darken", "lighten", "colorDodge", "colorBurn", "hardLight", "softLight", "difference", "exclusion", "hue", "saturation", "color", "luminosity"];

export type Rect = { x: number; y: number; w: number; h: number };
export type Pixels = Uint8ClampedArray<ArrayBuffer>;
export type Bytes = Uint8Array<ArrayBuffer>;
export type Kind = "pixels" | "text" | "shape" | "group" | "adjustment";
export type TextParams = { value: string; size: number; font: string; color: string; x: number; y: number };
export type ShapeParams = { shape: "rectangle" | "ellipse" | "line"; x0: number; y0: number; x1: number; y1: number; color: string; filled: boolean; lineWidth: number };
export type AdjustParams =
  | { type: "brightnessContrast"; brightness: number; contrast: number }
  | { type: "levels"; inputBlack: number; inputWhite: number; gamma: number; outputBlack: number; outputWhite: number }
  | { type: "curves"; channel: "rgb" | "red" | "green" | "blue"; points: [number, number][] }
  | { type: "invert" };

export type LayerProps = { name: string; kind: Kind; parent: number; visible: boolean; opacity: number; blend: Blend; x: number; y: number; text: TextParams | null; shape: ShapeParams | null; adjust: AdjustParams | null };
export const PROPS: readonly (keyof LayerProps)[] = ["name", "kind", "parent", "visible", "opacity", "blend", "x", "y", "text", "shape", "adjust"];

const versions = new WeakMap<ArrayBufferView, number>();
export const versionOf = (buffer: ArrayBufferView) => versions.get(buffer) ?? 0;
export const touch = (buffer: ArrayBufferView) => void versions.set(buffer, versionOf(buffer) + 1);

export class Layer {
  static next = 1;
  id: number;
  canvas: HTMLCanvasElement = document.createElement("canvas");
  data: Pixels = new Uint8ClampedArray(0);
  mask: Bytes | null = null;
  width = 0;
  height = 0;
  x = 0;
  y = 0;
  name: string;
  kind: Kind = "pixels";
  parent = 0;
  visible = true;
  opacity = 1;
  blend: Blend = "normal";
  text: TextParams | null = null;
  shape: ShapeParams | null = null;
  adjust: AdjustParams | null = null;
  constructor(name: string, width = 0, height = 0, data?: Pixels, id = Layer.next) {
    this.id = id;
    Layer.next = Math.max(Layer.next, id + 1);
    this.name = name;
    if (width && height) this.replace(data ?? new Uint8ClampedArray(width * height * 4), width, height);
  }
  get rasterized(): boolean {
    return this.kind === "pixels" || this.kind === "text" || this.kind === "shape";
  }
  replace(data: Pixels, width: number, height: number, mask: Bytes | null = this.mask, canvas?: HTMLCanvasElement): void {
    this.mask = mask;
    this.data = data;
    this.width = width;
    this.height = height;
    if (canvas) return void (this.canvas = canvas);
    if (this.canvas.width !== width || this.canvas.height !== height) Object.assign(this.canvas, { width, height });
    if (width && height) this.paintOn(this.canvas);
  }
  paintOn(canvas: HTMLCanvasElement, rect: Rect = { x: 0, y: 0, w: this.width, h: this.height }): void {
    const context = canvas.getContext("2d")!;
    if (this.mask) context.putImageData(new ImageData(masked(this.data, this.mask, this.width, rect), rect.w, rect.h), rect.x, rect.y);
    else context.putImageData(new ImageData(this.data, this.width, this.height), 0, 0, rect.x, rect.y, rect.w, rect.h);
  }
  flush(rect?: Rect): void {
    touch(this.data);
    if (this.mask) touch(this.mask);
    if (this.width && this.height) this.paintOn(this.canvas, rect);
  }
  async prepare(data: Pixels, width: number, height: number, mask: Bytes | null): Promise<HTMLCanvasElement> {
    const probe = Object.assign(Object.create(Layer.prototype) as Layer, { data, width, height, mask });
    const canvas = Object.assign(document.createElement("canvas"), { width, height });
    const strip = Math.max(64, Math.floor(1_000_000 / Math.max(1, width)));
    for (let y = 0; y < height; y += strip) {
      probe.paintOn(canvas, { x: 0, y, w: width, h: Math.min(strip, height - y) });
      if (y + strip < height) await new Promise(resolve => setTimeout(resolve));
    }
    return canvas;
  }
  props(): LayerProps {
    return Object.fromEntries(PROPS.map(key => [key, this[key]])) as LayerProps;
  }
}

export function masked(data: Pixels, mask: Bytes, width: number, rect: Rect): Pixels {
  const out = readRect(data, width, rect);
  for (let y = 0, i = 3; y < rect.h; y++) for (let x = 0, at = (rect.y + y) * width + rect.x; x < rect.w; x++, at++, i += 4) out[i] = (out[i]! * mask[at]!) / 255;
  return out;
}

export type Mask = { data: Bytes; bounds: Rect };
export type LayerState = LayerProps & { layer: Layer; data: Pixels; mask: Bytes | null; width: number; height: number };
export type Snapshot = { width: number; height: number; active: number; selection: Mask | null; layers: LayerState[] };
export type Patch = { layer: Layer; rect: Rect; before: Pixels; after: Pixels };
export type Entry = { label: Key; before: Snapshot; after: Snapshot; patches: Patch[] };

export function readRect(data: Pixels, width: number, rect: Rect): Pixels {
  const out = new Uint8ClampedArray(rect.w * rect.h * 4);
  for (let y = 0; y < rect.h; y++) out.set(data.subarray(((rect.y + y) * width + rect.x) * 4, ((rect.y + y) * width + rect.x + rect.w) * 4), y * rect.w * 4);
  return out;
}

export function writeRect(data: Pixels, width: number, rect: Rect, source: Pixels): void {
  for (let y = 0; y < rect.h; y++) data.set(source.subarray(y * rect.w * 4, (y + 1) * rect.w * 4), ((rect.y + y) * width + rect.x) * 4);
}

export class Document {
  width = 1;
  height = 1;
  layers: Layer[] = [];
  active = 0;
  selection: Mask | null = null;
  entries: Entry[] = [];
  cursor = 0;
  origin: Key = "newDocument";
  onChange = () => {};

  get layer(): Layer {
    return this.layers[this.active]!;
  }
  children(parent: number): Layer[] {
    return this.layers.filter(l => l.parent === parent);
  }
  family(layer: Layer): Layer[] {
    return [...this.children(layer.id).flatMap(child => this.family(child)), layer];
  }
  snapshot(): Snapshot {
    return { width: this.width, height: this.height, active: this.active, selection: this.selection, layers: this.layers.map(l => ({ ...l.props(), layer: l, data: l.data, mask: l.mask, width: l.width, height: l.height })) };
  }
  restore(state: Snapshot): void {
    this.width = state.width;
    this.height = state.height;
    this.active = state.active;
    this.selection = state.selection;
    this.layers = state.layers.map(s => {
      const { layer } = s;
      for (const key of PROPS) (layer as unknown as Record<string, unknown>)[key] = s[key];
      if (layer.data !== s.data || layer.width !== s.width || layer.height !== s.height || layer.mask !== s.mask) layer.replace(s.data, s.width, s.height, s.mask);
      return layer;
    });
  }
  load(state: { width: number; height: number; layers: Layer[]; active?: number; origin: Key; entries?: Entry[]; cursor?: number; selection?: Mask | null }): void {
    Object.assign(this, { active: 0, entries: [], cursor: 0, selection: null }, state);
    this.onChange();
  }
  record(label: Key, before: Snapshot, patches: Patch[] = []): void {
    this.entries.length = this.cursor;
    this.entries.push({ label, before, after: this.snapshot(), patches });
    this.cursor++;
    this.trim();
    this.onChange();
  }
  run(label: Key, command: () => void): void {
    const before = this.snapshot();
    command();
    this.record(label, before);
  }
  private trim(): void {
    let total = 0;
    const seen = new Set<ArrayBufferView>(this.layers.map(l => l.data));
    for (let i = this.entries.length - 1; i >= 0; i--) {
      const entry = this.entries[i]!;
      for (const p of entry.patches) total += p.before.length + p.after.length;
      for (const s of entry.before.layers) if (!seen.has(s.data)) (seen.add(s.data), (total += s.data.length));
      if (total > 1.2e9 && i < this.entries.length - 1) {
        this.entries.splice(0, i + 1);
        this.cursor = this.entries.length;
        return;
      }
    }
  }
  private apply(entry: Entry, side: "before" | "after"): void {
    this.restore(entry[side]);
    for (const patch of entry.patches) {
      writeRect(patch.layer.data, patch.layer.width, patch.rect, patch[side]);
      patch.layer.flush(patch.rect);
    }
  }
  undo(): boolean {
    if (!this.cursor) return false;
    this.apply(this.entries[--this.cursor]!, "before");
    this.onChange();
    return true;
  }
  redo(): boolean {
    if (this.cursor >= this.entries.length) return false;
    this.apply(this.entries[this.cursor++]!, "after");
    this.onChange();
    return true;
  }
  jump(cursor: number): void {
    while (this.cursor > cursor && this.undo());
    while (this.cursor < cursor && this.redo());
  }
}
