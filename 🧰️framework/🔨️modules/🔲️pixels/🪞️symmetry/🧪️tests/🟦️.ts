/** 🧪️ Symmetry painting against its fixture, against `mathjs` for the copies, against `sharp` drawing the SVG transform of
 * the stroke, and tile by tile through the tile store. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { multiply, rotationMatrix } from "mathjs";
import sharp from "sharp";

import { SymmetricStroke, symmetryCopies, turn, type SymmetricBrush, type Symmetry } from "../🟦️.ts";
import { applyStroke } from "../../✍️editing/🟦️.ts";
import { EditJob, EncodeJob, ReadJob, type TiledImageRefV1 } from "../../🧱️tiles/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import commands from "../../../../🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const whole = (width: number, height: number) => ({ x: 0, y: 0, width, height });
const flat = (width: number, height: number, color: number[]) => {
  const pixels = new Uint8Array(width * height * 4);
  for (let at = 0; at < pixels.length; at += 4) pixels.set(color, at);
  return pixels;
};

test("the operation uses an approved verb and every symmetry is valid and named in both languages", () => {
  const { verb, record } = schema["x-semio-operation"];
  expect(record.startsWith(commands.$defs.MutationVerbPairV1.oneOf.find(row => row.const.verb === verb)!.const.record)).toBe(true);
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const item of fixture.copies) expect(validate(item.symmetry)).toBe(true);
  expect(validate({ kind: "radial", count: 33, mirrored: false, center: [0, 0] })).toBe(false);
  for (const variant of schema.oneOf) expect(Object.keys(variant["x-semio-label"]).sort()).toEqual(["de", "en"]);
});

test("turns agree with mathjs for every sector count and are exact at quarters", () => {
  for (let count = 2; count <= 32; count++)
    for (let index = 0; index < count; index++) {
      const expected = multiply(rotationMatrix((index / count) * 2 * Math.PI), [1, 0]) as unknown as { toArray?: () => number[] } | number[];
      const [cosine, sine] = turn(index, count), [x, y] = Array.isArray(expected) ? expected : expected.toArray!();
      expect(Math.abs(cosine - x!)).toBeLessThan(1e-14);
      expect(Math.abs(sine - y!)).toBeLessThan(1e-14);
    }
  expect([turn(1, 4), turn(2, 4), turn(3, 4)].flat().map(value => value + 0)).toEqual([0, 1, -1, 0, 0, -1]);
});

test("copies match the fixture", () => {
  for (const item of fixture.copies) expect(symmetryCopies(item.symmetry as Symmetry, item.points as [number, number][])).toEqual(item.copies as [number, number][][]);
});

for (const item of fixture.paint)
  test(item.name, () => {
    const pixels = flat(item.width, item.height, fixture.background);
    new SymmetricStroke(item as unknown as SymmetricBrush, item.symmetry as Symmetry, item.width, item.height).paint(pixels, whole(item.width, item.height));
    expect(Array.from({ length: item.height }, (_, y) => Buffer.from(pixels.subarray(y * item.width * 4, (y + 1) * item.width * 4)).toString("hex"))).toEqual(item.rows);
  });

test("without symmetry the stroke equals the brush kernel", () => {
  const item = fixture.tiled, brush = item as unknown as SymmetricBrush, pixels = flat(item.width, item.height, fixture.background);
  const image = { width: item.width, height: item.height, pixels: pixels.slice() };
  new SymmetricStroke(brush, { kind: "none" }, item.width, item.height).paint(pixels, whole(item.width, item.height));
  applyStroke(image, brush.points, brush);
  expect(pixels).toEqual(image.pixels);
});

test("the coverage matches the SVG mirror and rotation sharp draws", async () => {
  const { width, height, size, points, symmetry } = fixture.reference, [cx, cy] = symmetry.center;
  const line = `<polyline points="${points.map(point => point.join(",")).join(" ")}" fill="none" stroke="#fff" stroke-width="${size}" stroke-linecap="round" stroke-linejoin="round"/>`;
  const copies = Array.from({ length: symmetry.count }, (_, index) => [1, -1].map(flip => `<g transform="translate(${cx} ${cy}) rotate(${(index * 360) / symmetry.count}) scale(1 ${flip}) translate(${-cx!} ${-cy!})">${line}</g>`).join("")).join("");
  const drawn = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${copies}</svg>`)).ensureAlpha().extractChannel(3).raw().toBuffer();
  const pixels = new Uint8Array(width * height * 4);
  new SymmetricStroke({ points: points as [number, number][], size, opacity: 1, hardness: 1, color: [255, 255, 255, 255] }, symmetry as Symmetry, width, height).paint(pixels, whole(width, height));
  let inside = 0, outside = 0;
  const near = (at: number, value: number) => [-1, 0, 1].every(dy => [-1, 0, 1].every(dx => drawn[at + dy * width + dx] === value));
  for (let y = 1; y < height - 1; y++)
    for (let x = 1; x < width - 1; x++) {
      const at = y * width + x;
      if (near(at, 255)) { inside++; expect(pixels[at * 4 + 3]).toBe(255); }
      if (near(at, 0)) { outside++; expect(pixels[at * 4 + 3]).toBe(0); }
    }
  expect(inside).toBeGreaterThan(5000);
  expect(outside).toBeGreaterThan(20000);
});

test("painting the touched tiles through the tile store equals painting the whole image", () => {
  const item = fixture.tiled, { width, height } = item;
  const stroke = new SymmetricStroke(item as unknown as SymmetricBrush, item.symmetry as Symmetry, width, height);
  const before = flat(width, height, fixture.background), blobs = new Map<string, Uint8Array>(), encode = new EncodeJob(width, height);
  while (!encode.result) encode.step(before, blobs, 8);
  let base: TiledImageRefV1 = encode.result;
  const read = (rect: ReturnType<typeof whole>) => {
    const job = new ReadJob(base, rect), bytes = new Uint8Array(rect.width * rect.height * 4);
    while (!job.progress.done) job.step(bytes, blobs, 8);
    return bytes;
  };
  const tiles = stroke.tiles();
  expect(tiles.length).toBeGreaterThan(5);
  for (const tile of tiles) {
    const window = read(tile);
    if (!stroke.paint(window, tile)) continue;
    const job = new EditJob(base, tile);
    while (!job.result) job.step(window, blobs, 8);
    base = job.result;
  }
  const expected = before.slice();
  stroke.paint(expected, whole(width, height));
  expect(read(whole(width, height))).toEqual(expected);
});
