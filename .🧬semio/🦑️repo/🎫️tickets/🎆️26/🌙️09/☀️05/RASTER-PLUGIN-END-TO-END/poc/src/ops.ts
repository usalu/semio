/** ⚙️ Pure pixel operations on whole buffers, run in the worker with progress. */
import { selectionMask } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { TransformJob, type MatrixV1 } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🔁️resample/🟦️.ts";
import { morphMask, type Morph } from "./morph.ts";
import { compose, type Node } from "./compose.ts";
import type { Bytes, Mask, Pixels, Rect } from "./doc.ts";

export type Progress = (done: number) => void;
export type Buffer = { data: Pixels; width: number; height: number; x: number; y: number; mask: Bytes | null };
export type Size = { width: number; height: number };
export type SelectMode = "replace" | "add" | "subtract";
export type Shape = { kind: "all" } | { kind: "invert" } | { kind: "rect" | "ellipse"; rect: Rect } | { kind: "polygon"; points: [number, number][] } | { kind: "wand"; layer: Buffer; x: number; y: number; tolerance: number };

export const MAXIMUM_LAYER_PIXELS = 64 * 1024 * 1024;

export function boundsOf(data: Uint8Array | Uint8ClampedArray, width: number, height: number, stride = 1, offset = 0): Rect | null {
  let left = width, top = height, right = -1, bottom = -1;
  for (let y = 0, i = offset; y < height; y++)
    for (let x = 0; x < width; x++, i += stride)
      if (data[i]) {
        if (x < left) left = x;
        if (x > right) right = x;
        if (y < top) top = y;
        bottom = y;
      }
  return right < 0 ? null : { x: left, y: top, w: right - left + 1, h: bottom - top + 1 };
}
export const contentBounds = (buffer: Buffer): Rect | null => {
  const rect = boundsOf(buffer.data, buffer.width, buffer.height, 4, 3);
  return rect && { ...rect, x: rect.x + buffer.x, y: rect.y + buffer.y };
};
export const maskOf = (data: Bytes, size: Size): Mask | null => {
  const bounds = boundsOf(data, size.width, size.height);
  return bounds ? { data, bounds } : null;
};

function copyInto(target: Uint8Array | Uint8ClampedArray, tw: number, th: number, source: Uint8Array | Uint8ClampedArray, sw: number, sh: number, dx: number, dy: number, channels: number): void {
  const left = Math.max(0, -dx), right = Math.min(sw, tw - dx);
  if (right <= left) return;
  for (let y = Math.max(0, -dy); y < Math.min(sh, th - dy); y++) target.set(source.subarray((y * sw + left) * channels, (y * sw + right) * channels), ((y + dy) * tw + dx + left) * channels);
}

export function extend(buffer: Buffer, size: Size, extra: Rect | null = null): Buffer {
  const content = contentBounds(buffer);
  let left = 0, top = 0, right = size.width, bottom = size.height;
  for (const rect of [content, extra])
    if (rect) (left = Math.min(left, rect.x)), (top = Math.min(top, rect.y)), (right = Math.max(right, rect.x + rect.w)), (bottom = Math.max(bottom, rect.y + rect.h));
  if ((right - left) * (bottom - top) > MAXIMUM_LAYER_PIXELS) (left = 0), (top = 0), (right = size.width), (bottom = size.height);
  if (left === buffer.x && top === buffer.y && right - left === buffer.width && bottom - top === buffer.height) return buffer;
  const width = right - left, height = bottom - top;
  const data = new Uint8ClampedArray(width * height * 4);
  copyInto(data, width, height, buffer.data, buffer.width, buffer.height, buffer.x - left, buffer.y - top, 4);
  let mask: Bytes | null = null;
  if (buffer.mask) {
    mask = new Uint8Array(width * height).fill(255);
    copyInto(mask, width, height, buffer.mask, buffer.width, buffer.height, buffer.x - left, buffer.y - top, 1);
  }
  return { data, width, height, x: left, y: top, mask };
}

export function window(buffer: Buffer, rect: Rect): Pixels {
  const out = new Uint8ClampedArray(rect.w * rect.h * 4);
  copyInto(out, rect.w, rect.h, buffer.data, buffer.width, buffer.height, buffer.x - rect.x, buffer.y - rect.y, 4);
  return out;
}

function blendOver(target: Pixels, to: number, r: number, g: number, b: number, sa: number): void {
  const da = target[to + 3]! / 255, alpha = sa + da * (1 - sa);
  target[to] = (r * sa + target[to]! * da * (1 - sa)) / alpha;
  target[to + 1] = (g * sa + target[to + 1]! * da * (1 - sa)) / alpha;
  target[to + 2] = (b * sa + target[to + 2]! * da * (1 - sa)) / alpha;
  target[to + 3] = alpha * 255;
}

export function drop(buffer: Buffer, floating: Pixels, rect: Rect): void {
  for (let y = 0; y < rect.h; y++) {
    const ty = rect.y + y - buffer.y;
    if (ty < 0 || ty >= buffer.height) continue;
    for (let x = 0; x < rect.w; x++) {
      const tx = rect.x + x - buffer.x, from = (y * rect.w + x) * 4, sa = floating[from + 3]! / 255;
      if (sa && tx >= 0 && tx < buffer.width) blendOver(buffer.data, (ty * buffer.width + tx) * 4, floating[from]!, floating[from + 1]!, floating[from + 2]!, sa);
    }
  }
}

function eachSelected(buffer: Buffer, size: Size, selection: Mask | null, progress: Progress, visit: (index: number, coverage: number) => void): void {
  const area = selection?.bounds ?? { x: 0, y: 0, w: size.width, h: size.height };
  for (let y = area.y; y < area.y + area.h; y++) {
    for (let x = area.x; x < area.x + area.w; x++) {
      const coverage = selection ? selection.data[y * size.width + x]! : 255;
      if (coverage) visit((y - buffer.y) * buffer.width + x - buffer.x, coverage);
    }
    if (!(y & 255)) progress((y - area.y) / area.h);
  }
}

export function fill(buffer: Buffer, size: Size, selection: Mask | null, color: [number, number, number], opacity: number, progress: Progress): Buffer {
  eachSelected(buffer, size, selection, progress, (index, coverage) => blendOver(buffer.data, index * 4, color[0], color[1], color[2], (coverage / 255) * opacity));
  return buffer;
}

export function clear(buffer: Buffer, size: Size, selection: Mask | null, progress: Progress): Buffer {
  if (!selection) {
    buffer.data.fill(0);
    return buffer;
  }
  eachSelected(buffer, size, selection, progress, (index, coverage) => (buffer.data[index * 4 + 3] = buffer.data[index * 4 + 3]! * (1 - coverage / 255)));
  return buffer;
}

export function lift(buffer: Buffer, size: Size, selection: Mask | null): { data: Pixels; rect: Rect } | null {
  const rect = selection?.bounds ?? contentBounds(buffer);
  if (!rect) return null;
  const data = window(buffer, rect);
  if (selection) for (let y = 0; y < rect.h; y++) for (let x = 0; x < rect.w; x++) data[(y * rect.w + x) * 4 + 3] = (data[(y * rect.w + x) * 4 + 3]! * selection.data[(y + rect.y) * size.width + x + rect.x]!) / 255;
  return { data, rect };
}

export function moveSelection(buffer: Buffer, size: Size, selection: Mask, dx: number, dy: number, progress: Progress): { layer: Buffer; selection: Mask | null } {
  const lifted = lift(buffer, size, selection)!;
  clear(buffer, size, selection, done => progress(done / 3));
  const target = { ...lifted.rect, x: lifted.rect.x + dx, y: lifted.rect.y + dy };
  const layer = extend(buffer, size, target);
  drop(layer, lifted.data, target);
  progress(2 / 3);
  const moved = new Uint8Array(size.width * size.height);
  copyInto(moved, size.width, size.height, selection.data, size.width, size.height, dx, dy, 1);
  return { layer, selection: maskOf(moved, size) };
}

export function flood(pixels: Pixels, width: number, height: number, x: number, y: number, tolerance: number, progress: Progress = () => {}): Bytes {
  const total = width * height, mask = new Uint8Array(total), seen = new Uint8Array(total), queue = new Int32Array(total);
  const seed = y * width + x;
  const r = pixels[seed * 4]!, g = pixels[seed * 4 + 1]!, b = pixels[seed * 4 + 2]!, a = pixels[seed * 4 + 3]!;
  let head = 0, tail = 1;
  queue[0] = seed;
  seen[seed] = 1;
  while (head < tail) {
    if (!(head & 0xfffff)) progress(head / total);
    const index = queue[head++]!, at = index * 4;
    if (Math.abs(pixels[at]! - r) > tolerance || Math.abs(pixels[at + 1]! - g) > tolerance || Math.abs(pixels[at + 2]! - b) > tolerance || Math.abs(pixels[at + 3]! - a) > tolerance) continue;
    mask[index] = 255;
    const px = index % width;
    if (px > 0 && !seen[index - 1]) (seen[index - 1] = 1), (queue[tail++] = index - 1);
    if (px + 1 < width && !seen[index + 1]) (seen[index + 1] = 1), (queue[tail++] = index + 1);
    if (index >= width && !seen[index - width]) (seen[index - width] = 1), (queue[tail++] = index - width);
    if (index + width < total && !seen[index + width]) (seen[index + width] = 1), (queue[tail++] = index + width);
  }
  return mask;
}

export function select(shape: Shape, size: Size, current: Mask | null, mode: SelectMode, progress: Progress): Mask | null {
  const { width, height } = size;
  let next: Bytes;
  if (shape.kind === "all") next = new Uint8Array(width * height).fill(255);
  else if (shape.kind === "invert") {
    next = new Uint8Array(width * height);
    for (let i = 0; i < next.length; i++) next[i] = current ? 255 - current.data[i]! : 255;
    mode = "replace";
  } else if (shape.kind === "wand") next = flood(window(shape.layer, { x: 0, y: 0, w: width, h: height }), width, height, shape.x, shape.y, shape.tolerance, progress);
  else if (shape.kind === "polygon") {
    const paint = new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true })!;
    paint.beginPath();
    shape.points.forEach(([x, y], i) => (i ? paint.lineTo(x, y) : paint.moveTo(x, y)));
    paint.fill();
    const pixels = paint.getImageData(0, 0, width, height).data;
    next = new Uint8Array(width * height);
    for (let i = 0; i < next.length; i++) next[i] = pixels[i * 4 + 3]!;
  } else if (shape.kind === "ellipse") next = selectionMask(width, height, { kind: "ellipse", x: shape.rect.x, y: shape.rect.y, width: shape.rect.w, height: shape.rect.h }) as Bytes;
  else {
    next = new Uint8Array(width * height);
    const { x, y, w, h } = shape.rect;
    for (let row = Math.max(0, y); row < Math.min(height, y + h); row++) next.fill(255, row * width + Math.max(0, x), row * width + Math.max(0, Math.min(width, x + w)));
  }
  progress(0.8);
  if (mode === "add" && current) for (let i = 0; i < next.length; i++) next[i] = Math.max(next[i]!, current.data[i]!);
  if (mode === "subtract") for (let i = 0; i < next.length; i++) next[i] = current ? Math.min(current.data[i]!, 255 - next[i]!) : 0;
  return maskOf(next, size);
}

export const morph = (selection: Mask, size: Size, kind: Morph, radius: number): Mask | null => maskOf(morphMask(selection.data, size.width, size.height, kind, radius), size);

export type Turn = "cw" | "ccw" | "flipH" | "flipV";
function turnBytes<T extends Uint32Array | Uint8Array>(source: T, out: T, width: number, height: number, kind: Turn): T {
  const nw = kind === "cw" || kind === "ccw" ? height : width;
  for (let y = 0, i = 0; y < height; y++)
    for (let x = 0; x < width; x++, i++) out[kind === "cw" ? x * nw + (height - 1 - y) : kind === "ccw" ? (width - 1 - x) * nw + y : kind === "flipH" ? y * width + (width - 1 - x) : (height - 1 - y) * width + x] = source[i]!;
  return out;
}
export function rearrange(buffer: Buffer, size: Size, kind: Turn): Buffer {
  const { width, height, x, y } = buffer;
  const data = new Uint8ClampedArray(buffer.data.length);
  turnBytes(new Uint32Array(buffer.data.buffer), new Uint32Array(data.buffer), width, height, kind);
  const mask = buffer.mask && turnBytes(buffer.mask, new Uint8Array(buffer.mask.length), width, height, kind);
  const turned = kind === "cw" || kind === "ccw";
  const nx = kind === "cw" ? size.height - y - height : kind === "ccw" ? y : kind === "flipH" ? size.width - x - width : x;
  const ny = kind === "cw" ? x : kind === "ccw" ? size.width - x - width : kind === "flipV" ? size.height - y - height : y;
  return { data, mask, width: turned ? height : width, height: turned ? width : height, x: nx, y: ny };
}

export function resize(buffer: Buffer, from: Size, to: Size): Buffer {
  const sx = to.width / from.width, sy = to.height / from.height;
  const width = Math.max(1, Math.round(buffer.width * sx)), height = Math.max(1, Math.round(buffer.height * sy));
  const scale = (pixels: Pixels) => {
    const source = new OffscreenCanvas(buffer.width, buffer.height);
    source.getContext("2d")!.putImageData(new ImageData(pixels, buffer.width, buffer.height), 0, 0);
    const target = new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true })!;
    target.imageSmoothingQuality = "high";
    target.drawImage(source, 0, 0, width, height);
    return target.getImageData(0, 0, width, height).data;
  };
  let mask: Bytes | null = null;
  if (buffer.mask) {
    const expanded = new Uint8ClampedArray(buffer.mask.length * 4);
    for (let i = 0; i < buffer.mask.length; i++) expanded[i * 4 + 3] = buffer.mask[i]!;
    const scaled = scale(expanded);
    mask = new Uint8Array(width * height);
    for (let i = 0; i < mask.length; i++) mask[i] = scaled[i * 4 + 3]!;
  }
  return { data: scale(buffer.data), mask, width, height, x: Math.round(buffer.x * sx), y: Math.round(buffer.y * sy) };
}

export type Flat = Omit<Node, "source" | "paint"> & { pixels: Buffer | null };
export function flatten(nodes: Flat[], size: Size, progress: Progress): Pixels {
  const make = () => new OffscreenCanvas(size.width, size.height).getContext("2d", { willReadFrequently: true })!;
  const ready = nodes.map((node, i) => {
    let source: OffscreenCanvas | undefined;
    if (node.pixels) {
      const { data, width, height, mask } = node.pixels;
      if (mask) for (let p = 0; p < mask.length; p++) data[p * 4 + 3] = (data[p * 4 + 3]! * mask[p]!) / 255;
      source = new OffscreenCanvas(width, height);
      source.getContext("2d")!.putImageData(new ImageData(data, width, height), 0, 0);
    }
    progress((i + 1) / (nodes.length + 1));
    return { ...node, source };
  });
  const context = make();
  compose(context, ready, make);
  return context.getImageData(0, 0, size.width, size.height).data;
}

export async function render(nodes: Flat[], size: Size, type: string, quality: number, progress: Progress): Promise<Blob> {
  const pixels = flatten(nodes, size, progress);
  const target = new OffscreenCanvas(size.width, size.height);
  const context = target.getContext("2d")!;
  context.putImageData(new ImageData(pixels, size.width, size.height), 0, 0);
  if (type === "image/jpeg") {
    context.globalCompositeOperation = "destination-over";
    context.fillStyle = "#fff";
    context.fillRect(0, 0, size.width, size.height);
  }
  return target.convertToBlob({ type, quality });
}
export function invertBytes(mask: Bytes): Bytes {
  for (let i = 0; i < mask.length; i++) mask[i] = 255 - mask[i]!;
  return mask;
}

export function transform(base: Buffer, size: Size, source: Pixels, width: number, height: number, matrix: MatrixV1, progress: Progress): Buffer {
  const corners = [[0, 0], [width, 0], [0, height], [width, height]].map(([x, y]) => [matrix[0] * x! + matrix[2] * y! + matrix[4], matrix[1] * x! + matrix[3] * y! + matrix[5]] as const);
  const round = (v: number) => (Math.abs(v - Math.round(v)) < 1e-6 ? Math.round(v) : v);
  const left = Math.floor(round(Math.min(...corners.map(c => c[0])))), top = Math.floor(round(Math.min(...corners.map(c => c[1]))));
  const placed = { x: left, y: top, w: Math.ceil(round(Math.max(...corners.map(c => c[0])))) - left, h: Math.ceil(round(Math.max(...corners.map(c => c[1])))) - top };
  if (placed.w < 1 || placed.h < 1 || placed.w * placed.h > MAXIMUM_LAYER_PIXELS) return base;
  const job = new TransformJob([width, height], matrix, "bilinear", "pixels", { x: placed.x, y: placed.y, width: placed.w, height: placed.h });
  const output = new Uint8Array(placed.w * placed.h * 4);
  const rect = job.sourceRect;
  const samples = new Uint8Array(rect ? rect.width * rect.height * 4 : 0);
  if (rect) for (let y = 0; y < rect.height; y++) samples.set(source.subarray(((rect.y + y) * width + rect.x) * 4, ((rect.y + y) * width + rect.x + rect.width) * 4), y * rect.width * 4);
  while (!job.step(samples, undefined, output, 1 << 18).done) progress(job.progress().completed / job.progress().total);
  const layer = extend(base, size, placed);
  drop(layer, new Uint8ClampedArray(output.buffer), placed);
  return layer;
}
