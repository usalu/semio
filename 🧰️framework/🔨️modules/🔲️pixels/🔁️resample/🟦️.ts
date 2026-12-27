/** 🔁️ TypeScript twin of the resample kernels (`🦀️.rs`): the same operations in the same order, hence the same bytes. */
import { sourceOver, type PixelColor } from "../✍️editing/🟦️.ts";
import {
  MAXIMUM_PIXELS, MAXIMUM_RESIZE_REDUCTION, MAXIMUM_SIDE, MAXIMUM_TRANSFORM_FOOTPRINT,
  type AnchorV1, type MatrixV1, type ResampleErrorCode, type ResampleFilterV1, type ResampleProgress, type ResampleRect, type SampleKindV1, type TransformControlsV1,
} from "./🧬️schema/🟦️.ts";

export * from "./🧬️schema/🟦️.ts";

export class ResampleError extends Error {
  readonly code: ResampleErrorCode;
  constructor(code: ResampleErrorCode) { super(`resample: ${code}`); this.code = code; }
}
const fail = (code: ResampleErrorCode): never => { throw new ResampleError(code); };

export function sinCosDegrees(degrees: number): [number, number] {
  const turn = degrees % 360;
  const quarter = Math.floor(turn / 90 + 0.5);
  const r = (turn - quarter * 90) * (Math.PI / 180);
  const z = r * r;
  const s = r * (1 - z / 6 * (1 - z / 20 * (1 - z / 42 * (1 - z / 72 * (1 - z / 110 * (1 - z / 156 * (1 - z / 210 * (1 - z / 272))))))));
  const c = 1 - z / 2 * (1 - z / 12 * (1 - z / 30 * (1 - z / 56 * (1 - z / 90 * (1 - z / 132 * (1 - z / 182 * (1 - z / 240)))))));
  const turns = ((quarter % 4) + 4) % 4;
  return turns === 0 ? [s, c] : turns === 1 ? [c, -s] : turns === 2 ? [-s, -c] : [-c, s];
}

const permutes = (m: MatrixV1) => (Math.abs(m[0]) === 1 && Math.abs(m[3]) === 1 && m[1] === 0 && m[2] === 0) || (Math.abs(m[1]) === 1 && Math.abs(m[2]) === 1 && m[0] === 0 && m[3] === 0);

export function compose(c: TransformControlsV1): MatrixV1 {
  const within = (v: number, limit: number) => Number.isFinite(v) && Math.abs(v) <= limit;
  const scales = (v: number) => within(v, 1000) && Math.abs(v) >= 0.001;
  if (![c.pivotX, c.pivotY, c.translateX, c.translateY].every(v => within(v, 1e6)) || !scales(c.scaleX) || !scales(c.scaleY) || !within(c.rotationDegrees, 36000) || !within(c.skewXDegrees, 85) || !within(c.skewYDegrees, 85)) fail("matrix");
  let sx = c.scaleX;
  let sy = !c.constrainProportions ? c.scaleY : c.scaleY < 0 ? -Math.abs(sx) : Math.abs(sx);
  if (c.flipHorizontal) sx = -sx;
  if (c.flipVertical) sy = -sy;
  const tangent = (degrees: number) => { const [s, co] = sinCosDegrees(degrees); return s / co; };
  const kx = tangent(c.skewXDegrees), ky = tangent(c.skewYDegrees);
  const [s, co] = sinCosDegrees(c.rotationDegrees);
  const a0 = sx, b0 = ky * sx, c0 = kx * sy, d0 = sy;
  const a = co * a0 - s * b0, b = s * a0 + co * b0, cc = co * c0 - s * d0, d = s * c0 + co * d0;
  const m: [number, number, number, number, number, number] = [a, b, cc, d, c.pivotX + c.translateX - (a * c.pivotX + cc * c.pivotY), c.pivotY + c.translateY - (b * c.pivotX + d * c.pivotY)];
  if (permutes(m) && !(a === 1 && d === 1)) {
    m[4] = Math.floor(m[4] + 0.5);
    m[5] = Math.floor(m[5] + 0.5);
  }
  if (Math.abs(a * d - b * cc) < 1e-6) fail("matrix");
  return m.map(v => v + 0) as unknown as MatrixV1;
}

export function invert(m: MatrixV1): MatrixV1 {
  const [a, b, c, d, e, f] = m;
  const det = a * d - b * c;
  const inverse = [d / det, -b / det, -c / det, a / det, (c * f - d * e) / det, (b * e - a * f) / det];
  if (det === 0 || ![...m, ...inverse].every(v => Number.isFinite(v) && Math.abs(v) <= 1e9)) fail("matrix");
  return inverse.map(v => v + 0) as unknown as MatrixV1;
}

const extent = (width: number, height: number, code: ResampleErrorCode = "extent") => {
  if (!Number.isInteger(width) || !Number.isInteger(height) || width < 1 || height < 1 || width > MAXIMUM_SIDE || height > MAXIMUM_SIDE || width * height > MAXIMUM_PIXELS) fail(code);
};

function corners(m: MatrixV1, left: number, top: number, right: number, bottom: number): [number, number, number, number] {
  const out: [number, number, number, number] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const [x, y] of [[left, top], [right, top], [right, bottom], [left, bottom]] as const) {
    const u = m[0] * x + m[2] * y + m[4], v = m[1] * x + m[3] * y + m[5];
    out[0] = Math.min(out[0], u); out[1] = Math.min(out[1], v); out[2] = Math.max(out[2], u); out[3] = Math.max(out[3], v);
  }
  return out;
}

export function bounds(m: MatrixV1, width: number, height: number): ResampleRect {
  extent(width, height);
  invert(m);
  const [left, top, right, bottom] = corners(m, 0, 0, width, height);
  const x = Math.floor(left + 1e-7), y = Math.floor(top + 1e-7);
  const w = Math.max(1, Math.ceil(right - 1e-7) - x), h = Math.max(1, Math.ceil(bottom - 1e-7) - y);
  if (Math.abs(x) > 1e9 || Math.abs(y) > 1e9) fail("extent");
  extent(w, h);
  return { x: x + 0, y: y + 0, width: w, height: h };
}

const ANCHORS: readonly AnchorV1[] = ["topLeft", "top", "topRight", "left", "center", "right", "bottomLeft", "bottom", "bottomRight"];
export function canvasOffset(old: readonly [number, number], next: readonly [number, number], anchor: AnchorV1): [number, number] {
  const at = ANCHORS.indexOf(anchor);
  return [Math.floor((next[0] - old[0]) * (at % 3) / 2) + 0, Math.floor((next[1] - old[1]) * Math.floor(at / 3) / 2) + 0];
}

export const constrainedSide = (side: number, width: number, height: number) => Math.min(MAXIMUM_SIDE, Math.max(1, Math.floor((side * height + Math.floor(width / 2)) / Math.max(1, width))));

const support = (filter: ResampleFilterV1) => (filter === "nearest" ? 0.5 : filter === "bilinear" ? 1 : filter === "bicubic" ? 2 : 3);
const sinc = (t: number) => (t === 0 ? 1 : sinCosDegrees(180 * t)[0] / (Math.PI * t));
function weight(filter: ResampleFilterV1, offset: number): number {
  const x = Math.abs(offset);
  if (x >= support(filter)) return 0;
  if (filter === "nearest") return 1;
  if (filter === "bilinear") return 1 - x;
  if (filter === "bicubic") return x < 1 ? (1.5 * x - 2.5) * x * x + 1 : ((-0.5 * x + 2.5) * x - 4) * x + 2;
  return sinc(x) * sinc(x / 3);
}
const byte = (value: number) => Math.round(Math.max(0, Math.min(255, value)));

function resolve(output: Uint8Array, at: number, r: number, g: number, b: number, a: number, total: number): void {
  const alpha = a <= 0 ? 0 : byte(a / total);
  if (alpha === 0) { output.fill(0, at, at + 4); return; }
  output[at] = byte(r / a); output[at + 1] = byte(g / a); output[at + 2] = byte(b / a); output[at + 3] = alpha;
}

type Taps = { first: number; weights: Float64Array };
const nearest = (at: number, source: number, destination: number) => Math.floor((2 * at + 1) * source / (2 * destination));
function taps(at: number, source: number, destination: number, filter: ResampleFilterV1): Taps {
  if (filter === "nearest") return { first: nearest(at, source, destination), weights: Float64Array.of(1) };
  const centre = (2 * at + 1) * source / (2 * destination);
  const stretch = Math.max(1, source / destination);
  const radius = support(filter) * stretch;
  const first = Math.max(0, Math.floor(centre - radius + 0.5));
  const end = Math.min(source, Math.floor(centre + radius + 0.5));
  const weights = new Float64Array(end - first);
  let total = 0;
  for (let i = 0; i < weights.length; i++) total += weights[i] = weight(filter, (first + i - centre + 0.5) / stretch);
  for (let i = 0; i < weights.length; i++) weights[i] = weights[i]! / total;
  return { first, weights };
}

export class ResizeJob {
  private readonly source: readonly [number, number];
  private readonly destination: readonly [number, number];
  private readonly window: ResampleRect;
  readonly sourceRect: ResampleRect;
  private readonly filter: ResampleFilterV1;
  private readonly columns: Taps[];
  private ring: Float64Array;
  private readonly depth: number;
  private row: Taps | undefined;
  private next: number;
  private written = 0;
  private cancelled = false;

  constructor(source: readonly [number, number], destination: readonly [number, number], filter: ResampleFilterV1, window: ResampleRect) {
    this.source = source; this.destination = destination; this.window = window;
    extent(source[0], source[1]);
    extent(destination[0], destination[1]);
    if (source[0] > destination[0] * MAXIMUM_RESIZE_REDUCTION || source[1] > destination[1] * MAXIMUM_RESIZE_REDUCTION) fail("extent");
    if (window.x < 0 || window.y < 0 || window.width < 1 || window.height < 1 || window.x + window.width > destination[0] || window.y + window.height > destination[1]) fail("window");
    this.filter = source[0] === destination[0] && source[1] === destination[1] ? "nearest" : filter;
    this.columns = Array.from({ length: window.width }, (_, x) => taps(window.x + x, source[0], destination[0], this.filter));
    const top = taps(window.y, source[1], destination[1], this.filter);
    const bottom = taps(window.y + window.height - 1, source[1], destination[1], this.filter);
    const left = this.columns[0]!.first, last = this.columns[window.width - 1]!;
    this.sourceRect = { x: left, y: top.first, width: last.first + last.weights.length - left, height: bottom.first + bottom.weights.length - top.first };
    this.depth = this.filter === "nearest" ? 0 : Math.ceil(2 * support(this.filter) * Math.max(1, source[1] / destination[1])) + 2;
    this.ring = new Float64Array(this.depth * window.width * 4);
    this.next = top.first;
  }

  progress(): ResampleProgress {
    const width = this.window.width, nearestOnly = this.filter === "nearest";
    const rows = nearestOnly ? 0 : this.sourceRect.height;
    return { completed: (nearestOnly ? 0 : this.next - this.sourceRect.y) * width + this.written, total: (rows + this.window.height) * width, done: this.written === width * this.window.height };
  }

  cancel(): void {
    this.cancelled = true;
    this.ring = new Float64Array(0);
  }

  step(source: Uint8Array, output: Uint8Array, units: number): ResampleProgress {
    if (this.cancelled) fail("cancelled");
    const width = this.window.width, rect = this.sourceRect;
    if (source.length !== rect.width * rect.height * 4 || output.length !== width * this.window.height * 4) fail("samples");
    for (let spent = 0; spent < units && this.written < width * this.window.height;) {
      const x = this.written % width, y = this.window.y + Math.floor(this.written / width);
      if (this.filter === "nearest") {
        const at = ((nearest(y, this.source[1], this.destination[1]) - rect.y) * rect.width + this.columns[x]!.first - rect.x) * 4;
        output.set(source.subarray(at, at + 4), this.written * 4);
        this.written++;
        spent++;
        continue;
      }
      const row = (this.row ??= taps(y, this.source[1], this.destination[1], this.filter));
      if (this.next < row.first + row.weights.length) {
        this.filterRow(source);
        spent += width;
        continue;
      }
      let r = 0, g = 0, b = 0, a = 0;
      for (let i = 0; i < row.weights.length; i++) {
        const at = (((row.first + i) % this.depth) * width + x) * 4, w = row.weights[i]!;
        r += this.ring[at]! * w; g += this.ring[at + 1]! * w; b += this.ring[at + 2]! * w; a += this.ring[at + 3]! * w;
      }
      resolve(output, this.written * 4, r, g, b, a, 1);
      this.written++;
      spent++;
      if (this.written % width === 0) this.row = undefined;
    }
    return this.progress();
  }

  private filterRow(source: Uint8Array): void {
    const width = this.window.width, rect = this.sourceRect;
    const base = (this.next - rect.y) * rect.width;
    const slot = (this.next % this.depth) * width;
    for (let x = 0; x < width; x++) {
      const column = this.columns[x]!;
      let at = (base + column.first - rect.x) * 4, r = 0, g = 0, b = 0, a = 0;
      for (let i = 0; i < column.weights.length; i++, at += 4) {
        const alpha = source[at + 3]! * column.weights[i]!;
        r += source[at]! * alpha; g += source[at + 1]! * alpha; b += source[at + 2]! * alpha; a += alpha;
      }
      const to = (slot + x) * 4;
      this.ring[to] = r; this.ring[to + 1] = g; this.ring[to + 2] = b; this.ring[to + 3] = a;
    }
    this.next++;
  }
}

const stretchOf = (a: number, c: number) => { const length = Math.sqrt(a * a + c * c); return length < 1.000000001 ? 1 : Math.min(length, MAXIMUM_TRANSFORM_FOOTPRINT); };
const NO_MASK = new Uint8Array(0);

export class TransformJob {
  private readonly source: readonly [number, number];
  private readonly kind: SampleKindV1;
  private readonly window: ResampleRect;
  readonly sourceRect: ResampleRect | undefined;
  private readonly inverse: MatrixV1;
  private readonly filter: ResampleFilterV1;
  private readonly stretch: readonly [number, number];
  private written = 0;
  private cancelled = false;

  constructor(source: readonly [number, number], matrix: MatrixV1, filter: ResampleFilterV1, kind: SampleKindV1, window: ResampleRect) {
    this.source = source; this.kind = kind; this.window = window;
    extent(source[0], source[1]);
    extent(window.width, window.height, "window");
    const inverse = (this.inverse = invert(matrix));
    const exact = permutes(matrix) && matrix[4] === Math.floor(matrix[4]) && matrix[5] === Math.floor(matrix[5]);
    this.filter = exact ? "nearest" : filter;
    this.stretch = [stretchOf(inverse[0], inverse[2]), stretchOf(inverse[1], inverse[3])];
    const [left, top, right, bottom] = corners(inverse, window.x + 0.5, window.y + 0.5, window.x + window.width - 0.5, window.y + window.height - 0.5);
    const rx = support(this.filter) * this.stretch[0] + 1, ry = support(this.filter) * this.stretch[1] + 1;
    const clip = (v: number, limit: number) => Math.max(0, Math.min(limit, v)) + 0;
    const l = clip(Math.floor(left - rx), source[0]), t = clip(Math.floor(top - ry), source[1]);
    const r = clip(Math.ceil(right + rx), source[0]), b = clip(Math.ceil(bottom + ry), source[1]);
    this.sourceRect = r > l && b > t ? { x: l, y: t, width: r - l, height: b - t } : undefined;
  }

  progress(): ResampleProgress {
    const total = this.window.width * this.window.height;
    return { completed: this.written, total, done: this.written === total };
  }

  cancel(): void {
    this.cancelled = true;
  }

  step(source: Uint8Array, mask: Uint8Array | undefined, output: Uint8Array, units: number): ResampleProgress {
    if (this.cancelled) fail("cancelled");
    const selection = mask ?? NO_MASK;
    const area = this.sourceRect ? this.sourceRect.width * this.sourceRect.height : 0;
    const channels = this.kind === "pixels" ? 4 : 1;
    const total = this.window.width * this.window.height;
    if (source.length !== area * channels || (selection.length > 0 && (selection.length !== area || this.kind === "mask")) || output.length !== total * channels) fail("samples");
    const pixel = new Uint8Array(4);
    const end = Math.min(total, this.written + units);
    for (; this.written < end; this.written++) {
      const x = this.window.x + (this.written % this.window.width) + 0.5;
      const y = this.window.y + Math.floor(this.written / this.window.width) + 0.5;
      this.sample(source, selection, x, y, pixel);
      if (this.kind === "pixels") output.set(pixel, this.written * 4);
      else output[this.written] = pixel[3]!;
    }
    return this.progress();
  }

  private sample(source: Uint8Array, mask: Uint8Array, x: number, y: number, out: Uint8Array): void {
    out.fill(0);
    const rect = this.sourceRect;
    if (!rect) return;
    const m = this.inverse;
    const u = m[0] * x + m[2] * y + m[4], v = m[1] * x + m[3] * y + m[5];
    const [width, height] = this.source;
    const pixels = this.kind === "pixels";
    if (this.filter === "nearest") {
      const i = Math.floor(u), j = Math.floor(v);
      if (i < 0 || j < 0 || i >= width || j >= height) return;
      const at = (j - rect.y) * rect.width + i - rect.x;
      if (!pixels) { out[3] = source[at]!; return; }
      out.set(source.subarray(at * 4, at * 4 + 4));
      if (mask.length === 0) return;
      out[3] = byte(out[3]! * mask[at]! / 255);
      if (out[3] === 0) out.fill(0);
      return;
    }
    const [fx, fy] = this.stretch;
    const rx = support(this.filter) * fx, ry = support(this.filter) * fy;
    const left = Math.floor(u - rx + 0.5), right = Math.floor(u + rx + 0.5);
    const top = Math.floor(v - ry + 0.5), bottom = Math.floor(v + ry + 0.5);
    if (right <= 0 || bottom <= 0 || left >= width || top >= height) return;
    let totalX = 0, totalY = 0;
    for (let i = left; i < right; i++) totalX += weight(this.filter, (i - u + 0.5) / fx);
    for (let j = top; j < bottom; j++) totalY += weight(this.filter, (j - v + 0.5) / fy);
    let r = 0, g = 0, b = 0, a = 0;
    for (let j = Math.max(0, top); j < Math.min(height, bottom); j++) {
      const row = weight(this.filter, (j - v + 0.5) / fy);
      for (let i = Math.max(0, left); i < Math.min(width, right); i++) {
        const at = (j - rect.y) * rect.width + i - rect.x;
        let alpha = pixels ? source[at * 4 + 3]! : source[at]!;
        if (mask.length > 0) alpha = alpha * mask[at]! / 255;
        const weighted = alpha * (weight(this.filter, (i - u + 0.5) / fx) * row);
        if (pixels) { r += source[at * 4]! * weighted; g += source[at * 4 + 1]! * weighted; b += source[at * 4 + 2]! * weighted; }
        a += weighted;
      }
    }
    resolve(out, 0, r, g, b, a, totalX * totalY);
  }
}

export function dropFloating(base: Uint8Array, mask: Uint8Array, floating: Uint8Array): void {
  if (base.length !== floating.length || mask.length * 4 !== base.length) fail("samples");
  for (let at = 0; at < base.length; at += 4) {
    const rest = [base[at]!, base[at + 1]!, base[at + 2]!, base[at + 3]!] as [number, number, number, number];
    const selected = mask[at / 4]!;
    if (selected !== 0) {
      rest[3] = byte(rest[3] * (255 - selected) / 255);
      if (rest[3] === 0) rest.fill(0);
    }
    const top: PixelColor = [floating[at]!, floating[at + 1]!, floating[at + 2]!, floating[at + 3]!];
    floating.set(top[3] === 0 ? rest : sourceOver(rest, top, 1), at);
  }
}
