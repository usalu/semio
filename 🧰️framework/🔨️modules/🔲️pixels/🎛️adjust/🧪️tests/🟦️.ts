/** 🧪️ The adjust fixture against its schema and independent implementations: `sharp` (libvips and librsvg), the
 * floating point formulas written out here, and the pixel editor's own filters. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import sharp from "sharp";

import { PixelEditJob } from "../../✍️editing/🟦️.ts";
import { applyEffect, BrushJob, brushReach, cloneSource, EffectJob, healRadius, noiseBits, SmudgeStroke, strokeDabs, strokeRegion, tileWindows, type Effect, type PixelRect, type Retouch, type Stroke } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const { width, height } = fixture.image;
const bytes = (hex: string) => new Uint8Array(Buffer.from(hex, "hex"));
const image = bytes(fixture.image.pixels);
const selection = bytes(fixture.selection);
const full: PixelRect = { x: 0, y: 0, width, height };
const opaque = Uint8Array.from(image, (v, at) => (at % 4 === 3 ? 255 : v));
const raw = { raw: { width, height, channels: 4 as const } };

const worst = (a: ArrayLike<number>, b: ArrayLike<number>, keep: (at: number) => boolean = () => true) => {
  expect(a.length).toBe(b.length);
  let most = 0;
  for (let at = 0; at < a.length; at++) if (keep(at)) most = Math.max(most, Math.abs(a[at]! - b[at]!));
  return most;
};
const rgb = (at: number) => at % 4 !== 3;
const linear = async (pixels: Uint8Array, a: number[], b: number[]) => new Uint8Array(await sharp(pixels, raw).linear([...a, 1], [...b, 0]).raw().toBuffer());
const map = (pixels: Uint8Array, f: (value: number, channel: number) => number) => Uint8Array.from(pixels, (v, at) => (at % 4 === 3 ? v : Math.round(Math.max(0, Math.min(255, f(v, at % 4))))));
const cut = (pixels: Uint8Array, stride: number, rect: PixelRect) => {
  const part = new Uint8Array(rect.width * rect.height * 4);
  for (let row = 0; row < rect.height; row++) part.set(pixels.subarray(((rect.y + row) * stride + rect.x) * 4, ((rect.y + row) * stride + rect.x + rect.width) * 4), row * rect.width * 4);
  return part;
};
const paste = (pixels: Uint8Array, stride: number, rect: PixelRect, part: Uint8Array) => {
  for (let row = 0; row < rect.height; row++) pixels.set(part.subarray(row * rect.width * 4, (row + 1) * rect.width * 4), ((rect.y + row) * stride + rect.x) * 4);
};
const windows = (step: number): PixelRect[] => {
  const all: PixelRect[] = [];
  for (let y = 0; y < height; y += step) for (let x = 0; x < width; x += step) all.push({ x, y, width: Math.min(step, width - x), height: Math.min(step, height - y) });
  return all;
};
const effect = (name: string) => fixture.effects.find(item => item.name === name)!.effect as unknown as Effect;
const source = (rect: PixelRect, offset: readonly [number, number], pixels: Uint8Array) => {
  const from = cloneSource(rect, offset), part = new Uint8Array(rect.width * rect.height * 4);
  for (let y = 0; y < rect.height; y++) for (let x = 0; x < rect.width; x++) {
    const sx = from.x + x, sy = from.y + y;
    if (sx >= 0 && sy >= 0 && sx < width && sy < height) part.set(pixels.subarray((sy * width + sx) * 4, (sy * width + sx) * 4 + 4), (y * rect.width + x) * 4);
  }
  return part;
};
const paint = (retouch: Retouch, stroke: Stroke, tiles: PixelRect[], pixels = image) => {
  const out = pixels.slice();
  if (retouch.kind === "smudge") {
    const smudge = new SmudgeStroke(stroke, { width, height });
    for (let step = 0; step < smudge.steps; step++) {
      const window = smudge.window(step);
      if (!window) continue;
      const part = cut(out, width, window);
      smudge.apply(step, part);
      paste(out, width, window, part);
    }
    return out;
  }
  for (const rect of tiles) {
    const reach = brushReach(retouch, stroke.size, { width, height }, rect);
    const job = new BrushJob(retouch, stroke, { width, height }, rect, cut(pixels, width, reach), retouch.kind === "clone" || retouch.kind === "heal" ? source(reach, retouch.offset, pixels) : undefined);
    while (!job.advance(31).done);
    paste(out, width, rect, job.result());
  }
  return out;
};

test("every fixture value satisfies the schema and the schema refuses out of range values", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  for (const item of fixture.effects) expect(validate(item.effect)).toBe(true);
  for (const item of fixture.strokes) { expect(validate(item.retouch)).toBe(true); expect(validate(item.stroke)).toBe(true); }
  expect(validate({ kind: "threshold", level: 256 })).toBe(false);
  expect(() => applyEffect({ kind: "threshold", level: 256 }, full, image)).toThrow(RangeError);
});

test("effects reproduce the fixture, keep alpha and are the same window by window", () => {
  for (const item of fixture.effects) {
    const value = item.effect as unknown as Effect;
    expect(Buffer.from(applyEffect(value, full, image)).toString("hex")).toBe(item.expected);
    expect(Buffer.from(applyEffect(value, full, image, selection)).toString("hex")).toBe(item.selected);
    if (value.kind !== "gradient") expect(worst(bytes(item.expected), image, at => at % 4 === 3)).toBe(0);
    for (const step of [1, 5, 8]) {
      const out = new Uint8Array(image.length);
      for (const rect of windows(step)) {
        const job = new EffectJob(value, rect, cut(image, width, rect));
        while (!job.advance(3).done);
        paste(out, width, rect, job.result());
      }
      expect(Buffer.from(out).toString("hex")).toBe(item.expected);
    }
  }
});

test("strokes reproduce the fixture window by window", () => {
  for (const item of fixture.strokes) {
    for (const step of [64, 7, 3]) expect(Buffer.from(paint(item.retouch as Retouch, item.stroke as unknown as Stroke, windows(step))).toString("hex")).toBe(item.expected);
  }
});

test("a job reports bounded progress and leaves its input alone", () => {
  const input = image.slice();
  const job = new EffectJob(effect("posterize"), full, input);
  expect(job.advance(10)).toEqual({ completed: 10, total: width * height, done: false });
  expect(() => job.result()).toThrow();
  expect(input).toEqual(image);
});

test("levels without gamma and straight curves match sharp linear within 1", async () => {
  const a = 255 / 210;
  expect(worst(applyEffect(effect("levels linear"), full, image), await linear(image, [a, a, a], [-20 * a, -20 * a, -20 * a]))).toBeLessThanOrEqual(1);
  const slope = 215 / 255;
  expect(worst(applyEffect(effect("curves line"), full, image), await linear(image, [slope, slope, slope], [20, 20, 20]))).toBeLessThanOrEqual(1);
});

test("levels with gamma match the floating point formula within 1 for every input", () => {
  const ramp = Uint8Array.from({ length: 1024 }, (_, at) => (at % 4 === 3 ? 255 : at >> 2));
  for (const gamma of [10, 45, 99, 101, 220, 999]) {
    const out = applyEffect({ kind: "levels", channel: "rgb", inputBlack: 10, inputWhite: 240, gamma, outputBlack: 5, outputWhite: 250 }, { x: 0, y: 0, width: 256, height: 1 }, ramp);
    expect(worst(out, map(ramp, v => 5 + 245 * Math.pow(Math.max(0, Math.min(1, (v - 10) / 230)), 100 / gamma)))).toBeLessThanOrEqual(1);
  }
});

test("curves match a floating point monotone cubic within 1", () => {
  const points = [[16, 10], [100, 240], [180, 30], [240, 250]] as const;
  const d = points.slice(1).map((p, i) => (p[1] - points[i]![1]) / (p[0] - points[i]![0]));
  const m = points.map((_, i) => (i === 0 ? d[0]! : i === points.length - 1 ? d[i - 1]! : d[i - 1]! * d[i]! > 0 ? (2 * d[i - 1]! * d[i]!) / (d[i - 1]! + d[i]!) : 0));
  const at = (x: number) => {
    if (x <= points[0][0]) return points[0][1];
    const i = points.findIndex(p => x <= p[0]) - 1;
    if (i < 0) return points[points.length - 1]![1];
    const h = points[i + 1]![0] - points[i]![0], t = (x - points[i]![0]) / h;
    return points[i]![1] * (2 * t ** 3 - 3 * t ** 2 + 1) + h * m[i]! * (t ** 3 - 2 * t ** 2 + t) + points[i + 1]![1] * (3 * t ** 2 - 2 * t ** 3) + h * m[i + 1]! * (t ** 3 - t ** 2);
  };
  expect(worst(applyEffect(effect("curves blue peak"), full, image), map(image, (v, c) => (c === 2 ? at(v) : v)))).toBeLessThanOrEqual(1);
});

test("a third of a turn of hue is the channel permutation of sharp recomb", async () => {
  const turned = new Uint8Array(await sharp(opaque, raw).removeAlpha().recomb([[0, 0, 1], [1, 0, 0], [0, 1, 0]]).raw().toBuffer());
  const ours = applyEffect(effect("hue rotation"), full, opaque).filter((_, at) => at % 4 !== 3);
  expect(worst(ours, turned)).toBe(0);
});

test("lightness matches sharp linear and hue with saturation the floating point HSL within 1", async () => {
  const up = applyEffect({ kind: "hueSaturation", hue: 0, saturation: 0, lightness: 40 }, full, image);
  expect(worst(up, await linear(image, [0.6, 0.6, 0.6], [102, 102, 102]))).toBeLessThanOrEqual(1);
  const down = applyEffect({ kind: "hueSaturation", hue: 0, saturation: 0, lightness: -40 }, full, image);
  expect(worst(down, await linear(image, [0.6, 0.6, 0.6], [0, 0, 0]))).toBeLessThanOrEqual(1);
  expect(applyEffect({ kind: "hueSaturation", hue: 0, saturation: 0, lightness: 0 }, full, image)).toEqual(image);
  const expected = image.slice();
  for (let at = 0; at < image.length; at += 4) {
    const [r, g, b] = [image[at]! / 255, image[at + 1]! / 255, image[at + 2]! / 255];
    const max = Math.max(r, g, b), min = Math.min(r, g, b), c = max - min, l = (max + min) / 2;
    let h = c === 0 ? 0 : max === r ? (g - b) / c : max === g ? 2 + (b - r) / c : 4 + (r - g) / c;
    h = (((h * 60 - 47) % 360) + 360) % 360;
    const chroma = c === 0 ? 0 : Math.min(c * 1.35, 1 - Math.abs(2 * l - 1));
    const channel = (n: number) => {
      const k = (n + h / 30) % 12;
      return (l - (chroma / 2) * Math.max(-1, Math.min(k - 3, 9 - k, 1))) * 255 * 0.8;
    };
    expected.set([channel(0), channel(8), channel(4)].map(Math.round), at);
  }
  expect(worst(applyEffect(effect("hue saturation lightness"), full, image), expected, rgb)).toBeLessThanOrEqual(1);
});

test("colour balance is linear per tonal half and matches sharp linear there within 1", async () => {
  const dark = Uint8Array.from(image, (v, at) => (at % 4 === 3 ? v : v >> 1));
  const bright = Uint8Array.from(image, (v, at) => (at % 4 === 3 ? v : 128 + (v >> 1)));
  const zero = [0, 0, 0] as const, amounts = [40, -30, 20] as const;
  const balance = (shadows: readonly [number, number, number], midtones: readonly [number, number, number], highlights: readonly [number, number, number]): Effect => ({ kind: "colorBalance", shadows, midtones, highlights, preserveLuminosity: false });
  expect(worst(applyEffect(balance(amounts, zero, zero), full, dark), await linear(dark, amounts.map(s => 1 - (2 * s) / 255), [...amounts]))).toBeLessThanOrEqual(1);
  expect(worst(applyEffect(balance(zero, amounts, zero), full, dark), await linear(dark, amounts.map(m => 1 + (2 * m) / 255), [0, 0, 0]))).toBeLessThanOrEqual(1);
  expect(worst(applyEffect(balance(zero, zero, amounts), full, bright), await linear(bright, amounts.map(h => 1 + (2 * h) / 255), amounts.map(h => -h)))).toBeLessThanOrEqual(1);
});

test("threshold matches sharp exactly on greys and the pixel editor on colours", async () => {
  const grey = Uint8Array.from({ length: 1024 }, (_, at) => (at % 4 === 3 ? 255 : at >> 2));
  const row = { x: 0, y: 0, width: 256, height: 1 };
  for (const level of [1, 77, 128, 255]) {
    const theirs = new Uint8Array(await sharp(grey, { raw: { width: 256, height: 1, channels: 4 } }).removeAlpha().threshold(level, { greyscale: false }).raw().toBuffer());
    expect(worst(applyEffect({ kind: "threshold", level }, row, grey).filter((_, at) => at % 4 !== 3), theirs)).toBe(0);
    const job = new PixelEditJob({ width, height, pixels: image }, { kind: "threshold", value: level });
    while (!job.advance(4096).done);
    const ours = applyEffect({ kind: "threshold", level }, full, image);
    const editor = job.result().pixels;
    let differences = 0;
    for (let at = 0; at < image.length; at += 4) if (ours[at] !== editor[at] && 2126 * image[at]! + 7152 * image[at + 1]! + 722 * image[at + 2]! !== level * 10000) differences++;
    expect(differences).toBe(0);
  }
});

test("posterize gives the pixel editor's bytes for every level count", () => {
  const ramp = Uint8Array.from({ length: 1024 }, (_, at) => (at % 4 === 3 ? 255 : at >> 2));
  for (let levels = 2; levels <= 256; levels++) {
    const job = new PixelEditJob({ width: 256, height: 1, pixels: ramp }, { kind: "posterize", value: levels });
    while (!job.advance(256).done);
    expect(applyEffect({ kind: "posterize", levels }, { x: 0, y: 0, width: 256, height: 1 }, ramp)).toEqual(job.result().pixels);
  }
});

test("noise is the stated hash of seed and position and centres on the input", async () => {
  const mix = (h: bigint) => {
    const word = 0xffffffffn;
    h = ((h ^ (h >> 16n)) * 0x7feb352dn) & word;
    h = ((h ^ (h >> 15n)) * 0x846ca68bn) & word;
    return h ^ (h >> 16n);
  };
  for (const [seed, x, y, channel] of [[0, 0, 0, 0], [3000000001, 16383, 5, 2], [4294967295, 12, 16000, 1]] as const) {
    const expected = mix(mix(mix((BigInt(seed) ^ (BigInt(x) * 0x9e3779b1n)) & 0xffffffffn) ^ ((BigInt(y) * 0x85ebca77n) & 0xffffffffn)) ^ ((BigInt(channel) * 0xc2b2ae3dn) & 0xffffffffn));
    expect(noiseBits(seed, x, y, channel)).toBe(Number(expected));
  }
  const side = 256, flat = Uint8Array.from({ length: side * side * 4 }, (_, at) => (at % 4 === 3 ? 255 : 128));
  for (const distribution of ["uniform", "gaussian"] as const) {
    const out = applyEffect({ kind: "noise", seed: 11, amount: 20, distribution, monochrome: false }, { x: 0, y: 0, width: side, height: side }, flat);
    const stats = await sharp(out, { raw: { width: side, height: side, channels: 4 } }).stats();
    for (const channel of stats.channels.slice(0, 3)) {
      expect(Math.abs(channel.mean - 128)).toBeLessThan(0.5);
      expect(Math.abs(channel.stdev - (distribution === "uniform" ? Math.sqrt((41 * 41 - 1) / 12) : 20))).toBeLessThan(0.5);
    }
  }
});

test("linear and radial gradients match the librsvg rendering within 2", async () => {
  const w = 96, h = 64, area = { x: 0, y: 0, width: w, height: h };
  const stops = [{ at: 0, color: [255, 0, 0, 255] }, { at: 32768, color: [0, 255, 0, 255] }, { at: 65536, color: [0, 0, 255, 255] }] as const;
  const marks = `<stop offset="0" stop-color="#f00"/><stop offset="0.5" stop-color="#0f0"/><stop offset="1" stop-color="#00f"/>`;
  for (const [shape, paint] of [["linear", `<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="8" y1="4" x2="88" y2="40">${marks}</linearGradient>`], ["radial", `<radialGradient id="g" gradientUnits="userSpaceOnUse" cx="8" cy="4" r="${Math.hypot(80, 36)}">${marks}</radialGradient>`]] as const) {
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><defs>${paint}</defs><rect width="${w}" height="${h}" fill="url(#g)"/></svg>`;
    const theirs = new Uint8Array(await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer());
    const ours = applyEffect({ kind: "gradient", shape, start: [8, 4], end: [88, 40], stops, dither: false, opacity: 255 }, area, new Uint8Array(w * h * 4));
    expect(worst(ours, theirs)).toBeLessThanOrEqual(2);
  }
});

test("dithering keeps the mean of every 8 by 8 block at the undithered value", () => {
  const w = 512, h = 8, area = { x: 0, y: 0, width: w, height: h };
  const gradient = (dither: boolean): Effect => ({ kind: "gradient", shape: "linear", start: [0, 0], end: [512, 0], stops: [{ at: 0, color: [100, 100, 100, 255] }, { at: 65536, color: [104, 104, 104, 255] }], dither, opacity: 255 });
  const dithered = applyEffect(gradient(true), area, new Uint8Array(w * h * 4));
  const plain = applyEffect(gradient(false), area, new Uint8Array(w * h * 4));
  for (let left = 0; left < w; left += 8) {
    let sum = 0;
    for (let y = 0; y < h; y++) for (let x = left; x < left + 8; x++) sum += dithered[(y * w + x) * 4]!;
    expect(Math.abs(sum / 64 - (100 + (4 * (left + 4)) / 512))).toBeLessThanOrEqual(0.05);
  }
  expect(dithered).not.toEqual(plain);
});

test("gradients interpolate premultiplied colour", () => {
  const out = applyEffect({ kind: "gradient", shape: "linear", start: [0, 0], end: [2, 0], stops: [{ at: 0, color: [255, 0, 0, 255] }, { at: 65536, color: [0, 255, 0, 0] }], dither: false, opacity: 255 }, { x: 0, y: 0, width: 2, height: 1 }, new Uint8Array(8));
  expect([...out]).toEqual([255, 0, 0, 191, 255, 0, 0, 64]);
});

const cover: Stroke = { points: [[0, 0], [width * 16, height * 16]], size: 16384, hardness: 255, strength: 255 };

test("a covering clone is sharp extract and composite", async () => {
  const region = await sharp(opaque, raw).extract({ left: 6, top: 0, width: width - 6, height: height - 3 }).raw().toBuffer();
  const moved = await sharp(opaque, raw).composite([{ input: region, raw: { width: width - 6, height: height - 3, channels: 4 }, left: 0, top: 3 }]).raw().toBuffer();
  expect(worst(paint({ kind: "clone", offset: [6, -3] }, cover, [full], opaque), moved)).toBe(0);
});

const half = 48, tall = 40, pair = { width: half * 2, height: tall }, whole: PixelRect = { x: 0, y: 0, ...pair }, sharpPair = { raw: { ...pair, channels: 4 as const } };
const texture = Uint8Array.from({ length: half * tall * 4 }, (_, at) => (at % 4 === 3 ? 255 : 60 + (Math.imul((at >> 2) + 1, 0x9e3779b1 + 2 * (at % 4)) >>> 25)));
const beside = async (right: Buffer) => new Uint8Array(await sharp({ create: { width: pair.width, height: pair.height, channels: 4, background: "#000" } })
  .composite([{ input: Buffer.from(texture), raw: { width: half, height: tall, channels: 4 }, left: 0, top: 0 }, { input: right, raw: { width: half, height: tall, channels: 4 }, left: half, top: 0 }]).raw().toBuffer());
const sweep: Stroke = { points: Array.from({ length: 21 }, (_, row) => [(row % 2 === 0 ? half : pair.width) * 16, row * 32] as const), size: 96, hardness: 255, strength: 255 };
const heal = (pixels: Uint8Array, stroke: Stroke) => {
  const retouch = { kind: "heal", offset: [-half, 0] } as const, from = new Uint8Array(pixels.length);
  for (let y = 0; y < tall; y++) from.set(pixels.subarray(y * pair.width * 4, (y * pair.width + half) * 4), (y * pair.width + half) * 4);
  const job = new BrushJob(retouch, stroke, pair, whole, pixels, from);
  while (!job.advance(97).done);
  return job.result();
};

test("a heal between areas that differ by a constant leaves the destination exactly", async () => {
  const lifted = await sharp(texture, { raw: { width: half, height: tall, channels: 4 } }).linear([1, 1, 1, 1], [40, -20, 7, 0]).raw().toBuffer();
  const both = await beside(lifted);
  for (const stroke of [sweep, { ...sweep, hardness: 40, strength: 131 }]) expect(worst(heal(both, stroke), both)).toBe(0);
});

test("a heal onto a flat area lays the source texture around the flat colour, as sharp convolve computes it", async () => {
  const flat = [120, 140, 100] as const, radius = healRadius(sweep.size), side = 2 * radius + 1;
  const both = await beside(await sharp({ create: { width: half, height: tall, channels: 4, background: { r: flat[0], g: flat[1], b: flat[2], alpha: 1 } } }).raw().toBuffer());
  const healed = heal(both, sweep);
  const mean = await sharp(texture, { raw: { width: half, height: tall, channels: 4 } }).removeAlpha().convolve({ width: side, height: side, kernel: new Array(side * side).fill(1), scale: side * side }).raw().toBuffer();
  const inner = { x: half + radius, y: radius, width: half - 2 * radius, height: tall - 2 * radius };
  const ours = cut(healed, pair.width, inner);
  const expected = Uint8Array.from(ours, (_, at) => {
    const x = radius + ((at >> 2) % inner.width), y = radius + Math.floor((at >> 2) / inner.width), c = at % 4, own = (y * half + x) * 4 + c;
    return c === 3 ? 255 : texture[own]! - mean[(y * half + x) * 3 + c]! + flat[c]!;
  });
  expect(worst(ours, expected)).toBeLessThanOrEqual(1);
  const stats = await sharp(ours, { raw: { width: inner.width, height: inner.height, channels: 4 } }).stats();
  const theirs = await sharp(cut(texture, half, { ...inner, x: radius }), { raw: { width: inner.width, height: inner.height, channels: 4 } }).stats();
  for (let c = 0; c < 3; c++) {
    expect(Math.abs(stats.channels[c]!.mean - flat[c]!)).toBeLessThan(4);
    expect(Math.abs(stats.channels[c]!.stdev - theirs.channels[c]!.stdev)).toBeLessThan(4);
  }
  expect(worst(cut(healed, pair.width, { x: 0, y: 0, width: half, height: tall }), texture)).toBe(0);
});

test("a heal ignores the colour of transparent pixels when it matches the tone", () => {
  const holes = Uint8Array.from({ length: pair.width * tall * 4 }, (_, at) => ((at >> 2) % pair.width < half ? (at % 4 === 3 ? 255 : 90) : (at >> 2) % 3 === 0 ? (at % 4 === 3 ? 0 : 255) : at % 4 === 3 ? 255 : 150));
  const healed = heal(holes, sweep);
  for (let at = 0; at < healed.length; at += 4) if (holes[at + 3] === 255) expect(healed[at]).toBe(holes[at]!);
});

test("a heal stays inside the selection and restoring its region undoes it", () => {
  const item = fixture.strokes.find(entry => entry.name === fixture.heal.stroke)!;
  const retouch = item.retouch as unknown as Retouch & { kind: "heal" }, stroke = item.stroke as unknown as Stroke;
  const [x, y, w, h] = fixture.heal.region as [number, number, number, number];
  const region = strokeRegion(stroke, width, height)!;
  expect(region).toEqual({ x, y, width: w, height: h });
  expect(Buffer.from(cut(image, width, region)).toString("hex")).toBe(fixture.heal.previous);
  const undone = bytes(item.expected);
  paste(undone, width, region, bytes(fixture.heal.previous));
  expect(undone).toEqual(image);
  const job = new BrushJob(retouch, stroke, { width, height }, full, image, source(full, retouch.offset, image), selection);
  while (!job.advance(1).done);
  expect(Buffer.from(job.result()).toString("hex")).toBe(fixture.heal.selected);
  for (let at = 0; at < selection.length; at++) if (selection[at] === 0) expect(job.result().subarray(at * 4, at * 4 + 4)).toEqual(image.subarray(at * 4, at * 4 + 4));
  expect(brushReach(retouch, stroke.size, { width, height }, { x: 8, y: 8, width: 4, height: 4 })).toEqual({ x: 2, y: 2, width: 16, height: 14 });
});

test("covering dodge and burn over the whole range are sharp composites of white and black within 1", async () => {
  for (const [kind, value] of [["dodge", 255], ["burn", 0]] as const) {
    const veil = Uint8Array.from({ length: image.length }, (_, at) => (at % 4 === 3 ? 100 : value));
    const theirs = await sharp(opaque, raw).composite([{ input: Buffer.from(veil), ...raw }]).raw().toBuffer();
    expect(worst(paint({ kind, range: "all" }, { ...cover, strength: 100 }, [full], opaque), theirs)).toBeLessThanOrEqual(1);
  }
});

test("the first covering smudge step is a sharp shift with copied edges", async () => {
  const stroke: Stroke = { points: [[0, 0], [2048, 0]], size: 16384, hardness: 255, strength: 255 };
  expect(strokeDabs(stroke)).toEqual([[0, 0], [2048, 0]]);
  const grown = await sharp(opaque, raw).extend({ left: 128, extendWith: "copy" }).raw().toBuffer();
  const theirs = await sharp(grown, { raw: { width: width + 128, height, channels: 4 } }).extract({ left: 0, top: 0, width, height }).raw().toBuffer();
  expect(worst(paint({ kind: "smudge" }, stroke, [], opaque), theirs)).toBe(0);
});

test("a smudge near an edge reads only inside its window", () => {
  const stroke: Stroke = { points: [[400, 40], [-200, 40], [30, -100]], size: 16, hardness: 255, strength: 255 };
  const flat = Uint8Array.from({ length: width * height * 4 }, () => 90);
  expect(paint({ kind: "smudge" }, stroke, [], flat)).toEqual(flat);
  expect(paint({ kind: "smudge" }, { ...stroke, strength: 0 }, [])).toEqual(image);
});

test("a hard dab agrees with an SVG circle wherever that is fully inside or outside", async () => {
  const side = 64;
  const theirs = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${side}" height="${side}"><circle cx="30.5" cy="33" r="20" fill="#000"/></svg>`)).ensureAlpha().raw().toBuffer();
  const white = Uint8Array.from({ length: side * side * 4 }, () => 255);
  const job = new BrushJob({ kind: "burn", range: "all" }, { points: [[488, 528]], size: 640, hardness: 255, strength: 255 }, { width: side, height: side }, { x: 0, y: 0, width: side, height: side }, white);
  while (!job.advance().done);
  const ours = job.result();
  for (let at = 0; at < side * side; at++) {
    if (theirs[at * 4 + 3] === 255) expect(ours[at * 4]).toBe(0);
    if (theirs[at * 4 + 3] === 0) expect(ours[at * 4]).toBe(255);
  }
});

test("a 4000 by 4000 image runs every effect window by window", () => {
  const rects = tileWindows({ x: 0, y: 0, width: 4000, height: 4000 });
  const tile = Uint8Array.from({ length: 128 * 128 * 4 }, (_, at) => (Math.imul(at, 0x9e3779b1) >>> 24));
  const times: string[] = [];
  for (const item of fixture.effects) {
    const started = performance.now();
    let pixels = 0;
    for (const rect of rects) pixels += applyEffect(item.effect as unknown as Effect, rect, tile.subarray(0, rect.width * rect.height * 4)).length / 4;
    expect(pixels).toBe(16_000_000);
    times.push(`${item.name}: ${Math.round(performance.now() - started)} ms`);
  }
  console.log(`4000x4000, ${rects.length} windows\n${times.join("\n")}`);
}, 300_000);
