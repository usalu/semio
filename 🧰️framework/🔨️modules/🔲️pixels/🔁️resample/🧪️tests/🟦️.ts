/** 🧪️ The resample fixture against `sharp` (libvips) as independent implementation; `RESAMPLE_RECORD=1` rewrites the recorded
 * matrices, offsets and BLAKE3 digests that the Rust tests also assert. */
import { blake3 } from "@noble/hashes/blake3.js";
import Ajv from "ajv";
import { expect, test } from "bun:test";
import sharp from "sharp";

import { bounds, canvasOffset, compose, constrainedSide, dropFloating, ResampleError, ResizeJob, sinCosDegrees, TransformJob, type AnchorV1, type MatrixV1, type ResampleFilterV1, type ResampleRect, type SampleKindV1, type TransformControlsV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";

type Source = { pattern: string; width: number; height: number; seed?: number };
type Fixture = {
  sources: Record<string, Source>;
  compose: { controls: TransformControlsV1; matrix?: number[] }[];
  canvas: { from: [number, number]; to: [number, number]; anchor: AnchorV1; offset?: number[] }[];
  resize: { source: string; width: number; height: number; filter: ResampleFilterV1; digest?: string }[];
  transform: { source: string; controls: TransformControlsV1; filter: ResampleFilterV1; kind: SampleKindV1; selection: number[] | null; rect?: ResampleRect; digest?: string }[];
};
const path = new URL("./🧫️fixtures/🔣️.json", import.meta.url);
const fixture: Fixture = await Bun.file(path).json();
const recording = process.env.RESAMPLE_RECORD === "1";

const picture = ({ pattern, width, height, seed }: Source) => {
  const pixels = new Uint8Array(width * height * 4);
  let state = (seed ?? 0) >>> 0;
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const at = (y * width + x) * 4;
    if (pattern === "noise") {
      for (let c = 0; c < 4; c++) pixels[at + c] = (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24;
      if ((x + y) % 5 === 0) pixels[at + 3] = 0;
    } else if (pattern === "smooth") pixels.set([Math.floor(x * 255 / (width - 1)), Math.floor(y * 255 / (height - 1)), 96, 255], at);
    else pixels.set(x >= width / 4 && x < width * 3 / 4 && y >= height / 4 && y < height * 3 / 4 ? [255, 0, 0, 255] : [0, 255, 0, 0], at);
  }
  return pixels;
};
const boxMask = (width: number, height: number, box: number[]) => Uint8Array.from({ length: width * height }, (_, at) => {
  const x = at % width, y = Math.floor(at / width);
  return x >= box[0]! && x < box[0]! + box[2]! && y >= box[1]! && y < box[1]! + box[3]! ? 255 : 0;
});
const cut = (pixels: Uint8Array, width: number, rect: ResampleRect, channels: number) => {
  const out = new Uint8Array(rect.width * rect.height * channels);
  for (let row = 0; row < rect.height; row++) out.set(pixels.subarray(((rect.y + row) * width + rect.x) * channels, ((rect.y + row) * width + rect.x + rect.width) * channels), row * rect.width * channels);
  return out;
};
const paste = (into: Uint8Array, width: number, origin: ResampleRect, part: ResampleRect, bytes: Uint8Array, channels: number) => {
  for (let row = 0; row < part.height; row++) into.set(bytes.subarray(row * part.width * channels, (row + 1) * part.width * channels), ((part.y - origin.y + row) * width + part.x - origin.x) * channels);
};
const tiles = (rect: ResampleRect, side: number) => {
  const out: ResampleRect[] = [];
  for (let y = rect.y; y < rect.y + rect.height; y += side) for (let x = rect.x; x < rect.x + rect.width; x += side) out.push({ x, y, width: Math.min(side, rect.x + rect.width - x), height: Math.min(side, rect.y + rect.height - y) });
  return out;
};

const resize = (pixels: Uint8Array, from: [number, number], to: [number, number], filter: ResampleFilterV1, window: ResampleRect = { x: 0, y: 0, width: to[0], height: to[1] }, units = Infinity) => {
  const job = new ResizeJob(from, to, filter, window);
  const source = cut(pixels, from[0], job.sourceRect, 4);
  const out = new Uint8Array(window.width * window.height * 4);
  while (!job.step(source, out, units).done);
  return out;
};
const transform = (pixels: Uint8Array, from: [number, number], matrix: MatrixV1, filter: ResampleFilterV1, window: ResampleRect, kind: SampleKindV1 = "pixels", mask?: Uint8Array, units = Infinity) => {
  const channels = kind === "pixels" ? 4 : 1;
  const job = new TransformJob(from, matrix, filter, kind, window);
  const rect = job.sourceRect;
  const source = rect ? cut(pixels, from[0], rect, channels) : new Uint8Array(0);
  const selection = rect && mask ? cut(mask, from[0], rect, 1) : undefined;
  const out = new Uint8Array(window.width * window.height * channels);
  while (!job.step(source, selection, out, units).done);
  return out;
};
const digest = (bytes: Uint8Array) => Buffer.from(blake3(bytes)).toString("hex");
const transformCase = (entry: Fixture["transform"][number]) => {
  const source = fixture.sources[entry.source]!;
  const size: [number, number] = [source.width, source.height];
  const mask = entry.selection ? boxMask(source.width, source.height, entry.selection) : undefined;
  const pixels = entry.kind === "mask" ? mask! : picture(source);
  const matrix = compose(entry.controls);
  const rect = bounds(matrix, source.width, source.height);
  return { size, pixels, matrix, rect, mask: entry.kind === "mask" ? undefined : mask };
};
const worst = (a: Uint8Array, b: Uint8Array, width: number, height: number, border: number) => {
  let max = 0, sum = 0, count = 0;
  for (let y = border; y < height - border; y++) for (let x = border; x < width - border; x++) for (let c = 0; c < 4; c++) {
    const difference = Math.abs(a[(y * width + x) * 4 + c]! - b[(y * width + x) * 4 + c]!);
    max = Math.max(max, difference);
    sum += difference;
    count++;
  }
  return { max, mean: sum / count };
};
const image = (pixels: Uint8Array, width: number, height: number) => sharp(Buffer.from(pixels), { raw: { width, height, channels: 4 }, limitInputPixels: false });
const bytes = async (pipeline: sharp.Sharp) => new Uint8Array(await pipeline.raw().toBuffer());

if (recording) test("records the fixture", async () => {
  for (const entry of fixture.compose) entry.matrix = [...compose(entry.controls)];
  for (const entry of fixture.canvas) entry.offset = canvasOffset(entry.from, entry.to, entry.anchor);
  for (const entry of fixture.resize) {
    const source = fixture.sources[entry.source]!;
    entry.digest = digest(resize(picture(source), [source.width, source.height], [entry.width, entry.height], entry.filter));
  }
  for (const entry of fixture.transform) {
    const { size, pixels, matrix, rect, mask } = transformCase(entry);
    entry.rect = rect;
    entry.digest = digest(transform(pixels, size, matrix, entry.filter, rect, entry.kind, mask));
  }
  await Bun.write(path, JSON.stringify(fixture, null, 2) + "\n");
});

test("fixture requests are admitted by the schema", () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(schema, "resample");
  const admits = (definition: string, value: unknown) => expect(ajv.validate(`resample#/$defs/${definition}`, value)).toBe(true);
  for (const entry of fixture.compose) admits("ControlsV1", entry.controls);
  for (const entry of fixture.resize) expect(ajv.validate("resample", { operation: "resize", width: entry.width, height: entry.height, filter: entry.filter })).toBe(true);
  for (const entry of fixture.canvas) expect(ajv.validate("resample", { operation: "canvas", width: entry.to[0], height: entry.to[1], anchor: entry.anchor })).toBe(true);
  for (const entry of fixture.transform) expect(ajv.validate("resample", { operation: "transform", matrix: [...compose(entry.controls)], filter: entry.filter })).toBe(true);
});

test("deterministic sine and cosine agree with the platform", () => {
  for (let degrees = -720; degrees <= 720; degrees += 0.37) {
    const [s, c] = sinCosDegrees(degrees);
    expect(Math.abs(s - Math.sin(degrees * Math.PI / 180))).toBeLessThan(1e-14);
    expect(Math.abs(c - Math.cos(degrees * Math.PI / 180))).toBeLessThan(1e-14);
  }
  for (const degrees of [-270, -180, -90, 0, 90, 180, 270, 360]) expect(sinCosDegrees(degrees).every(v => Number.isInteger(v))).toBe(true);
});

test("matrices, canvas offsets and digests match the fixture", () => {
  for (const entry of fixture.compose) expect([...compose(entry.controls)]).toEqual(entry.matrix!);
  for (const entry of fixture.canvas) expect(canvasOffset(entry.from, entry.to, entry.anchor)).toEqual(entry.offset as [number, number]);
  for (const entry of fixture.resize) {
    const source = fixture.sources[entry.source]!;
    expect(digest(resize(picture(source), [source.width, source.height], [entry.width, entry.height], entry.filter))).toBe(entry.digest!);
  }
  for (const entry of fixture.transform) {
    const { size, pixels, matrix, rect, mask } = transformCase(entry);
    expect(rect).toEqual(entry.rect!);
    expect(digest(transform(pixels, size, matrix, entry.filter, rect, entry.kind, mask))).toBe(entry.digest!);
  }
  expect(constrainedSide(100, 400, 300)).toBe(75);
  expect(constrainedSide(1, 4000, 3)).toBe(1);
});

test("tiled windows and single-unit steps equal the whole result", () => {
  for (const entry of fixture.resize) {
    const source = fixture.sources[entry.source]!;
    const from: [number, number] = [source.width, source.height], to: [number, number] = [entry.width, entry.height];
    const pixels = picture(source);
    const full = { x: 0, y: 0, width: to[0], height: to[1] };
    const joined = new Uint8Array(to[0] * to[1] * 4);
    for (const tile of tiles(full, 8)) paste(joined, to[0], full, tile, resize(pixels, from, to, entry.filter, tile), 4);
    expect(digest(joined)).toBe(entry.digest!);
    expect(digest(resize(pixels, from, to, entry.filter, full, 1))).toBe(entry.digest!);
  }
  for (const entry of fixture.transform) {
    const { size, pixels, matrix, rect, mask } = transformCase(entry);
    const channels = entry.kind === "pixels" ? 4 : 1;
    const joined = new Uint8Array(rect.width * rect.height * channels);
    for (const tile of tiles(rect, 7)) paste(joined, rect.width, rect, tile, transform(pixels, size, matrix, entry.filter, tile, entry.kind, mask), channels);
    expect(digest(joined)).toBe(entry.digest!);
    expect(digest(transform(pixels, size, matrix, entry.filter, rect, entry.kind, mask, 1))).toBe(entry.digest!);
  }
});

test("progress rises to its total and cancel stops both jobs", () => {
  const source = fixture.sources.noise!;
  const window = { x: 0, y: 0, width: 80, height: 60 };
  const job = new ResizeJob([40, 30], [80, 60], "bicubic", window);
  const out = new Uint8Array(80 * 60 * 4);
  let last = 0;
  for (;;) {
    const progress = job.step(picture(source), out, 500);
    expect(progress.completed).toBeGreaterThan(last);
    expect(progress.completed).toBeLessThanOrEqual(progress.total);
    last = progress.completed;
    if (progress.done) { expect(last).toBe(progress.total); break; }
  }
  const moving = new TransformJob([40, 30], [1, 0, 0, 1, 0.5, 0], "bilinear", "pixels", { x: 0, y: 0, width: 40, height: 30 });
  moving.step(cut(picture(source), 40, moving.sourceRect!, 4), undefined, new Uint8Array(4800), 10);
  expect(moving.progress()).toEqual({ completed: 10, total: 1200, done: false });
  moving.cancel();
  job.cancel();
  expect(() => moving.step(new Uint8Array(0), undefined, new Uint8Array(0), 1)).toThrow(ResampleError);
  expect(() => job.step(new Uint8Array(0), out, 1)).toThrow(ResampleError);
  expect(() => new ResizeJob([6500, 10], [100, 10], "bilinear", { x: 0, y: 0, width: 1, height: 1 })).toThrow("extent");
  expect(() => compose({ ...fixture.compose[0]!.controls, scaleX: 0 })).toThrow("matrix");
});

test("quarter turns, flips and whole-pixel moves are byte exact against sharp", async () => {
  const source = fixture.sources.odd!;
  const { width, height } = source;
  const pixels = picture(source);
  const base = fixture.compose[0]!.controls;
  const still = { ...base, pivotX: width / 2, pivotY: height / 2, rotationDegrees: 0 };
  const cases: [TransformControlsV1, sharp.Sharp][] = [
    [{ ...still, rotationDegrees: 90 }, image(pixels, width, height).rotate(90)],
    [{ ...still, rotationDegrees: 180 }, image(pixels, width, height).rotate(180)],
    [{ ...still, rotationDegrees: 270 }, image(pixels, width, height).rotate(270)],
    [{ ...still, flipHorizontal: true }, image(pixels, width, height).flop()],
    [{ ...still, flipVertical: true }, image(pixels, width, height).flip()],
  ];
  for (const [controls, expected] of cases) for (const filter of ["nearest", "bilinear", "bicubic", "lanczos3"] as const) {
    const matrix = compose(controls);
    expect(transform(pixels, [width, height], matrix, filter, bounds(matrix, width, height))).toEqual(await bytes(expected.clone()));
  }
  for (const entry of fixture.canvas) {
    const noise = picture(fixture.sources.noise!);
    const [x, y] = canvasOffset(entry.from, entry.to, entry.anchor);
    const moved = transform(noise, entry.from, [1, 0, 0, 1, x, y], "bicubic", { x: 0, y: 0, width: entry.to[0], height: entry.to[1] });
    const left = Math.max(0, x), top = Math.max(0, y);
    const inner = await image(noise, entry.from[0], entry.from[1]).extract({ left: Math.max(0, -x), top: Math.max(0, -y), width: Math.min(entry.from[0] + x, entry.to[0]) - left, height: Math.min(entry.from[1] + y, entry.to[1]) - top }).raw().toBuffer({ resolveWithObject: true });
    const padded = image(inner.data, inner.info.width, inner.info.height).extend({ left, top, right: entry.to[0] - left - inner.info.width, bottom: entry.to[1] - top - inner.info.height, background: { r: 0, g: 0, b: 0, alpha: 0 } });
    expect(moved).toEqual(await bytes(padded));
  }
  expect(resize(pixels, [width, height], [width, height], "lanczos3")).toEqual(pixels);
});

const KERNELS = { nearest: "nearest", bilinear: "linear", bicubic: "cubic", lanczos3: "lanczos3" } as const;

test("resize stays within tolerance of sharp", async () => {
  const source = fixture.sources.smooth!;
  const pixels = picture(source);
  const report: string[] = [];
  for (const filter of ["nearest", "bilinear", "bicubic", "lanczos3"] as const) for (const [width, height] of [[80, 60], [97, 71], [20, 15], [13, 9]] as const) {
    const ours = resize(pixels, [40, 30], [width, height], filter);
    const theirs = await bytes(image(pixels, 40, 30).resize(width, height, { fit: "fill", kernel: KERNELS[filter] }));
    const inside = worst(ours, theirs, width, height, 4);
    expect(inside.max).toBeLessThanOrEqual(filter === "nearest" ? 9 : 3);
    expect(inside.mean).toBeLessThanOrEqual(1);
    report.push(`${filter} ${width}x${height} max ${inside.max} mean ${inside.mean.toFixed(2)}`);
  }
  console.log(report.join("\n"));
});

test("free transform stays within tolerance of sharp", async () => {
  const source = fixture.sources.smooth!;
  const pixels = picture(source);
  const report: string[] = [];
  for (const [filter, interpolator] of [["nearest", "nearest"], ["bilinear", "bilinear"], ["bicubic", "bicubic"]] as const) for (const degrees of [30, -71.5]) {
    const composed = compose({ ...fixture.compose[0]!.controls, rotationDegrees: degrees, scaleX: 2, scaleY: 2 });
    const xs = [0, composed[0] * 40, composed[2] * 30, composed[0] * 40 + composed[2] * 30], ys = [0, composed[1] * 40, composed[3] * 30, composed[1] * 40 + composed[3] * 30];
    const left = composed[4] + Math.min(...xs), top = composed[5] + Math.min(...ys);
    const matrix: MatrixV1 = [composed[0], composed[1], composed[2], composed[3], composed[4] - (left - Math.floor(left)), composed[5] - (top - Math.floor(top))];
    const theirs = await image(pixels, 40, 30).affine([[matrix[0], matrix[2]], [matrix[1], matrix[3]]], { interpolator: sharp.interpolators[interpolator], background: { r: 0, g: 0, b: 0, alpha: 0 } }).raw().toBuffer({ resolveWithObject: true });
    const rect = bounds(matrix, 40, 30);
    const ours = transform(pixels, [40, 30], matrix, filter, { ...rect, width: theirs.info.width, height: theirs.info.height });
    let max = 0, sum = 0, count = 0;
    for (let at = 0; at < ours.length; at += 4) if (ours[at + 3] === 255 && theirs.data[at + 3] === 255) for (let c = 0; c < 3; c++) {
      const difference = Math.abs(ours[at + c]! - theirs.data[at + c]!);
      max = Math.max(max, difference);
      sum += difference;
      count++;
    }
    expect(count / 3).toBeGreaterThan(4000);
    expect(max).toBeLessThanOrEqual(filter === "nearest" ? 9 : 5);
    expect(sum / count).toBeLessThanOrEqual(2);
    report.push(`${filter} ${degrees} size ${theirs.info.width}x${theirs.info.height} bounds ${rect.width}x${rect.height} opaque ${count / 3} max ${max} mean ${(sum / count).toFixed(2)}`);
  }
  console.log(report.join("\n"));
});

test("premultiplied filtering leaves no fringe from transparent colour", () => {
  const pixels = picture(fixture.sources.card!);
  const pure = (out: Uint8Array) => {
    let soft = 0;
    for (let at = 0; at < out.length; at += 4) {
      if (out[at + 3] === 0) continue;
      expect([out[at], out[at + 1], out[at + 2]]).toEqual([255, 0, 0]);
      if (out[at + 3]! < 255) soft++;
    }
    expect(soft).toBeGreaterThan(0);
  };
  for (const filter of ["bilinear", "bicubic", "lanczos3"] as const) {
    pure(resize(pixels, [40, 30], [63, 47], filter));
    pure(resize(pixels, [40, 30], [17, 13], filter));
    const matrix = compose({ ...fixture.compose[0]!.controls, rotationDegrees: 17 });
    pure(transform(pixels, [40, 30], matrix, filter, bounds(matrix, 40, 30)));
  }
});

test("a moved selection leaves a hole and lands over the layer like a sharp composite", async () => {
  const under = picture(fixture.sources.smooth!);
  const mask = boxMask(40, 30, [4, 4, 10, 8]);
  const window = { x: 0, y: 0, width: 40, height: 30 };
  const floating = transform(under, [40, 30], [1, 0, 0, 1, 20, 10], "bicubic", window, "pixels", mask);
  const lifted = floating.slice();
  dropFloating(under, mask, floating);
  const hole = under.slice();
  for (let at = 0; at < mask.length; at++) if (mask[at]) hole.fill(0, at * 4, at * 4 + 4);
  const theirs = await bytes(image(hole, 40, 30).composite([{ input: Buffer.from(lifted), raw: { width: 40, height: 30, channels: 4 } }]));
  expect(worst(floating, theirs, 40, 30, 0).max).toBeLessThanOrEqual(1);
  expect(floating[(5 * 40 + 5) * 4 + 3]).toBe(0);
  expect(cut(floating, 40, { x: 24, y: 14, width: 10, height: 8 }, 4)).toEqual(cut(under, 40, { x: 4, y: 4, width: 10, height: 8 }, 4));
});

test("4000x4000 resize and rotation run tile by tile", () => {
  const side = 4000;
  const pixels = new Uint8Array(side * side * 4);
  for (let at = 0; at < pixels.length; at++) pixels[at] = at % 251;
  const timed = (label: string, to: [number, number], run: (tile: ResampleRect) => void) => {
    const started = performance.now();
    let longest = 0;
    for (const tile of tiles({ x: 0, y: 0, width: to[0], height: to[1] }, 128)) {
      const before = performance.now();
      run(tile);
      longest = Math.max(longest, performance.now() - before);
    }
    console.log(`${label}: ${((performance.now() - started) / 1000).toFixed(2)} s, slowest tile ${longest.toFixed(1)} ms`);
  };
  for (const filter of ["bilinear", "bicubic"] as const) timed(`resize 4000 to 2000 ${filter}`, [2000, 2000], tile => void resize(pixels, [side, side], [2000, 2000], filter, tile));
  const matrix = compose({ ...fixture.compose[0]!.controls, pivotX: 2000, pivotY: 2000, rotationDegrees: 30 });
  for (const filter of ["bilinear", "bicubic"] as const) timed(`rotate 30 ${filter}`, [side, side], tile => void transform(pixels, [side, side], matrix, filter, tile));
}, 600_000);
