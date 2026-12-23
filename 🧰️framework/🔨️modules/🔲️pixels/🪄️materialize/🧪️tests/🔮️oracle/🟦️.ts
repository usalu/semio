/** 🔮️ Applies the fixture chain to whole images, independently of the tiled materializer. */
import { blake3 } from "@noble/hashes/blake3.js";
import sharp from "sharp";

import { applyEffect, BrushJob, cloneSource, SmudgeStroke, strokeRegion, type Effect, type Retouch, type Stroke } from "../../../🎛️adjust/🟦️.ts";
import { dropFloating, ResizeJob, TransformJob, type MatrixV1, type ResampleFilterV1 } from "../../../🔁️resample/🟦️.ts";
import { editImage, floodSelection, type PixelImage, type PixelOperation } from "../../../✍️editing/🟦️.ts";
import { EncodeJob } from "../../../🧱️tiles/🟦️.ts";
import { maskCoverage } from "../../../🧩️compositing/🗂️layers/🟦️.ts";
import { PAINT_CHUNK_POINTS } from "../../🧬️schema/🟦️.ts";

type Sized = { width: number; height: number; filter: ResampleFilterV1 };
type Write = { x: number; y: number; width: number; height: number; runs: { start: number; length: number }[]; samples: number[] };
type Gap = { strokePart?: { operation: PixelOperation; original: number }; normaliseMask?: true; maskGradient?: Effect; write?: Write; blank?: { width: number; height: number; pixel: number[] }; long?: Long; unsplit?: { original: number; points: [number, number][] } };
type Long = { count: number; x: number; y: number; span: number };
type Added = { resize?: Sized; transform?: Sized & { matrix: MatrixV1 }; transformSelection?: Sized & { x: number; y: number; matrix: MatrixV1 }; effect?: Effect; retouch?: Retouch; stroke?: Stroke };
type Step = Added & Gap & { operation: PixelOperation; flood?: { x: number; y: number; tolerance: number }; selection?: [number, number, number][]; mask?: boolean };
type Fixture = { base: { width: number; height: number; background: number[]; fills: { x: number; y: number; width: number; height: number; color: number[] }[] }; steps: unknown[]; selected: unknown[]; added: unknown[]; gaps: unknown[] };

const TAGS = ["invert", "grayscale", "clear", "flipHorizontal", "flipVertical", "rotateClockwise", "rotateCounterclockwise", "brightness", "contrast", "saturation", "gamma", "threshold", "posterize", "blur", "sharpen", "resize", "crop", "fill", "stroke", "alphaStroke", "alphaFill"];

const words = (...values: number[]) => {
  const bytes = Buffer.alloc(values.length * 4);
  values.forEach((value, at) => bytes.writeUInt32LE(value, at * 4));
  return bytes;
};
const doubles = (...values: number[]) => {
  const bytes = Buffer.alloc(values.length * 8);
  values.forEach((value, at) => bytes.writeDoubleLE(value + 0, at * 8));
  return bytes;
};
const operationBytes = (operation: PixelOperation): Buffer => {
  const tag = Buffer.from([TAGS.indexOf(operation.kind)]);
  const parts: Uint8Array[] = [tag];
  switch (operation.kind) {
    case "brightness": case "contrast": case "saturation": case "gamma": case "threshold": case "sharpen": parts.push(doubles(operation.value)); break;
    case "blur": parts.push(Buffer.from([operation.value])); break;
    case "posterize": parts.push(Buffer.from([operation.value & 255, operation.value >> 8])); break;
    case "crop": parts.push(words(operation.x, operation.y, operation.width, operation.height)); break;
    case "fill": parts.push(Buffer.from(operation.color)); break;
    case "stroke": parts.push(words(operation.points.length), doubles(...operation.points.flat(), operation.size, operation.opacity, operation.hardness), Buffer.from([...operation.color, operation.erase ? 1 : 0])); break;
    case "alphaStroke": parts.push(words(operation.points.length), doubles(...operation.points.flat(), operation.size, operation.opacity, operation.hardness), Buffer.from([operation.alpha])); break;
    case "alphaFill": parts.push(Buffer.from([operation.alpha]), doubles(operation.opacity)); break;
  }
  return Buffer.concat(parts);
};
const signed = (...values: number[]) => words(...values.map((value) => value >>> 0));
const FILTERS = ["nearest", "bilinear", "bicubic", "lanczos3"];
const CHANNELS = ["rgb", "red", "green", "blue"];
const RANGES = ["shadows", "midtones", "highlights", "all"];
const EFFECTS = ["levels", "curves", "hueSaturation", "colorBalance", "threshold", "posterize", "noise", "gradient"];
const effectBytes = (effect: Effect): Buffer => {
  const parts: Uint8Array[] = [Buffer.from([EFFECTS.indexOf(effect.kind)])];
  switch (effect.kind) {
    case "levels": parts.push(Buffer.from([CHANNELS.indexOf(effect.channel), effect.inputBlack, effect.inputWhite]), words(effect.gamma), Buffer.from([effect.outputBlack, effect.outputWhite])); break;
    case "curves": parts.push(Buffer.from([CHANNELS.indexOf(effect.channel)]), words(effect.points.length), Buffer.from(effect.points.flat())); break;
    case "hueSaturation": parts.push(signed(effect.hue, effect.saturation, effect.lightness)); break;
    case "colorBalance": parts.push(signed(...effect.shadows, ...effect.midtones, ...effect.highlights), Buffer.from([effect.preserveLuminosity ? 1 : 0])); break;
    case "threshold": parts.push(Buffer.from([effect.level])); break;
    case "posterize": parts.push(words(effect.levels)); break;
    case "noise": parts.push(words(effect.seed), Buffer.from([effect.amount, effect.distribution === "gaussian" ? 1 : 0, effect.monochrome ? 1 : 0])); break;
    case "gradient": parts.push(Buffer.from([effect.shape === "radial" ? 1 : 0]), signed(...effect.start, ...effect.end), words(effect.stops.length), ...effect.stops.flatMap((stop) => [words(stop.at), Buffer.from(stop.color)]), Buffer.from([effect.dither ? 1 : 0, effect.opacity])); break;
  }
  return Buffer.concat(parts);
};
const retouchBytes = (retouch: Retouch, stroke: Stroke): Buffer => {
  const kind = retouch.kind === "clone" ? Buffer.concat([Buffer.from([0]), signed(...retouch.offset)]) : retouch.kind === "heal" ? Buffer.concat([Buffer.from([4]), signed(...retouch.offset)]) : retouch.kind === "smudge" ? Buffer.from([1]) : Buffer.from([retouch.kind === "dodge" ? 2 : 3, RANGES.indexOf(retouch.range)]);
  return Buffer.concat([kind, words(stroke.points.length), signed(...stroke.points.flat()), words(stroke.size), Buffer.from([stroke.hardness, stroke.strength])]);
};
const mapBytes = (value: Sized & { matrix: MatrixV1 }) => Buffer.concat([words(value.width, value.height), doubles(...value.matrix), Buffer.from([FILTERS.indexOf(value.filter)])]);
const writeBytes = (write: Write) => Buffer.concat([words(write.x, write.y, write.width, write.height, write.runs.length), ...write.runs.map((run) => words(run.start, run.length)), words(write.samples.length), Buffer.from(write.samples)]);
const actionBytes = (step: Step, original?: Uint8Array): Buffer => {
  if (step.strokePart) return Buffer.concat([Buffer.from([7]), operationBytes(step.strokePart.operation), original!]);
  if (step.normaliseMask) return Buffer.from([8]);
  if (step.maskGradient) return Buffer.concat([Buffer.from([9]), effectBytes(step.maskGradient)]);
  if (step.write) return Buffer.concat([Buffer.from([10]), writeBytes(step.write)]);
  if (step.flood) return Buffer.concat([Buffer.from([1]), words(step.flood.x, step.flood.y), Buffer.from([step.flood.tolerance]), operationBytes(step.operation)]);
  if (step.resize) return Buffer.concat([Buffer.from([2]), words(step.resize.width, step.resize.height), Buffer.from([FILTERS.indexOf(step.resize.filter)])]);
  if (step.transform) return Buffer.concat([Buffer.from([3]), mapBytes(step.transform)]);
  if (step.transformSelection) return Buffer.concat([Buffer.from([4]), signed(step.transformSelection.x, step.transformSelection.y), mapBytes(step.transformSelection)]);
  if (step.effect) return Buffer.concat([Buffer.from([5]), effectBytes(step.effect)]);
  if (step.retouch) return Buffer.concat([Buffer.from([6]), retouchBytes(step.retouch, step.stroke!)]);
  return Buffer.concat([Buffer.from([0]), operationBytes(step.operation)]);
};
const selectionBytes = (step: Step, mask: string | undefined) => {
  if (!step.selection) return Buffer.alloc(0);
  if (mask !== undefined) return Buffer.concat([Buffer.from([2]), Buffer.from(mask, "hex")]);
  return Buffer.concat([Buffer.from([1]), words(step.selection.length), ...step.selection.flatMap(([start, length, coverage]) => [words(start, length), Buffer.from([coverage])])]);
};
const identity = (input: Uint8Array, step: Step, mask?: string, original?: Uint8Array) => {
  const action = actionBytes(step, original);
  return blake3(Buffer.concat([Buffer.from("SMTD", "latin1"), input, blake3(Buffer.concat([action, selectionBytes(step, mask)]))]));
};

const root = (image: PixelImage) => {
  const job = new EncodeJob(image.width, image.height), blobs = new Map<string, Uint8Array>();
  while (!job.result) job.step(image.pixels, blobs, Number.MAX_SAFE_INTEGER);
  return job.result.root;
};

const geometry = async (image: PixelImage, operation: PixelOperation): Promise<Buffer | undefined> => {
  const source = sharp(Buffer.from(image.pixels), { raw: { width: image.width, height: image.height, channels: 4 } });
  if (operation.kind === "rotateClockwise") return source.rotate(90).raw().toBuffer();
  if (operation.kind === "rotateCounterclockwise") return source.rotate(270).raw().toBuffer();
  if (operation.kind === "flipHorizontal") return source.flop().raw().toBuffer();
  if (operation.kind === "flipVertical") return source.flip().raw().toBuffer();
  if (operation.kind === "crop") return source.extract({ left: operation.x, top: operation.y, width: operation.width, height: operation.height }).raw().toBuffer();
  return undefined;
};

const baseImage = ({ base }: Fixture) => {
  const { width, height, background, fills } = base;
  const image: PixelImage = { width, height, pixels: new Uint8Array(width * height * 4) };
  for (const area of [{ x: 0, y: 0, width, height, color: background }, ...fills])
    for (let y = area.y; y < area.y + area.height; y++) for (let x = area.x; x < area.x + area.width; x++) image.pixels.set(area.color, (y * width + x) * 4);
  return image;
};

const coverage = (image: PixelImage, runs: [number, number, number][]) => {
  const dense = new Uint8Array(image.width * image.height);
  for (const [start, length, amount] of runs) dense.fill(amount, start, start + length);
  return dense;
};

/** 🎭️ `sharp` inverts the whole image; a selected invert keeps unselected pixels and takes its pixels where coverage is full. */
const sharpInvert = async (before: PixelImage, after: PixelImage, dense: Uint8Array) => {
  const inverted = await sharp(Buffer.from(before.pixels), { raw: { width: before.width, height: before.height, channels: 4 } }).negate({ alpha: false }).raw().toBuffer();
  for (let at = 0; at < dense.length; at++) {
    if (dense[at] !== 0 && dense[at] !== 255) continue;
    const expected = dense[at] === 255 ? inverted : before.pixels;
    for (let channel = at * 4; channel < at * 4 + 4; channel++) if (after.pixels[channel] !== expected[channel]) throw new Error(`sharp disagrees on a selected invert at byte ${channel}`);
  }
};

/** 📋️ The `width × height` window at `x, y` of one-or-four-channel samples, zero outside them. */
const cut = (samples: Uint8Array, image: PixelImage, x: number, y: number, width: number, height: number, channels = 4) => {
  const out = new Uint8Array(width * height * channels);
  for (let row = Math.max(0, -y); row < Math.min(height, image.height - y); row++) {
    const from = Math.max(0, -x), to = Math.min(width, image.width - x);
    if (to > from) out.set(samples.subarray(((y + row) * image.width + x + from) * channels, ((y + row) * image.width + x + to) * channels), (row * width + from) * channels);
  }
  return out;
};

const transformed = (image: PixelImage, matrix: MatrixV1, filter: ResampleFilterV1, window: { x: number; y: number; width: number; height: number }, dense?: Uint8Array) => {
  const job = new TransformJob([image.width, image.height], matrix, filter, "pixels", window);
  const rect = job.sourceRect;
  const source = rect ? cut(image.pixels, image, rect.x, rect.y, rect.width, rect.height) : new Uint8Array(0);
  const output = new Uint8Array(window.width * window.height * 4);
  job.step(source, dense && rect ? cut(dense, image, rect.x, rect.y, rect.width, rect.height, 1) : undefined, output, Number.MAX_SAFE_INTEGER);
  return output;
};

/** 🧮️ One new action over the whole image, with the whole-image jobs of the adjust and resample modules. */
const added = async (image: PixelImage, step: Step, dense: Uint8Array | undefined): Promise<PixelImage> => {
  const all = { x: 0, y: 0, width: image.width, height: image.height };
  if (step.resize) {
    const { width, height, filter } = step.resize, output = new Uint8Array(width * height * 4);
    new ResizeJob([image.width, image.height], [width, height], filter, { x: 0, y: 0, width, height }).step(image.pixels, output, Number.MAX_SAFE_INTEGER);
    return { width, height, pixels: output };
  }
  if (step.transform) {
    const { width, height, matrix, filter } = step.transform;
    return { width, height, pixels: transformed(image, matrix, filter, { x: 0, y: 0, width, height }) };
  }
  if (step.transformSelection) {
    const { x, y, width, height, matrix, filter } = step.transformSelection;
    const floating = transformed(image, matrix, filter, { x, y, width, height }, dense);
    dropFloating(cut(image.pixels, image, x, y, width, height), cut(dense!, image, x, y, width, height, 1), floating);
    return { width, height, pixels: floating };
  }
  if (step.effect) return { ...image, pixels: applyEffect(step.effect, all, image.pixels, dense) };
  const retouch = step.retouch!, stroke = step.stroke!;
  if (retouch.kind === "smudge") {
    const smudge = new SmudgeStroke(stroke, image), pixels = image.pixels.slice();
    for (let at = 0; at < smudge.steps; at++) {
      const window = smudge.window(at);
      if (!window) continue;
      const part = cut(pixels, image, window.x, window.y, window.width, window.height);
      smudge.apply(at, part, dense && cut(dense, image, window.x, window.y, window.width, window.height, 1));
      for (let row = 0; row < window.height; row++) pixels.set(part.subarray(row * window.width * 4, (row + 1) * window.width * 4), ((window.y + row) * image.width + window.x) * 4);
    }
    return { ...image, pixels };
  }
  if (!strokeRegion(stroke, image.width, image.height)) return image;
  const from = retouch.kind === "clone" || retouch.kind === "heal" ? cloneSource(all, retouch.offset) : undefined;
  const job = new BrushJob(retouch, stroke, image, all, image.pixels, from && cut(image.pixels, image, from.x, from.y, from.width, from.height), dense);
  while (!job.advance().done);
  return { ...image, pixels: job.result() };
};

/** 🎭️ `sharp` repeats the two added steps it can state: a shift by whole pixels and a levels table that inverts. */
const sharpAdded = async (before: PixelImage, step: Step): Promise<Buffer | undefined> => {
  const source = () => sharp(Buffer.from(before.pixels), { raw: { width: before.width, height: before.height, channels: 4 } });
  const [a, b, c, d, x, y] = step.transform?.matrix ?? [];
  if (step.transform && a === 1 && b === 0 && c === 0 && d === 1 && x! >= 0 && y! >= 0) {
    const { width, height } = step.transform;
    const moved = await source().extend({ top: y, left: x, right: Math.max(0, width - before.width - x!), bottom: Math.max(0, height - before.height - y!), background: { r: 0, g: 0, b: 0, alpha: 0 } }).raw().toBuffer({ resolveWithObject: true });
    return sharp(moved.data, { raw: moved.info }).extract({ left: 0, top: 0, width, height }).raw().toBuffer();
  }
  const effect = step.effect;
  if (effect?.kind === "levels" && !step.selection && effect.channel === "rgb" && effect.outputBlack === 255 && effect.outputWhite === 0 && effect.gamma === 100 && effect.inputBlack === 0 && effect.inputWhite === 255) return source().negate({ alpha: false }).raw().toBuffer();
  return undefined;
};

/** 🧶️ The points of a generated stroke: `x` runs `span` pixels back and forth while `y` sinks one pixel every 64 points. */
export const longPoints = ({ count, x, y, span }: Long): [number, number][] => Array.from({ length: count }, (_, at) => [x + (at % (2 * span) <= span ? at % (2 * span) : 2 * span - (at % (2 * span))), y + at / 64]);

const stroked = (step: Step): Step => {
  if (!step.long) return step;
  const points = longPoints(step.long);
  return step.strokePart ? { ...step, strokePart: { ...step.strokePart, operation: { ...step.strokePart.operation, points } as PixelOperation } } : { ...step, operation: { ...step.operation, points } as PixelOperation };
};

const normalised = (image: PixelImage): PixelImage => {
  const pixels = new Uint8Array(image.pixels.length);
  for (let at = 0; at < pixels.length; at += 4) pixels.set([255, 255, 255, maskCoverage(image.pixels[at]!, image.pixels[at + 1]!, image.pixels[at + 2]!, image.pixels[at + 3]!)], at);
  return { ...image, pixels };
};

/** 🥇️ A stroke as raster paints a long or split one: every chunk over the same original, each pixel keeping the painting
 * farthest from it. */
const strongest = async (image: PixelImage, original: PixelImage, operation: PixelOperation, dense: Uint8Array | undefined): Promise<PixelImage> => {
  if (operation.kind !== "stroke" && operation.kind !== "alphaStroke") throw new Error("a brush stroke");
  const pixels = image.pixels.slice();
  const distance = (from: Uint8Array, at: number) => Math.abs(from[at]! - original.pixels[at]!) + Math.abs(from[at + 1]! - original.pixels[at + 1]!) + Math.abs(from[at + 2]! - original.pixels[at + 2]!) + Math.abs(from[at + 3]! - original.pixels[at + 3]!);
  for (let start = 0; start === 0 || start < operation.points.length - 1; start += PAINT_CHUNK_POINTS - 1) {
    const painted = await editImage(original, { ...operation, points: operation.points.slice(start, start + PAINT_CHUNK_POINTS) }, { selection: dense });
    for (let at = 0; at < pixels.length; at += 4) if (distance(painted.pixels, at) > distance(pixels, at)) pixels.set(painted.pixels.subarray(at, at + 4), at);
  }
  return { ...image, pixels };
};

const shaded = (image: PixelImage, effect: Effect, dense: Uint8Array | undefined): PixelImage => {
  const colors = applyEffect(effect, { x: 0, y: 0, width: image.width, height: image.height }, new Uint8Array(image.pixels.length));
  const pixels = image.pixels.slice();
  for (let index = 0; index < image.width * image.height; index++) {
    const at = index * 4;
    const grey = Math.floor((2126 * colors[at]! + 7152 * colors[at + 1]! + 722 * colors[at + 2]! + 5000) / 10000);
    const weight = Math.floor((colors[at + 3]! * (dense ? dense[index]! : 255) + 127) / 255);
    pixels[at + 3] = Math.floor((pixels[at + 3]! * (255 - weight) + grey * weight + 127) / 255);
  }
  return { ...image, pixels };
};

const written = (image: PixelImage, write: Write): PixelImage => {
  const pixels = image.pixels.slice();
  let taken = 0;
  for (const run of write.runs.length ? write.runs : [{ start: 0, length: write.width * write.height }])
    for (let at = run.start; at < run.start + run.length; at++, taken += 4) pixels.set(write.samples.slice(taken, taken + 4), ((write.y + Math.floor(at / write.width)) * image.width + write.x + (at % write.width)) * 4);
  return { ...image, pixels };
};

const raw = (image: PixelImage) => sharp(Buffer.from(image.pixels), { raw: { width: image.width, height: image.height, channels: 4 } });

/** 🎭️ `sharp` repeats what it can of the gap steps: the Rec. 709 coverage within one level, an opaque black to white ramp as
 * an SVG gradient within two, an opaque write as a composite and a blank layer exactly. */
const sharpGap = async (before: PixelImage, step: Step, after: PixelImage) => {
  const fail = (what: string): never => { throw new Error(`sharp disagrees on ${what}`); };
  const { width, height } = after;
  if (step.blank) {
    const [r, g, b, a] = step.blank.pixel as [number, number, number, number];
    const blank = await sharp({ create: { width, height, channels: 4, background: { r, g, b, alpha: a / 255 } } }).raw().toBuffer();
    if (!blank.equals(Buffer.from(after.pixels))) fail("a blank layer");
  }
  if (step.normaliseMask) {
    const luma = await raw(before).removeAlpha().recomb([[0.2126, 0.7152, 0.0722], [0.2126, 0.7152, 0.0722], [0.2126, 0.7152, 0.0722]]).raw().toBuffer();
    for (let index = 0; index < width * height; index++) if (Math.abs(after.pixels[index * 4 + 3]! - Math.round((luma[index * 3]! * before.pixels[index * 4 + 3]!) / 255)) > 1) fail("mask coverage");
  }
  const gradient = step.maskGradient;
  if (gradient?.kind === "gradient" && !step.selection && gradient.shape === "linear" && !gradient.dither && gradient.opacity === 255 && gradient.stops.every((stop) => stop.color[3] === 255)) {
    const [from, to] = [gradient.start, gradient.end];
    const stops = gradient.stops.map((stop) => `<stop offset="${stop.at / 65536}" stop-color="rgb(${stop.color.slice(0, 3).join(",")})"/>`).join("");
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="${from[0]}" y1="${from[1]}" x2="${to[0]}" y2="${to[1]}">${stops}</linearGradient><rect width="100%" height="100%" fill="url(#g)"/></svg>`;
    const ramp = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
    for (let index = 0; index < width * height; index++) if (Math.abs(after.pixels[index * 4 + 3]! - ramp[index * 4]!) > 2) fail("a mask gradient");
  }
  const write = step.write;
  if (write && !write.runs.length && write.samples.every((sample, at) => at % 4 !== 3 || sample === 255)) {
    const patch = { input: Buffer.from(write.samples), raw: { width: write.width, height: write.height, channels: 4 as const }, left: write.x, top: write.y };
    const composed = await raw(before).composite([patch]).raw().toBuffer();
    const rect = { left: write.x, top: write.y, width: write.width, height: write.height };
    const [expected, found] = await Promise.all([composed, Buffer.from(after.pixels)].map((pixels) => sharp(pixels, { raw: { width, height, channels: 4 } }).extract(rect).raw().toBuffer()));
    if (!expected!.equals(found!)) fail("a pixel write");
  }
};

/** 🧱️ One gap step over whole images; `values` holds every earlier image by step index, the base at -1. */
const gap = async (image: PixelImage, step: Step, dense: Uint8Array | undefined, values: Map<number, { image: PixelImage; id: Uint8Array }>): Promise<PixelImage | undefined> => {
  if (step.blank) {
    const { width, height, pixel } = step.blank;
    return { width, height, pixels: new Uint8Array(Array.from({ length: width * height }, () => pixel).flat()) };
  }
  if (step.normaliseMask) return normalised(image);
  if (step.maskGradient) return shaded(image, step.maskGradient, dense);
  if (step.write) return written(image, step.write);
  if (step.strokePart) {
    const original = values.get(step.strokePart.original)!.image;
    return strongest(image, step.strokePart.operation.kind === "alphaStroke" ? normalised(original) : original, step.strokePart.operation, dense);
  }
  if (!step.flood && (step.operation?.kind === "stroke" || step.operation?.kind === "alphaStroke") && step.operation.points.length > PAINT_CHUNK_POINTS) return strongest(image, image, step.operation, dense);
  return undefined;
};

const apply = async (fixture: Fixture, steps: Step[]) => {
  let image = baseImage(fixture);
  let id: Uint8Array = Buffer.from(root(image), "hex");
  const results = [];
  const values = new Map([[-1, { image, id }]]);
  for (const [number, authored] of steps.entries()) {
    const step = stroked(authored);
    const dense = step.selection && coverage(image, step.selection);
    const mask = dense && step.mask ? root({ width: image.width, height: image.height, pixels: new Uint8Array(Buffer.from(Array.from(dense, (amount) => [0, 0, 0, amount]).flat())) }) : undefined;
    id = step.blank ? id : identity(id, step, mask, step.strokePart && values.get(step.strokePart.original)!.id);
    const selection = step.flood ? await floodSelection(image, step.flood.x, step.flood.y, step.flood.tolerance, { selection: dense }) : dense;
    const next = (await gap(image, step, dense, values)) ?? (step.operation ? await editImage(image, step.operation, { selection }) : await added(image, step, dense));
    const oracle = step.operation ? await geometry(image, step.operation) : await sharpAdded(image, step);
    if (oracle && !oracle.equals(Buffer.from(next.pixels))) throw new Error(`sharp disagrees on ${step.operation?.kind ?? Object.keys(step)[0]}`);
    if (dense && step.operation?.kind === "invert") await sharpInvert(image, next, dense);
    await sharpGap(image, step, next);
    if (step.blank) id = Buffer.from(root(next), "hex");
    if (step.unsplit) {
      const operation = (step.strokePart?.operation ?? step.operation) as PixelOperation;
      const whole = await strongest(values.get(step.unsplit.original)!.image, values.get(step.unsplit.original)!.image, { ...operation, points: step.unsplit.points } as PixelOperation, dense);
      if (!Buffer.from(whole.pixels).equals(Buffer.from(next.pixels))) throw new Error(`step ${number}: the parts differ from the unsplit stroke`);
    }
    image = next;
    values.set(number, { image, id });
    results.push({ id: Buffer.from(id).toString("hex"), width: image.width, height: image.height, root: root(image) });
  }
  return results;
};

/** 🧵️ The ids and roots of the plain step chain. */
export const chain = (fixture: Fixture) => apply(fixture, fixture.steps as Step[]);
/** 🎯️ The ids and roots of the chain of selection-limited edits. */
export const selectedChain = (fixture: Fixture) => apply(fixture, fixture.selected as Step[]);
/** 🧰️ The ids and roots of the chain of resize, transform, effect and retouch edits. */
export const addedChain = (fixture: Fixture) => apply(fixture, fixture.added as Step[]);
/** 🧩️ The ids and roots of the chain of split and long strokes, mask edits, pixel writes and blank layers. */
export const gapChain = (fixture: Fixture) => apply(fixture, fixture.gaps as Step[]);
