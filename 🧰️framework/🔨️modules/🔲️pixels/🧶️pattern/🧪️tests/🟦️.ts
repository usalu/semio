/** 🧪️ Pattern fill against its fixture, against `sharp` (which repeats, magnifies and composites the pattern) and tile by tile
 * through the tile store. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";

import { PatternFill, type PatternPlacement } from "../🟦️.ts";
import { EditJob, EncodeJob, ReadJob, type TiledImageRefV1 } from "../../🧱️tiles/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import commands from "../../../../🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

type Span = { start: number; length: number; coverage: number };
const flat = (width: number, height: number, color: number[]) => {
  const pixels = new Uint8Array(width * height * 4);
  for (let at = 0; at < pixels.length; at += 4) pixels.set(color, at);
  return pixels;
};
const mask = (spans: Span[] | null, pixels: number) => {
  if (!spans) return undefined;
  const coverage = new Uint8Array(pixels);
  for (const span of spans) coverage.fill(span.coverage, span.start, span.start + span.length);
  return coverage;
};
const noise = (width: number, height: number) => {
  let state = 7;
  return { width, height, pixels: Uint8Array.from({ length: width * height * 4 }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24) };
};

test("the operation uses an approved verb, names its texts in both languages and accepts an intent", () => {
  const { verb, record } = schema["x-semio-operation"];
  expect(record.startsWith(commands.$defs.MutationVerbPairV1.oneOf.find(row => row.const.verb === verb)!.const.record)).toBe(true);
  for (const property of Object.values(schema.properties)) expect(Object.keys((property as { "x-semio-ui": { label: object } })["x-semio-ui"].label).sort()).toEqual(["de", "en"]);
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate({ layerId: "layer-1", target: "pixels", pattern: { width: 2, height: 2, root: "0".repeat(64) }, scale: 1, offset: [0, 0], opacity: 1, selection: null, flood: null })).toBe(true);
});

for (const item of fixture.cases)
  test(item.name, () => {
    const pixels = flat(item.width, item.height, item.background);
    new PatternFill({ width: item.pattern.width, height: item.pattern.height, pixels: Uint8Array.from(item.pattern.rgba) }, item as unknown as PatternPlacement).paint(pixels, { x: 0, y: 0, width: item.width, height: item.height }, mask(item.selection, item.width * item.height));
    expect(Array.from({ length: item.height }, (_, y) => Buffer.from(pixels.subarray(y * item.width * 4, (y + 1) * item.width * 4)).toString("hex"))).toEqual(item.rows);
  });

test("the fill matches the pattern sharp repeats and composites", async () => {
  const { width, height, background, scale, offset, opacity } = fixture.tiled, pattern = noise(fixture.tiled.pattern.width, fixture.tiled.pattern.height);
  const raw = (w: number, h: number) => ({ raw: { width: w, height: h, channels: 4 as const } });
  const wide = pattern.width * scale, high = pattern.height * scale;
  const magnified = await sharp(Buffer.from(pattern.pixels), raw(pattern.width, pattern.height)).resize(wide, high, { kernel: "nearest" }).raw().toBuffer();
  const repeated = await sharp(magnified, raw(wide, high)).extend({ right: width + wide, bottom: height + high, extendWith: "repeat" }).raw().toBuffer();
  const phase = (origin: number, period: number) => ((-origin % period) + period) % period;
  const placed = await sharp(repeated, raw(wide * 2 + width, high * 2 + height)).extract({ left: phase(offset[0]!, wide), top: phase(offset[1]!, high), width, height }).raw().toBuffer();
  for (let at = 3; at < placed.length; at += 4) placed[at] = Math.round(placed[at]! * opacity);
  const expected = await sharp(Buffer.from(flat(width, height, background)), raw(width, height)).composite([{ input: placed, ...raw(width, height) }]).raw().toBuffer();
  const pixels = flat(width, height, background);
  new PatternFill(pattern, { scale, offset: offset as [number, number], opacity, target: "pixels" }).paint(pixels, { x: 0, y: 0, width, height });
  let farthest = 0;
  for (let at = 0; at < pixels.length; at++) farthest = Math.max(farthest, Math.abs(pixels[at]! - expected[at]!));
  expect(farthest).toBeLessThanOrEqual(2);
});

test("filling the touched tiles through the tile store equals filling the whole image", () => {
  const item = fixture.tiled, { width, height } = item, area = item.selection;
  const fill = new PatternFill(noise(item.pattern.width, item.pattern.height), item as unknown as PatternPlacement);
  const selected = new Uint8Array(width * height);
  for (let y = area.y; y < area.y + area.height; y++) selected.fill(area.coverage, y * width + area.x, y * width + area.x + area.width);
  const before = flat(width, height, item.background), blobs = new Map<string, Uint8Array>(), encode = new EncodeJob(width, height);
  while (!encode.result) encode.step(before, blobs, 8);
  let base: TiledImageRefV1 = encode.result;
  const read = (rect: { x: number; y: number; width: number; height: number }) => {
    const job = new ReadJob(base, rect), bytes = new Uint8Array(rect.width * rect.height * 4);
    while (!job.progress.done) job.step(bytes, blobs, 8);
    return bytes;
  };
  const tiles = PatternFill.tiles(area, width, height);
  expect(tiles.length).toBe(3 * 2);
  for (const tile of tiles) {
    const window = read(tile);
    const coverage = Uint8Array.from({ length: tile.width * tile.height }, (_, at) => selected[(tile.y + Math.floor(at / tile.width)) * width + tile.x + (at % tile.width)]!);
    if (!fill.paint(window, tile, coverage)) continue;
    const job = new EditJob(base, tile);
    while (!job.result) job.step(window, blobs, 8);
    base = job.result;
  }
  const whole = before.slice();
  fill.paint(whole, { x: 0, y: 0, width, height }, selected);
  expect(read({ x: 0, y: 0, width, height })).toEqual(whole);
});
