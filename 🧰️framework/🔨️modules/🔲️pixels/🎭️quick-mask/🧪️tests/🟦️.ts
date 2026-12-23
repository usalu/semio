/** 🧪️ Quick mask against its fixture, against `sharp` (which draws the stroke from SVG and blends it) and tile by tile
 * through the tile store; `ajv` checks the schema and the approved verb. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";

import { coveragePlane, paintQuickMask, planeSelection, quickMaskOverlay, quickMaskTiles, type QuickMaskStroke } from "../🟦️.ts";
import { applyStroke } from "../../✍️editing/🟦️.ts";
import { EditJob, EncodeJob, ReadJob, type TiledImageRefV1 } from "../../🧱️tiles/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import commands from "../../../../🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const brush = (stroke: { value: number; size: number; opacity: number; hardness: number; points: number[][] }): QuickMaskStroke => ({ points: stroke.points as [number, number][], size: stroke.size, opacity: stroke.opacity, hardness: stroke.hardness, alpha: stroke.value });
const painted = (plane: Uint8Array, width: number, height: number, stroke: QuickMaskStroke) => {
  const out = plane.slice();
  paintQuickMask(out, { x: 0, y: 0, width, height }, width, height, stroke);
  return out;
};

test("the operation uses an approved verb and names its texts in English and German", () => {
  const { verb, record } = schema["x-semio-operation"];
  expect(commands.$defs.MutationVerbPairV1.oneOf.map(row => row.const.verb)).toContain(verb);
  expect(record.startsWith(commands.$defs.MutationVerbPairV1.oneOf.find(row => row.const.verb === verb)!.const.record)).toBe(true);
  for (const property of Object.values(schema.properties)) expect(Object.keys((property as { "x-semio-ui": { label: object } })["x-semio-ui"].label).sort()).toEqual(["de", "en"]);
});

for (const item of fixture.cases)
  test(item.name, () => {
    const { width, height } = item.stroke, rect = { x: 0, y: 0, width, height };
    const validate = new Ajv({ strict: false }).compile(schema);
    expect(validate(item.stroke)).toBe(true);
    const plane = painted(coveragePlane(item.before, width, rect), width, height, brush(item.stroke));
    expect(Array.from({ length: height }, (_, y) => Buffer.from(plane.subarray(y * width, (y + 1) * width)).toString("hex"))).toEqual(item.plane);
    expect(planeSelection(plane)).toEqual(item.after);
    expect(coveragePlane(item.after, width, rect)).toEqual(plane);
  });

test("the overlay fades with the coverage", () => {
  expect(Array.from(quickMaskOverlay(Uint8Array.from(fixture.overlay.coverage), fixture.overlay.tint as [number, number, number, number]))).toEqual(fixture.overlay.rgba);
});

for (const value of [255, 0])
  test(`a stroke of value ${value} matches the one sharp draws and blends`, async () => {
    const { width, height, background, size, opacity, points } = fixture.reference;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><polyline points="${points.map(point => point.join(",")).join(" ")}" fill="none" stroke="#fff" stroke-width="${size}" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
    const drawn = await sharp(Buffer.from(svg)).ensureAlpha().extractChannel(3).raw().toBuffer();
    const layer = (alpha: (at: number) => number) => Buffer.from(Array.from({ length: width * height }, (_, at) => [0, 0, 0, alpha(at)]).flat());
    const raw = { width, height, channels: 4 as const };
    const expected = await sharp(layer(() => background), { raw })
      .composite([{ input: layer(at => Math.round(drawn[at]! * opacity)), raw, blend: value === 255 ? "over" : "dest-out" }])
      .extractChannel(3)
      .raw()
      .toBuffer();
    const plane = painted(new Uint8Array(width * height).fill(background), width, height, brush({ value, size, opacity, hardness: 1, points }));
    let compared = 0;
    for (let at = 0; at < plane.length; at++) {
      if (drawn[at] !== 0 && drawn[at] !== 255) continue;
      compared++;
      expect(Math.abs(plane[at]! - expected[at]!)).toBeLessThanOrEqual(1);
    }
    expect(compared / plane.length).toBeGreaterThan(0.95);
  });

test("painting tile by tile through a tiled mask equals painting the whole plane and the alpha brush", () => {
  const { width, height } = fixture.tiled, stroke = brush(fixture.tiled);
  const before = Uint8Array.from({ length: width * height }, (_, at) => (at % width < 200 ? 40 : 0));
  const rgba = (plane: Uint8Array) => Uint8Array.from(Array.from(plane).flatMap(alpha => [0, 0, 0, alpha]));
  const blobs = new Map<string, Uint8Array>(), encode = new EncodeJob(width, height);
  while (!encode.result) encode.step(rgba(before), blobs, 8);
  let base: TiledImageRefV1 = encode.result;
  const read = (rect: { x: number; y: number; width: number; height: number }) => {
    const job = new ReadJob(base, rect), bytes = new Uint8Array(rect.width * rect.height * 4);
    while (!job.progress.done) job.step(bytes, blobs, 8);
    return bytes;
  };
  const tiles = quickMaskTiles(stroke, width, height);
  expect(tiles.length).toBeGreaterThan(3);
  for (const tile of tiles) {
    const bytes = read(tile), window = Uint8Array.from({ length: tile.width * tile.height }, (_, at) => bytes[at * 4 + 3]!);
    if (!paintQuickMask(window, tile, width, height, stroke)) continue;
    const job = new EditJob(base, tile);
    while (!job.result) job.step(rgba(window), blobs, 8);
    base = job.result;
  }
  const whole = painted(before, width, height, stroke);
  expect(read({ x: 0, y: 0, width, height })).toEqual(rgba(whole));
  const image = { width, height, pixels: rgba(before) };
  applyStroke(image, stroke.points, stroke);
  expect(image.pixels).toEqual(rgba(whole));
});
