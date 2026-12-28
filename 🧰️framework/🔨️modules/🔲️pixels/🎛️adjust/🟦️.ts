/** 🎛️ Colour adjustments, noise, gradient fills and retouch brushes on straight RGBA8, in integer arithmetic so that
 * every replica computes the same bytes window by window. Twin of `🦀️.rs`; the values are `🧬️schema/🔣️.json`. */
import { sourceOver, type PixelRect } from "../✍️editing/🟦️.ts";
import { lookupCube, MAXIMUM_CUBE_SIZE } from "./🧊️cube/🟦️.ts";
import type { Effect, Retouch, Rgba, Stroke } from "./🧬️schema/🟦️.ts";

export * from "./🧬️schema/🟦️.ts";
export * from "./🧊️cube/🟦️.ts";
export type { PixelRect };

export type Progress = { completed: number; total: number; done: boolean };

export const TILE_SIDE = 128;
export const MAXIMUM_SIDE = 16384;
export const MAXIMUM_STROKE_POINTS = 8192;
export const MAXIMUM_DABS = 65536;
const ONE = 16777216;
const FULL = 65025;
const BAYER = [0, 32, 8, 40, 2, 34, 10, 42, 48, 16, 56, 24, 50, 18, 58, 26, 12, 44, 4, 36, 14, 46, 6, 38, 60, 28, 52, 20, 62, 30, 54, 22, 3, 35, 11, 43, 1, 33, 9, 41, 51, 19, 59, 27, 49, 17, 57, 25, 15, 47, 7, 39, 13, 45, 5, 37, 63, 31, 55, 23, 61, 29, 53, 21];

const floorDiv = (a: number, b: number) => Math.floor(a / b);
const roundDiv = (a: number, b: number) => Math.floor((2 * a + b) / (2 * b));
const clamp = (v: number, min: number, max: number) => (v < min ? min : v > max ? max : v);
const root = (n: number) => Math.floor(Math.sqrt(n));
const luma = (r: number, g: number, b: number) => 2126 * r + 7152 * g + 722 * b;
const check = (ok: boolean, what: string): void => { if (!ok) throw new RangeError(what); };
const whole = (v: number, min: number, max: number, what: string) => check(Number.isInteger(v) && v >= min && v <= max, what);

const ROOTS: number[] = (() => {
  const roots = [root(2 * ONE * ONE)];
  while (roots.length < 24) roots.push(root(roots[roots.length - 1]! * ONE));
  return roots;
})();

function log2q(value: number): number {
  let exponent = 0;
  while (value >= 2 ** (exponent + 1)) exponent++;
  let mantissa = value * 2 ** (24 - exponent), fraction = 0;
  for (let bit = 0; bit < 24; bit++) {
    mantissa = floorDiv(mantissa * mantissa, ONE);
    fraction *= 2;
    if (mantissa >= 2 * ONE) { mantissa = floorDiv(mantissa, 2); fraction += 1; }
  }
  return exponent * ONE + fraction;
}

/** 🔢️ `(n / d) ^ (num / den)` in units of `2^-24`, for `0 <= n <= d <= 65535`, without a platform `pow`. */
export function powQ(n: number, d: number, num: number, den: number): number {
  if (n === 0) return 0;
  const exponent = floorDiv((log2q(n) - log2q(d)) * num, den);
  const shift = floorDiv(exponent, ONE), fraction = exponent - shift * ONE;
  let value = ONE;
  for (let bit = 0; bit < 24; bit++) if (floorDiv(fraction, 2 ** (23 - bit)) % 2 === 1) value = floorDiv(value * ROOTS[bit]!, ONE);
  if (shift === 0) return value;
  return -shift > 25 ? 0 : roundDiv(value, 2 ** -shift);
}

/** ☀️ The exposure law on linear light `value^2.2`, the twin of the Rust table. */
function exposureTable(exposure: number, offset: number, gamma: number): Uint8Array {
  const stops = floorDiv(exposure, 100);
  const gain = 2 * powQ(1, 2, 100 - (exposure - stops * 100), 100);
  return Uint8Array.from({ length: 256 }, (_, x) => {
    const scaled = floorDiv(powQ(x, 255, 22, 10) * gain, ONE);
    const lit = clamp((stops >= 0 ? scaled * 2 ** stops : floorDiv(scaled, 2 ** -stops)) + roundDiv(offset * ONE, 1000), 0, ONE);
    return roundDiv(powQ(lit, ONE, 1000, 22 * gamma) * 255, ONE);
  });
}

const mix = (h: number) => {
  h = Math.imul(h ^ (h >>> 16), 0x7feb352d);
  h = Math.imul(h ^ (h >>> 15), 0x846ca68b);
  return (h ^ (h >>> 16)) >>> 0;
};

/** 🎲️ The 32 random bits of one channel of one pixel: a pure function of seed and position. */
export function noiseBits(seed: number, x: number, y: number, channel: number): number {
  const column = mix((seed ^ Math.imul(x, 0x9e3779b1)) >>> 0);
  const row = mix((column ^ Math.imul(y, 0x85ebca77)) >>> 0);
  return mix((row ^ Math.imul(channel, 0xc2b2ae3d)) >>> 0);
}

/** 📈️ The 256-entry table of a curve through `points`: monotone cubic Hermite with harmonic-mean slopes, flat outside. */
export function curveTable(points: readonly (readonly [number, number])[]): Uint8Array {
  check(points.length >= 2 && points.length <= 16, "A curve takes 2 to 16 points");
  points.forEach(([x, y], at) => {
    whole(x, 0, 255, "Curve input out of range");
    whole(y, 0, 255, "Curve output out of range");
    check(at === 0 || x > points[at - 1]![0], "Curve inputs must increase");
  });
  const secants = points.slice(1).map(([x, y], at) => Math.trunc((y - points[at]![1]) * 65536 / (x - points[at]![0])));
  const slopes = points.map((_, at) => {
    if (at === 0) return secants[0]!;
    if (at === points.length - 1) return secants[at - 1]!;
    const before = secants[at - 1]!, after = secants[at]!;
    return (before > 0 && after > 0) || (before < 0 && after < 0) ? Math.trunc(2 * before * after / (before + after)) : 0;
  });
  const table = new Uint8Array(256);
  let segment = 0;
  for (let x = 0; x < 256; x++) {
    if (x <= points[0]![0]) { table[x] = points[0]![1]; continue; }
    if (x >= points[points.length - 1]![0]) { table[x] = points[points.length - 1]![1]; continue; }
    while (x > points[segment + 1]![0]) segment++;
    const [x0, y0] = points[segment]!, [x1, y1] = points[segment + 1]!;
    const h = x1 - x0, s = x - x0, s2 = s * s, s3 = s2 * s, h2 = h * h, h3 = h2 * h;
    const value = 65536 * (y0 * (2 * s3 - 3 * s2 * h + h3) + y1 * (3 * s2 * h - 2 * s3)) + h * (slopes[segment]! * (s3 - 2 * s2 * h + s * h2) + slopes[segment + 1]! * (s3 - s2 * h));
    table[x] = clamp(roundDiv(value, h3 * 65536), 0, 255);
  }
  return table;
}

function levelsTable(effect: Extract<Effect, { kind: "levels" }>): Uint8Array {
  const { inputBlack, inputWhite, gamma, outputBlack, outputWhite } = effect;
  whole(inputBlack, 0, 254, "Input black out of range");
  whole(inputWhite, inputBlack + 1, 255, "Input white out of range");
  whole(gamma, 10, 999, "Gamma out of range");
  whole(outputBlack, 0, 255, "Output black out of range");
  whole(outputWhite, 0, 255, "Output white out of range");
  const span = inputWhite - inputBlack;
  return Uint8Array.from({ length: 256 }, (_, x) => {
    const t = clamp(x - inputBlack, 0, span);
    if (gamma === 100) return outputBlack + roundDiv((outputWhite - outputBlack) * t, span);
    return outputBlack + roundDiv((outputWhite - outputBlack) * powQ(t, span, 100, gamma), ONE);
  });
}

const CHANNELS = { rgb: [0, 1, 2], red: [0], green: [1], blue: [2] } as const;
const IDENTITY = Uint8Array.from({ length: 256 }, (_, x) => x);

function channelTables(channel: keyof typeof CHANNELS, table: Uint8Array): Uint8Array[] {
  check(Object.hasOwn(CHANNELS, channel), "Unknown channel");
  return [0, 1, 2].map(c => ((CHANNELS[channel] as readonly number[]).includes(c) ? table : IDENTITY));
}

type Writer = (pixels: Uint8Array, at: number, x: number, y: number, coverage: number) => void;

const store = (pixels: Uint8Array, at: number, r: number, g: number, b: number, coverage: number): void => {
  if (coverage === 255) { pixels[at] = r; pixels[at + 1] = g; pixels[at + 2] = b; return; }
  const keep = 255 - coverage;
  pixels[at] = roundDiv(pixels[at]! * keep + r * coverage, 255);
  pixels[at + 1] = roundDiv(pixels[at + 1]! * keep + g * coverage, 255);
  pixels[at + 2] = roundDiv(pixels[at + 2]! * keep + b * coverage, 255);
};

const tabled = (tables: Uint8Array[]): Writer => (pixels, at, _x, _y, coverage) => store(pixels, at, tables[0]![pixels[at]!]!, tables[1]![pixels[at + 1]!]!, tables[2]![pixels[at + 2]!]!, coverage);

function hueSaturation(effect: Extract<Effect, { kind: "hueSaturation" }>): Writer {
  const { hue, saturation, lightness } = effect;
  whole(hue, -180, 180, "Hue out of range");
  whole(saturation, -100, 100, "Saturation out of range");
  whole(lightness, -100, 100, "Lightness out of range");
  const light = (v: number) => (lightness >= 0 ? v + roundDiv((255 - v) * lightness, 100) : roundDiv(v * (100 + lightness), 100));
  return (pixels, at, _x, _y, coverage) => {
    const r = pixels[at]!, g = pixels[at + 1]!, b = pixels[at + 2]!;
    const max = Math.max(r, g, b), min = Math.min(r, g, b), c = max - min;
    if (c === 0) { const grey = light(r); store(pixels, at, grey, grey, grey, coverage); return; }
    const sum = max + min, chroma = Math.min(roundDiv(c * (100 + saturation), 100), 255 - Math.abs(sum - 255));
    const unit = 60 * c, turn = 6 * unit;
    let position = max === r ? 60 * (g - b) : max === g ? 120 * c + 60 * (b - r) : 240 * c + 60 * (r - g);
    position = (((position + hue * c) % turn) + turn) % turn;
    const sector = floorDiv(position, unit), rest = position % unit, ramp = sector % 2 === 0 ? rest : unit - rest;
    const low = sum - chroma, high = sum + chroma;
    const hi = light(roundDiv(high, 2)), lo = light(roundDiv(low, 2)), mid = light(roundDiv(low * unit + 2 * chroma * ramp, 2 * unit));
    const [red, green, blue] = sector === 0 ? [hi, mid, lo] : sector === 1 ? [mid, hi, lo] : sector === 2 ? [lo, hi, mid] : sector === 3 ? [lo, mid, hi] : sector === 4 ? [mid, lo, hi] : [hi, lo, mid];
    store(pixels, at, red!, green!, blue!, coverage);
  };
}

function colorBalance(effect: Extract<Effect, { kind: "colorBalance" }>): Writer {
  const { shadows, midtones, highlights, preserveLuminosity } = effect;
  for (const range of [shadows, midtones, highlights]) {
    check(range.length === 3, "A tonal range takes three amounts");
    range.forEach(v => whole(v, -100, 100, "Balance amount out of range"));
  }
  const tables = [0, 1, 2].map(c => Uint8Array.from({ length: 256 }, (_, x) => {
    const dark = Math.max(0, 255 - 2 * x), bright = Math.max(0, 2 * x - 255);
    return clamp(x + roundDiv(shadows[c]! * dark + midtones[c]! * (255 - dark - bright) + highlights[c]! * bright, 255), 0, 255);
  }));
  if (!preserveLuminosity) return tabled(tables);
  return (pixels, at, _x, _y, coverage) => {
    const r = tables[0]![pixels[at]!]!, g = tables[1]![pixels[at + 1]!]!, b = tables[2]![pixels[at + 2]!]!;
    const shift = roundDiv(luma(pixels[at]!, pixels[at + 1]!, pixels[at + 2]!) - luma(r, g, b), 10000);
    store(pixels, at, clamp(r + shift, 0, 255), clamp(g + shift, 0, 255), clamp(b + shift, 0, 255), coverage);
  };
}

function noise(effect: Extract<Effect, { kind: "noise" }>): Writer {
  const { seed, amount, distribution, monochrome } = effect;
  whole(seed, 0, 0xffffffff, "Seed out of range");
  whole(amount, 0, 255, "Noise amount out of range");
  check(distribution === "uniform" || distribution === "gaussian", "Unknown distribution");
  const delta = (bits: number) => (distribution === "uniform" ? (bits % (2 * amount + 1)) - amount : roundDiv(((bits & 255) + ((bits >>> 8) & 255) + ((bits >>> 16) & 255) + (bits >>> 24) - 510) * amount, 148));
  return (pixels, at, x, y, coverage) => {
    const first = delta(noiseBits(seed, x, y, 0));
    const second = monochrome ? first : delta(noiseBits(seed, x, y, 1));
    const third = monochrome ? first : delta(noiseBits(seed, x, y, 2));
    store(pixels, at, clamp(pixels[at]! + first, 0, 255), clamp(pixels[at + 1]! + second, 0, 255), clamp(pixels[at + 2]! + third, 0, 255), coverage);
  };
}

function gradient(effect: Extract<Effect, { kind: "gradient" }>): Writer {
  const { shape, start, end, stops, dither, opacity } = effect;
  [...start, ...end].forEach(v => whole(v, -16384, 32768, "Gradient point out of range"));
  check(shape === "linear" || shape === "radial", "Unknown gradient shape");
  check(start[0] !== end[0] || start[1] !== end[1], "Gradient points must differ");
  check(stops.length >= 2 && stops.length <= 16, "A gradient takes 2 to 16 stops");
  stops.forEach((stop, at) => {
    whole(stop.at, 0, 65536, "Stop position out of range");
    check(at === 0 || stop.at >= stops[at - 1]!.at, "Stops must not decrease");
    check(stop.color.length === 4, "A stop colour has four channels");
    stop.color.forEach(v => whole(v, 0, 255, "Stop colour out of range"));
  });
  whole(opacity, 0, 255, "Opacity out of range");
  const dx = 2 * (end[0] - start[0]), dy = 2 * (end[1] - start[1]), length = dx * dx + dy * dy, radius = root(length * 65536);
  return (pixels, at, x, y, coverage) => {
    const px = 2 * x + 1 - 2 * start[0], py = 2 * y + 1 - 2 * start[1];
    const t = clamp(shape === "linear" ? floorDiv((px * dx + py * dy) * 65536, length) : floorDiv(root((px * px + py * py) * 65536) * 65536, radius), 0, 65536);
    let index = -1;
    while (index + 1 < stops.length && stops[index + 1]!.at <= t) index++;
    const from = stops[Math.max(0, index)]!, to = stops[Math.min(stops.length - 1, index + 1)]!;
    const width = index < 0 || index === stops.length - 1 ? 1 : to.at - from.at;
    const f = index < 0 || index === stops.length - 1 ? 0 : t - from.at;
    const near = from.color[3] * (width - f), far = to.color[3] * f, weight = near + far;
    const threshold = dither ? 2 * BAYER[(y % 8) * 8 + (x % 8)]! + 1 : 64;
    const quantize = (num: number, den: number) => floorDiv(128 * num + threshold * den, 128 * den);
    const channel = (c: number) => (weight === 0 ? 0 : quantize(from.color[c]! * near + to.color[c]! * far, weight));
    const color: Rgba = [channel(0), channel(1), channel(2), quantize(weight, width)];
    const before: Rgba = [pixels[at]!, pixels[at + 1]!, pixels[at + 2]!, pixels[at + 3]!];
    const share = opacity * coverage;
    if (share !== 0) pixels.set(sourceOver(before, color, share / FULL), at);
  };
}

function writer(effect: Effect): Writer {
  switch (effect.kind) {
    case "levels": return tabled(channelTables(effect.channel, levelsTable(effect)));
    case "curves": return tabled(channelTables(effect.channel, curveTable(effect.points)));
    case "hueSaturation": return hueSaturation(effect);
    case "colorBalance": return colorBalance(effect);
    case "threshold": {
      const { level } = effect;
      whole(level, 0, 255, "Threshold out of range");
      return (pixels, at, _x, _y, coverage) => { const v = luma(pixels[at]!, pixels[at + 1]!, pixels[at + 2]!) >= level * 10000 ? 255 : 0; store(pixels, at, v, v, v, coverage); };
    }
    case "posterize": {
      const { levels } = effect;
      whole(levels, 2, 256, "Posterize levels out of range");
      const table = Uint8Array.from({ length: 256 }, (_, x) => roundDiv(roundDiv(x * (levels - 1), 255) * 255, levels - 1));
      return tabled([table, table, table]);
    }
    case "noise": return noise(effect);
    case "gradient": return gradient(effect);
    case "exposure": {
      const { exposure, offset, gamma } = effect;
      whole(exposure, -500, 500, "Exposure out of range");
      whole(offset, -500, 500, "Offset out of range");
      whole(gamma, 10, 999, "Gamma out of range");
      const table = exposureTable(exposure, offset, gamma);
      return tabled([table, table, table]);
    }
    case "vibrance": {
      const { vibrance, saturation } = effect;
      whole(vibrance, -100, 100, "Vibrance out of range");
      whole(saturation, -100, 100, "Saturation out of range");
      return (pixels, at, _x, _y, coverage) => {
        const color = [pixels[at]!, pixels[at + 1]!, pixels[at + 2]!];
        const factor = Math.max(0, 25500 + vibrance * (255 - (Math.max(...color) - Math.min(...color)))) * (100 + saturation);
        const grey = luma(color[0]!, color[1]!, color[2]!);
        const [r, g, b] = color.map((channel) => clamp(roundDiv(grey * 2550000 + (channel * 10000 - grey) * factor, 25500000000), 0, 255));
        store(pixels, at, r!, g!, b!, coverage);
      };
    }
    case "lut": {
      const { size, table, amount } = effect;
      whole(size, 2, MAXIMUM_CUBE_SIZE, "Lookup table out of range");
      whole(amount, 0, 100, "Lookup table out of range");
      check(table.length === size ** 3 * 3, "Lookup table out of range");
      return (pixels, at, _x, _y, coverage) => {
        const color: [number, number, number] = [pixels[at]!, pixels[at + 1]!, pixels[at + 2]!];
        const [r, g, b] = lookupCube({ size, table }, color).map((value, c) => roundDiv(color[c]! * (100 - amount) + value * amount, 100));
        store(pixels, at, r!, g!, b!, coverage);
      };
    }
    default: throw new RangeError("Unknown effect");
  }
}

/** 🖌️ The checked per-pixel law of one effect, for callers that walk pixels themselves. */
export const effectWriter = (effect: Effect): Writer => writer(effect);

function checkWindow(rect: PixelRect, pixels: Uint8Array, coverage?: Uint8Array): number {
  whole(rect.x, 0, MAXIMUM_SIDE - 1, "Window out of range");
  whole(rect.y, 0, MAXIMUM_SIDE - 1, "Window out of range");
  whole(rect.width, 1, MAXIMUM_SIDE - rect.x, "Window out of range");
  whole(rect.height, 1, MAXIMUM_SIDE - rect.y, "Window out of range");
  const count = rect.width * rect.height;
  check(pixels.length === count * 4 && (coverage === undefined || coverage.length === count), "Window samples do not match the rectangle");
  return count;
}

/** 🧵️ One effect over one window, a bounded number of pixels per step. Dropping the job cancels it; the window passed in
 * stays untouched because the job works on its own copy. */
export class EffectJob {
  private readonly write: Writer;
  private readonly pixels: Uint8Array;
  private readonly total: number;
  private at = 0;
  private readonly rect: PixelRect;
  private readonly coverage?: Uint8Array;
  constructor(effect: Effect, rect: PixelRect, pixels: Uint8Array, coverage?: Uint8Array) {
    this.rect = rect;
    this.coverage = coverage;
    this.total = checkWindow(rect, pixels, coverage);
    this.write = writer(effect);
    this.pixels = pixels.slice();
  }
  advance(maximumPixels = TILE_SIDE * TILE_SIDE): Progress {
    const end = Math.min(this.total, this.at + Math.max(1, maximumPixels));
    const { x, y, width } = this.rect;
    for (; this.at < end; this.at++) {
      const coverage = this.coverage === undefined ? 255 : this.coverage[this.at]!;
      if (coverage !== 0) this.write(this.pixels, this.at * 4, x + (this.at % width), y + floorDiv(this.at, width), coverage);
    }
    return { completed: this.at, total: this.total, done: this.at === this.total };
  }
  result(): Uint8Array {
    check(this.at === this.total, "The job is not finished");
    return this.pixels;
  }
}

/** ▶️ Runs an effect on a whole window at once. */
export function applyEffect(effect: Effect, rect: PixelRect, pixels: Uint8Array, coverage?: Uint8Array): Uint8Array {
  const job = new EffectJob(effect, rect, pixels, coverage);
  while (!job.advance().done);
  return job.result();
}

/** 🔲️ The tile-aligned windows that cover `region`, row major. */
export function tileWindows(region: PixelRect): PixelRect[] {
  const windows: PixelRect[] = [];
  for (let y = region.y; y < region.y + region.height; y = (floorDiv(y, TILE_SIDE) + 1) * TILE_SIDE) {
    for (let x = region.x; x < region.x + region.width; x = (floorDiv(x, TILE_SIDE) + 1) * TILE_SIDE) {
      windows.push({ x, y, width: Math.min(region.x + region.width, (floorDiv(x, TILE_SIDE) + 1) * TILE_SIDE) - x, height: Math.min(region.y + region.height, (floorDiv(y, TILE_SIDE) + 1) * TILE_SIDE) - y });
    }
  }
  return windows;
}

type Dab = readonly [number, number];

/** 🖌️ The stamp centres of a stroke in sixteenths of a pixel: one at the first point, then every `max(1 px, size / 8)` along the path. */
export function strokeDabs(stroke: Stroke): Dab[] {
  const { points, size, hardness, strength } = stroke;
  check(points.length >= 1 && points.length <= MAXIMUM_STROKE_POINTS, "A stroke takes 1 to 8192 points");
  points.forEach(point => point.forEach(v => whole(v, -524288, 524287, "Stroke point out of range")));
  whole(size, 16, 16384, "Brush size out of range");
  whole(hardness, 0, 255, "Hardness out of range");
  whole(strength, 0, 255, "Strength out of range");
  const trail = new DabTrail(size), dabs: Dab[] = [];
  for (const point of points) for (const dab of trail.extend(point, MAXIMUM_DABS - dabs.length)) dabs.push(dab);
  return dabs;
}

/** 🐾️ The stamp walk one point at a time, in sixteenths of a pixel: the stamps of a longer stroke start with those of every prefix. */
export class DabTrail {
  private readonly spacing: number;
  private last: Dab | null = null;
  private carry = 0;

  constructor(size: number) {
    this.spacing = Math.max(16, floorDiv(size, 8));
  }

  /** 👣️ The stamps `point` adds, at most `room`. */
  extend(point: Dab, room = Infinity): Dab[] {
    const from = this.last;
    this.last = [point[0], point[1]];
    if (!from) return [this.last];
    const [x0, y0] = from, dx = point[0] - x0, dy = point[1] - y0, length = root(dx * dx + dy * dy), dabs: Dab[] = [];
    let position = this.spacing - this.carry;
    for (; position <= length; position += this.spacing) {
      check(dabs.length < room, "The stroke is too long for its brush size");
      dabs.push([x0 + roundDiv(dx * position, length), y0 + roundDiv(dy * position, length)]);
    }
    this.carry = length - (position - this.spacing);
    return dabs;
  }
}

/** 🔲️ The pixels a stamp can reach on a `width × height` image. */
export function dabBox(dab: Dab, size: number, width: number, height: number): PixelRect | null {
  const half = floorDiv(size + 1, 2);
  const left = Math.max(0, floorDiv(dab[0] - half - 8 + 15, 16)), right = Math.min(width - 1, floorDiv(dab[0] + half - 8, 16));
  const top = Math.max(0, floorDiv(dab[1] - half - 8 + 15, 16)), bottom = Math.min(height - 1, floorDiv(dab[1] + half - 8, 16));
  return left > right || top > bottom ? null : { x: left, y: top, width: right - left + 1, height: bottom - top + 1 };
}

const intersect = (a: PixelRect, b: PixelRect): PixelRect | null => {
  const x = Math.max(a.x, b.x), y = Math.max(a.y, b.y), right = Math.min(a.x + a.width, b.x + b.width), bottom = Math.min(a.y + a.height, b.y + b.height);
  return right > x && bottom > y ? { x, y, width: right - x, height: bottom - y } : null;
};

const union = (a: PixelRect, b: PixelRect): PixelRect => {
  const x = Math.min(a.x, b.x), y = Math.min(a.y, b.y);
  return { x, y, width: Math.max(a.x + a.width, b.x + b.width) - x, height: Math.max(a.y + a.height, b.y + b.height) - y };
};

/** 🔘️ The coverage byte a stamp lays at the centre of pixel `x`, `y`. */
export function dabCoverage(dab: Dab, size: number, hardness: number, x: number, y: number): number {
  const px = 16 * x + 8 - dab[0], py = 16 * y + 8 - dab[1];
  const distance = root((px * px + py * py) * 256), radius = size * 8, core = floorDiv(radius * hardness, 255);
  if (distance > radius) return 0;
  return distance <= core ? 255 : roundDiv(255 * (radius - distance), radius - core);
}

/** 📏️ Every pixel of a `width` by `height` image that the stroke can change. */
export function strokeRegion(stroke: Stroke, width: number, height: number): PixelRect | null {
  let region: PixelRect | null = null;
  for (const dab of strokeDabs(stroke)) {
    const box = dabBox(dab, stroke.size, width, height);
    if (box) region = region ? union(region, box) : box;
  }
  return region;
}

function blendPixel(pixels: Uint8Array, at: number, source: Uint8Array, from: number, weight: number): void {
  if (weight === 0) return;
  const own = pixels[at + 3]! * (FULL - weight), other = source[from + 3]! * weight, total = own + other;
  const alpha = roundDiv(total, FULL);
  for (let c = 0; c < 3; c++) pixels[at + c] = alpha === 0 ? 0 : roundDiv(pixels[at + c]! * own + source[from + c]! * other, total);
  pixels[at + 3] = alpha;
}

/** ⭕️ How far a heal looks for the tone around a pixel: the brush diameter in pixels, from 2 to 64. */
export function healRadius(size: number): number {
  return clamp(floorDiv(size, 16), 2, 64);
}

/** 🔭️ The original pixels a brush job reads to change `rect`: `rect` itself, for a heal grown by [`healRadius`] inside the image. */
export function brushReach(retouch: Retouch, size: number, image: { width: number; height: number }, rect: PixelRect): PixelRect {
  if (retouch.kind !== "heal") return rect;
  const radius = healRadius(size);
  const x = Math.max(0, rect.x - radius), y = Math.max(0, rect.y - radius);
  return { x, y, width: Math.max(0, Math.min(image.width, rect.x + rect.width + radius) - x), height: Math.max(0, Math.min(image.height, rect.y + rect.height + radius) - y) };
}

/** 🩹️ The tone correction of a heal: the alpha weighted mean of destination minus source over the box around a pixel,
 * kept as running column sums over the rows of the box and a prefix sum of them for the current row. */
class Tone {
  private readonly columns: Float64Array;
  private readonly prefix: Float64Array;
  private top: number;
  private bottom: number;
  private row = -1;
  private readonly offset: readonly [number, number];
  private readonly radius: number;
  private readonly reach: PixelRect;
  private readonly context: Uint8Array;
  private readonly image: { width: number; height: number };
  constructor(offset: readonly [number, number], radius: number, reach: PixelRect, context: Uint8Array, image: { width: number; height: number }) {
    this.offset = offset;
    this.radius = radius;
    this.reach = reach;
    this.context = context;
    this.image = image;
    this.columns = new Float64Array(reach.width * 4);
    this.prefix = new Float64Array((reach.width + 1) * 4);
    this.top = this.bottom = reach.y;
  }
  private paired(x: number, y: number): boolean {
    const sx = x + this.offset[0], sy = y + this.offset[1];
    return sx >= 0 && sy >= 0 && sx < this.image.width && sy < this.image.height;
  }
  private add(source: Uint8Array, y: number, sign: number): void {
    for (let column = 0; column < this.reach.width; column++) {
      if (!this.paired(this.reach.x + column, y)) continue;
      const at = ((y - this.reach.y) * this.reach.width + column) * 4;
      const weight = sign * this.context[at + 3]! * source[at + 3]!;
      this.columns[column * 4]! += weight;
      for (let c = 0; c < 3; c++) this.columns[column * 4 + 1 + c]! += weight * (this.context[at + c]! - source[at + c]!);
    }
  }
  private slide(source: Uint8Array, y: number): void {
    const from = Math.max(this.reach.y, y - this.radius), to = Math.min(this.reach.y + this.reach.height, y + this.radius + 1);
    if (from >= this.bottom) {
      this.columns.fill(0);
      this.top = this.bottom = from;
    }
    while (this.bottom < to) this.add(source, this.bottom++, 1);
    while (this.top < from) this.add(source, this.top++, -1);
    for (let at = 0; at < this.reach.width * 4; at++) this.prefix[at + 4] = this.prefix[at]! + this.columns[at]!;
    this.row = y;
  }
  /** 🎨️ The source pixel for `(x, y)` moved to the destination's tone, `null` where the source lies outside the image. */
  heal(source: Uint8Array, x: number, y: number): Uint8Array | null {
    if (!this.paired(x, y)) return null;
    if (this.row !== y) this.slide(source, y);
    const column = x - this.reach.x, left = Math.max(0, column - this.radius) * 4, right = Math.min(this.reach.width, column + this.radius + 1) * 4;
    const weight = this.prefix[right]! - this.prefix[left]!;
    const at = ((y - this.reach.y) * this.reach.width + column) * 4;
    const healed = source.slice(at, at + 4);
    if (weight > 0) for (let c = 0; c < 3; c++) healed[c] = clamp(healed[c]! + roundDiv(this.prefix[right + 1 + c]! - this.prefix[left + 1 + c]!, weight), 0, 255);
    return healed;
  }
}

/** 🖌️ Clone, heal, dodge or burn over one window: first one dab per step into a coverage maximum, then bounded pixel
 * steps. The result depends only on original pixels, so windows and dab order do not matter. `rect` is what the job
 * changes; `pixels` are the original samples of its [`brushReach`] (`rect` itself except for a heal), and a clone or heal
 * also takes `source`, the original samples of [`cloneSource`] of that reach. `selection` covers `rect`. */
export class BrushJob {
  private readonly dabs: Dab[];
  private readonly mask: Uint8Array;
  private readonly pixels: Uint8Array;
  private readonly original: Uint8Array;
  private readonly total: number;
  private readonly tone?: Tone;
  private dab = 0;
  private at = 0;
  private readonly retouch: Exclude<Retouch, { kind: "smudge" }>;
  private readonly stroke: Stroke;
  private readonly image: { width: number; height: number };
  private readonly rect: PixelRect;
  private readonly source?: Uint8Array;
  private readonly selection?: Uint8Array;
  constructor(retouch: Exclude<Retouch, { kind: "smudge" }>, stroke: Stroke, image: { width: number; height: number }, rect: PixelRect, pixels: Uint8Array, source?: Uint8Array, selection?: Uint8Array) {
    this.retouch = retouch;
    this.stroke = stroke;
    this.image = image;
    this.rect = rect;
    this.source = source;
    this.selection = selection;
    let own = pixels;
    if (retouch.kind === "heal") {
      checkWindow(rect, new Uint8Array(Math.max(0, rect.width * rect.height * 4)));
      check(rect.x + rect.width <= image.width && rect.y + rect.height <= image.height, "Window out of range");
      const reach = brushReach(retouch, stroke.size, image, rect);
      checkWindow(reach, pixels);
      own = new Uint8Array(rect.width * rect.height * 4);
      for (let row = 0; row < rect.height; row++) {
        const from = ((rect.y - reach.y + row) * reach.width + rect.x - reach.x) * 4;
        own.set(pixels.subarray(from, from + rect.width * 4), row * rect.width * 4);
      }
      this.tone = new Tone(retouch.offset, healRadius(stroke.size), reach, pixels.slice(), image);
    }
    this.total = checkWindow(rect, own, selection);
    if (retouch.kind === "clone" || retouch.kind === "heal") {
      retouch.offset.forEach(v => whole(v, -MAXIMUM_SIDE, MAXIMUM_SIDE, "Source offset out of range"));
      check(source !== undefined && source.length === pixels.length, "A clone or heal needs its source window");
    } else {
      check(retouch.kind === "dodge" || retouch.kind === "burn", "Unknown brush");
      check(["shadows", "midtones", "highlights", "all"].includes(retouch.range), "Unknown tonal range");
    }
    this.dabs = strokeDabs(stroke);
    this.mask = new Uint8Array(this.total);
    this.original = own;
    this.pixels = own.slice();
  }
  private stamp(dab: Dab): void {
    const box = dabBox(dab, this.stroke.size, this.image.width, this.image.height);
    const area = box && intersect(box, this.rect);
    if (!area) return;
    for (let y = area.y; y < area.y + area.height; y++) {
      for (let x = area.x; x < area.x + area.width; x++) {
        const at = (y - this.rect.y) * this.rect.width + x - this.rect.x;
        this.mask[at] = Math.max(this.mask[at]!, dabCoverage(dab, this.stroke.size, this.stroke.hardness, x, y));
      }
    }
  }
  private paint(at: number, healing?: { tone: Tone; source: Uint8Array }): void {
    const coverage = this.mask[at]!;
    if (coverage === 0) return;
    const selected = this.selection === undefined ? 255 : this.selection[at]!;
    const weight = roundDiv(coverage * this.stroke.strength * selected, 255);
    const index = at * 4;
    if (this.retouch.kind === "clone") {
      const x = this.rect.x + (at % this.rect.width) + this.retouch.offset[0], y = this.rect.y + floorDiv(at, this.rect.width) + this.retouch.offset[1];
      if (x >= 0 && y >= 0 && x < this.image.width && y < this.image.height) blendPixel(this.pixels, index, this.source!, index, weight);
      return;
    }
    if (this.retouch.kind === "heal") {
      const healed = (healing?.tone ?? this.tone!).heal(healing?.source ?? this.source!, this.rect.x + (at % this.rect.width), this.rect.y + floorDiv(at, this.rect.width));
      if (healed) blendPixel(this.pixels, index, healed, 0, weight);
      return;
    }
    const tone = roundDiv(luma(this.pixels[index]!, this.pixels[index + 1]!, this.pixels[index + 2]!), 10000);
    const share = this.retouch.range === "shadows" ? roundDiv((255 - tone) * (255 - tone), 255) : this.retouch.range === "highlights" ? roundDiv(tone * tone, 255) : this.retouch.range === "midtones" ? roundDiv(4 * tone * (255 - tone), 255) : 255;
    for (let c = 0; c < 3; c++) {
      const v = this.pixels[index + c]!;
      this.pixels[index + c] = this.retouch.kind === "dodge" ? v + roundDiv((255 - v) * weight * share, FULL * 255) : v - roundDiv(v * weight * share, FULL * 255);
    }
  }
  /** 👣️ Stamps one further dab of a stroke in flight and repaints from the original pixels what it raised: the samples then
   * equal those of a job over every dab stamped so far, for a job over the whole image. A heal reads only the surroundings
   * of the stamp. `null` when it raised nothing. */
  extend(dab: Dab): PixelRect | null {
    const box = dabBox(dab, this.stroke.size, this.image.width, this.image.height);
    const area = box && intersect(box, this.rect);
    if (!area) return null;
    let healing: { tone: Tone; source: Uint8Array } | undefined;
    if (this.retouch.kind === "heal") {
      const reach = brushReach(this.retouch, this.stroke.size, this.image, area);
      healing = { tone: new Tone(this.retouch.offset, healRadius(this.stroke.size), reach, cut(this.original, this.image.width, reach), this.image), source: cut(this.source!, this.image.width, reach) };
    }
    let left = Infinity, top = Infinity, right = -1, bottom = -1;
    for (let y = area.y; y < area.y + area.height; y++) {
      for (let x = area.x; x < area.x + area.width; x++) {
        const at = (y - this.rect.y) * this.rect.width + x - this.rect.x;
        const coverage = dabCoverage(dab, this.stroke.size, this.stroke.hardness, x, y);
        if (coverage <= this.mask[at]!) continue;
        this.mask[at] = coverage;
        for (let c = at * 4; c < at * 4 + 4; c++) this.pixels[c] = this.original[c]!;
        this.paint(at, healing);
        left = Math.min(left, x); top = Math.min(top, y); right = Math.max(right, x); bottom = Math.max(bottom, y);
      }
    }
    return right < 0 ? null : { x: left, y: top, width: right - left + 1, height: bottom - top + 1 };
  }
  /** ↩️ Forgets the stamps over `rect`, a part of this job's window. */
  forget(rect: PixelRect): void {
    for (let y = rect.y; y < rect.y + rect.height; y++) {
      const from = (y - this.rect.y) * this.rect.width + rect.x - this.rect.x;
      this.mask.fill(0, from, from + rect.width);
      this.pixels.set(this.original.subarray(from * 4, (from + rect.width) * 4), from * 4);
    }
  }
  /** 🪟️ The samples as painted so far. */
  current(): Uint8Array {
    return this.pixels;
  }
  advance(maximumPixels = TILE_SIDE * TILE_SIDE): Progress {
    if (this.dab < this.dabs.length) {
      let spent = 0;
      while (this.dab < this.dabs.length && spent < maximumPixels) {
        const box = dabBox(this.dabs[this.dab]!, this.stroke.size, this.image.width, this.image.height);
        this.stamp(this.dabs[this.dab++]!);
        const area = box && intersect(box, this.rect);
        spent += area ? area.width * area.height : 1;
      }
    } else {
      const end = Math.min(this.total, this.at + Math.max(1, maximumPixels));
      while (this.at < end) this.paint(this.at++);
    }
    return { completed: this.dab + this.at, total: this.dabs.length + this.total, done: this.dab === this.dabs.length && this.at === this.total };
  }
  result(): Uint8Array {
    check(this.dab === this.dabs.length && this.at === this.total, "The job is not finished");
    return this.pixels;
  }
}

/** 📤️ Where a clone or heal reads for `rect`: the moved rectangle, which may leave the image; samples outside it are never used. */
export function cloneSource(rect: PixelRect, offset: readonly [number, number]): PixelRect {
  return { x: rect.x + offset[0], y: rect.y + offset[1], width: rect.width, height: rect.height };
}

/** 🫳️ A smudge is sequential: every dab drags what the previous position held. One dab is one step; its window is read
 * from the current pixels, changed and written back before the next dab is asked for. */
export class SmudgeStroke {
  private readonly dabs: Dab[];
  private readonly stroke: Stroke;
  private readonly image: { width: number; height: number };
  constructor(stroke: Stroke, image: { width: number; height: number }) {
    this.stroke = stroke;
    this.image = image;
    this.dabs = strokeDabs(stroke);
  }
  get steps(): number { return this.dabs.length - 1; }
  /** ➕️ The next stamp of a stroke in flight. */
  follow(dab: Dab): void { this.dabs.push(dab); }
  private offset(step: number): readonly [number, number] {
    return [roundDiv(this.dabs[step + 1]![0], 16) - roundDiv(this.dabs[step]![0], 16), roundDiv(this.dabs[step + 1]![1], 16) - roundDiv(this.dabs[step]![1], 16)];
  }
  /** 🪟️ The pixels step `step` reads and writes, `null` when it changes nothing. */
  window(step: number): PixelRect | null {
    whole(step, 0, this.steps - 1, "Smudge step out of range");
    const box = dabBox(this.dabs[step + 1]!, this.stroke.size, this.image.width, this.image.height);
    const [ox, oy] = this.offset(step);
    if (!box || (ox === 0 && oy === 0)) return null;
    const column = (x: number) => clamp(x - ox, 0, this.image.width - 1), row = (y: number) => clamp(y - oy, 0, this.image.height - 1);
    const left = column(box.x), top = row(box.y);
    return union(box, { x: left, y: top, width: column(box.x + box.width - 1) - left + 1, height: row(box.y + box.height - 1) - top + 1 });
  }
  /** ✍️ Applies step `step` to the pixels of its window. */
  apply(step: number, pixels: Uint8Array, selection?: Uint8Array): void {
    const rect = this.window(step);
    if (!rect) return;
    checkWindow(rect, pixels, selection);
    const before = pixels.slice();
    const dab = this.dabs[step + 1]!, [ox, oy] = this.offset(step);
    const box = dabBox(dab, this.stroke.size, this.image.width, this.image.height)!;
    for (let y = box.y; y < box.y + box.height; y++) {
      for (let x = box.x; x < box.x + box.width; x++) {
        const at = (y - rect.y) * rect.width + x - rect.x;
        const sx = clamp(x - ox, 0, this.image.width - 1), sy = clamp(y - oy, 0, this.image.height - 1);
        const selected = selection === undefined ? 255 : selection[at]!;
        const weight = roundDiv(dabCoverage(dab, this.stroke.size, this.stroke.hardness, x, y) * this.stroke.strength * selected, 255);
        blendPixel(pixels, at * 4, before, ((sy - rect.y) * rect.width + sx - rect.x) * 4, weight);
      }
    }
  }
}

/** 👣️ A retouch stroke in flight over a whole layer, one point at a time, by the released kernels themselves: `pixels`
 * holds what releasing the stroke now would write, and a point costs its own stamps. */
export class LiveRetouch {
  readonly pixels: Uint8Array;
  private readonly brush: Omit<Stroke, "points">;
  private readonly image: { width: number; height: number };
  private readonly original: Uint8Array;
  private readonly selection?: Uint8Array;
  private readonly job?: BrushJob;
  private trail: DabTrail;
  private smudge?: SmudgeStroke;
  private touched: PixelRect | null = null;

  constructor(retouch: Retouch, brush: Omit<Stroke, "points">, image: { width: number; height: number }, original: Uint8Array, selection?: Uint8Array) {
    this.brush = brush;
    this.image = image;
    this.original = original;
    this.selection = selection;
    this.trail = new DabTrail(brush.size);
    if (retouch.kind === "smudge") {
      this.pixels = original.slice();
      return;
    }
    const full = { x: 0, y: 0, width: image.width, height: image.height };
    const source = retouch.kind === "clone" || retouch.kind === "heal" ? moved(original, image, retouch.offset) : undefined;
    this.job = new BrushJob(retouch, { ...brush, points: [[0, 0]] }, image, full, original, source, selection);
    this.pixels = this.job.current();
  }

  /** ✍️ Appends a point in sixteenths of a pixel; answers the rectangle whose pixels may have changed, or `null`. */
  extend(point: readonly [number, number]): PixelRect | null {
    let changed: PixelRect | null = null;
    for (const dab of this.trail.extend(point)) {
      const rect = this.job ? this.job.extend(dab) : this.drag(dab);
      if (rect) changed = changed ? union(changed, rect) : rect;
    }
    if (changed) this.touched = this.touched ? union(this.touched, changed) : changed;
    return changed;
  }

  /** ↩️ Returns every pixel to the original; answers the rectangle that changed back. */
  reset(): PixelRect | null {
    const touched = this.touched;
    this.trail = new DabTrail(this.brush.size);
    this.smudge = undefined;
    this.touched = null;
    if (!touched) return null;
    if (this.job) this.job.forget(touched);
    else paste(this.pixels, this.image.width, touched, cut(this.original, this.image.width, touched));
    return touched;
  }

  private drag(dab: Dab): PixelRect | null {
    if (!this.smudge) {
      this.smudge = new SmudgeStroke({ ...this.brush, points: [[dab[0], dab[1]]] }, this.image);
      return null;
    }
    this.smudge.follow(dab);
    const step = this.smudge.steps - 1, rect = this.smudge.window(step);
    if (!rect) return null;
    const window = cut(this.pixels, this.image.width, rect);
    this.smudge.apply(step, window, this.selection && cut(this.selection, this.image.width, rect, 1));
    paste(this.pixels, this.image.width, rect, window);
    return rect;
  }
}

function cut(samples: Uint8Array, width: number, rect: PixelRect, channels = 4): Uint8Array {
  const out = new Uint8Array(rect.width * rect.height * channels);
  for (let row = 0; row < rect.height; row++) {
    const from = ((rect.y + row) * width + rect.x) * channels;
    out.set(samples.subarray(from, from + rect.width * channels), row * rect.width * channels);
  }
  return out;
}

function paste(samples: Uint8Array, width: number, rect: PixelRect, window: Uint8Array): void {
  for (let row = 0; row < rect.height; row++) samples.set(window.subarray(row * rect.width * 4, (row + 1) * rect.width * 4), ((rect.y + row) * width + rect.x) * 4);
}

/** 📤️ [`cloneSource`] of a whole image: the samples `offset` away from each pixel, zero outside. */
function moved(samples: Uint8Array, image: { width: number; height: number }, offset: readonly [number, number]): Uint8Array {
  const out = new Uint8Array(samples.length), [dx, dy] = offset;
  const left = Math.max(0, -dx), right = Math.min(image.width, image.width - dx);
  if (right <= left) return out;
  for (let y = Math.max(0, -dy); y < Math.min(image.height, image.height - dy); y++) {
    const from = ((y + dy) * image.width + left + dx) * 4;
    out.set(samples.subarray(from, from + (right - left) * 4), (y * image.width + left) * 4);
  }
  return out;
}

/** ✉️ The characters one page of a stroke path holds. */
export const PATH_PAGE_BYTES = 4096;
const PATH_DIGITS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/** 🧵️ `points` in sixteenths of a pixel as text pages: each coordinate the difference to the point before as a source map
 * variable-length quantity. Twin of the Rust `encode_path`. */
export function encodePath(points: readonly (readonly [number, number])[]): string[] {
  let text = "";
  let last: readonly [number, number] = [0, 0];
  for (const point of points) {
    for (let axis = 0; axis < 2; axis++) {
      const difference = point[axis]! - last[axis]!;
      let rest = Math.abs(difference) * 2 + (difference < 0 ? 1 : 0);
      do {
        const digit = rest % 32;
        rest = Math.floor(rest / 32);
        text += PATH_DIGITS[digit + (rest > 0 ? 32 : 0)];
      } while (rest > 0);
    }
    last = point;
  }
  const pages: string[] = [];
  for (let at = 0; at < text.length; at += PATH_PAGE_BYTES) pages.push(text.slice(at, at + PATH_PAGE_BYTES));
  return pages;
}
