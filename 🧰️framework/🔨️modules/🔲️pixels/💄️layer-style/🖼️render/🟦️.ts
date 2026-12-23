/** 🖼️ The layer style planes and their composition, the TypeScript twin of the chunked renderer: distances follow
 * https://doi.org/10.4086/toc.2012.v008a019 and the shadow blur is the shared Gaussian filter. */
import type { PixelImage } from "../../✍️editing/🟦️.ts";
import { EffectFilterJob } from "../../🧩️compositing/✨️effect/🟦️.ts";
import { layerStyleFault, parseStyleColor, type LayerStyle } from "../🟦️.ts";

export type StylePlanes = { pad: number; under: PixelImage; over?: PixelImage };

const FAR = 1e7;
const INSIDE = 128;
const byte = (value: number) => Math.round(Math.min(1, Math.max(0, value)) * 255);

/** 📏️ The distance of every pixel centre of one row to the nearest seed pixel square: the parabolas of the pixel centres,
 * read half a pixel to either side. */
function envelope(row: Float64Array): void {
  const line = Float64Array.from(row);
  const sites = [0];
  const breaks = [-Infinity, Infinity];
  const meet = (q: number, p: number) => (line[q]! + q * q - (line[p]! + p * p)) / (2 * (q - p));
  let top = 0;
  for (let q = 1; q < row.length; q++) {
    let at = meet(q, sites[top]!);
    while (at <= breaks[top]!) at = meet(q, sites[--top]!);
    sites[++top] = q;
    breaks[top] = at;
    breaks[top + 1] = Infinity;
  }
  let nearest = 0;
  const read = (x: number) => {
    while (breaks[nearest + 1]! < x) nearest++;
    return (x - sites[nearest]!) ** 2 + line[sites[nearest]!]!;
  };
  for (let x = 0; x < row.length; x++) {
    const before = read(x - 0.5);
    row[x] = Math.sqrt(Math.min(line[x]!, before, read(x + 0.5)));
  }
}

function distances(inside: Uint8Array, width: number, height: number, seed: number): Float64Array {
  const field = new Float64Array(width * height);
  for (let x = 0; x < width; x++) {
    let distance = FAR;
    for (let y = 0; y < height; y++) field[y * width + x] = distance = inside[y * width + x] === seed ? 0 : distance + 1;
    distance = FAR;
    for (let y = height - 1; y >= 0; y--) {
      distance = Math.min(field[y * width + x]!, distance + 1);
      field[y * width + x] = Math.max(distance - 0.5, 0) ** 2;
    }
  }
  for (let y = 0; y < height; y++) envelope(field.subarray(y * width, (y + 1) * width));
  return field;
}

/** 🗺️ Renders the outer outline over the shadow, and the inner outline, `pad` pixels larger than `content` on every side. */
export function stylePlanes(content: PixelImage, style: LayerStyle): StylePlanes {
  const fault = layerStyleFault(style);
  if (fault) throw new RangeError(fault);
  const { dropShadow: shadow, outline } = style;
  const edge = outline ? parseStyleColor(outline.color, 4)!.map(channel => channel / 255) : [0, 0, 0, 0];
  const reach = !outline ? [0, 0] : outline.position === "outside" ? [outline.width, 0] : outline.position === "inside" ? [0, outline.width] : [outline.width / 2, outline.width / 2];
  const deviation = (shadow?.blur ?? 0) / 2;
  const cast = shadow ? Math.ceil(Math.max(Math.abs(shadow.offsetX), Math.abs(shadow.offsetY)) + 3 * deviation) + 2 : 0;
  const pad = Math.ceil(reach[0]!) + 1 + cast;
  const width = content.width + 2 * pad;
  const height = content.height + 2 * pad;
  const count = width * height;
  const alpha = new Uint8Array(count);
  for (let y = 0; y < content.height; y++) for (let x = 0; x < content.width; x++) alpha[(y + pad) * width + x + pad] = content.pixels[(y * content.width + x) * 4 + 3]!;
  const inside = Uint8Array.from(alpha, value => Number(value >= INSIDE));
  const outer = reach[0]! > 0 ? distances(inside, width, height, 1) : undefined;
  const inner = reach[1]! > 0 ? distances(inside, width, height, 0) : undefined;
  const cover = [new Float64Array(count), new Float64Array(count)] as const;
  const silhouette = new Float64Array(count);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const at = y * width + x;
      if (outer) {
        const border = inside[at] === 1 && alpha[at]! < 255 && ((x > 0 && !inside[at - 1]) || (x + 1 < width && !inside[at + 1]) || (y > 0 && !inside[at - width]) || (y + 1 < height && !inside[at + width]));
        cover[0][at] = inside[at] ? Number(border) : Math.min(1, Math.max(0, reach[0]! + 0.5 - outer[at]!));
      }
      if (inner) cover[1][at] = inside[at] ? Math.min(1, Math.max(0, reach[1]! + 0.5 - inner[at]!)) : alpha[at]! > 0 ? Math.min(1, reach[1]!) : 0;
      const own = alpha[at]! / 255;
      silhouette[at] = own + cover[0][at]! * edge[3]! * (1 - own);
    }
  let shade: Uint8Array | undefined;
  if (shadow) {
    const pixels = new Uint8Array(count * 4);
    const sample = (x: number, y: number) => (x >= 0 && x < width && y >= 0 && y < height ? silhouette[y * width + x]! : 0);
    for (let y = 0; y < height; y++)
      for (let x = 0; x < width; x++) {
        const sx = x - shadow.offsetX, sy = y - shadow.offsetY;
        const left = Math.floor(sx), top = Math.floor(sy), fx = sx - left, fy = sy - top;
        pixels[(y * width + x) * 4 + 3] = byte((sample(left, top) * (1 - fx) + sample(left + 1, top) * fx) * (1 - fy) + (sample(left, top + 1) * (1 - fx) + sample(left + 1, top + 1) * fx) * fy);
      }
    const job = new EffectFilterJob({ width, height, pixels }, { blur: deviation });
    while (!job.done()) job.advance(1 << 16);
    shade = job.result().pixels;
  }
  const color = shadow ? parseStyleColor(shadow.color, 3)!.map(channel => channel / 255) : [0, 0, 0];
  const under = new Uint8Array(count * 4);
  const over = inner ? new Uint8Array(count * 4) : undefined;
  for (let at = 0; at < count; at++) {
    const cast = shade ? (shade[at * 4 + 3]! / 255) * shadow!.opacity : 0;
    const line = cover[0][at]! * edge[3]!;
    const total = line + cast * (1 - line);
    if (total > 0) {
      for (let c = 0; c < 3; c++) under[at * 4 + c] = byte((edge[c]! * line + color[c]! * cast * (1 - line)) / total);
      under[at * 4 + 3] = byte(total);
    }
    const atop = cover[1][at]! * edge[3]!;
    if (over && atop > 0) {
      for (let c = 0; c < 3; c++) over[at * 4 + c] = byte(edge[c]!);
      over[at * 4 + 3] = byte(atop);
    }
  }
  return { pad, under: { width, height, pixels: under }, ...(over ? { over: { width, height, pixels: over } } : {}) };
}

/** 🧩️ Paints a styled layer on a transparent canvas with its content at `left`, `top`: the inner outline atop the content,
 * both over the under plane, all at the layer opacity. */
export function composeStyled(content: PixelImage, style: LayerStyle, canvas: { width: number; height: number }, left: number, top: number, opacity = 1): Uint8Array {
  const planes = stylePlanes(content, style);
  const output = new Uint8Array(canvas.width * canvas.height * 4);
  const read = (image: PixelImage, x: number, y: number): [number, number, number, number] => {
    if (x < 0 || y < 0 || x >= image.width || y >= image.height) return [0, 0, 0, 0];
    const at = (y * image.width + x) * 4;
    return [image.pixels[at]! / 255, image.pixels[at + 1]! / 255, image.pixels[at + 2]! / 255, image.pixels[at + 3]! / 255];
  };
  for (let y = 0; y < canvas.height; y++)
    for (let x = 0; x < canvas.width; x++) {
      const under = read(planes.under, x - left + planes.pad, y - top + planes.pad);
      const own = read(content, x - left, y - top);
      const over = planes.over ? read(planes.over, x - left + planes.pad, y - top + planes.pad) : ([0, 0, 0, 0] as const);
      const front = [0, 1, 2].map(c => own[c]! + (over[c]! - own[c]!) * over[3]);
      const total = own[3] + under[3] * (1 - own[3]);
      if (total === 0 || opacity === 0) continue;
      const at = (y * canvas.width + x) * 4;
      for (let c = 0; c < 3; c++) output[at + c] = byte((front[c]! * own[3] + under[c]! * under[3] * (1 - own[3])) / total);
      output[at + 3] = byte(total * opacity);
    }
  return output;
}
