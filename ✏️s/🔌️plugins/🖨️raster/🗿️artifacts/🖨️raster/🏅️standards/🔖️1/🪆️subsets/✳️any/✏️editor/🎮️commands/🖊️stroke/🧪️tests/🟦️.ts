/** 🧪️ The shared stroke vectors judged by third parties: sharp (libvips morphology) for the selection stroke, sharp
 * (librsvg clip and mask) for the shape stroke positions, Ajv for the command schema. Rust `🦀️.rs` reads the same file. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import schema from "../🧬️schema/🔣️.json";
import { clippedStroke, decodeRuns, encodeRuns, shapeStrokeWidth, strokeContentColor, strokeCoverage, strokeRadii, strokeSettings, type StrokePosition } from "../🧮️kernel/🟦️";
import fixture from "./🧫️fixtures/🔣️.json";

const { width, height } = fixture;
const source = decodeRuns(fixture.selection, width * height);

// libvips morphology is binary with dark as foreground (`erode` is the maximum, `dilate` the minimum), so every coverage
// level is thresholded on a canvas padded with unselected pixels, morphed and stacked.
async function morphed(radius: number, grow: boolean): Promise<Uint8Array> {
  const pad = radius + 1;
  const [columns, rows] = [width + 2 * pad, height + 2 * pad];
  const total = new Uint8Array(width * height);
  for (const level of [...new Set(source.filter(Boolean))].sort((a, b) => a - b)) {
    const binary = new Uint8Array(columns * rows);
    source.forEach((value, index) => (binary[(Math.floor(index / width) + pad) * columns + (index % width) + pad] = value >= level ? 255 : 0));
    let pipeline = sharp(binary, { raw: { width: columns, height: rows, channels: 1 } });
    if (radius > 0) pipeline = grow ? pipeline.erode(radius) : pipeline.dilate(radius);
    const out = await pipeline.toColourspace("b-w").raw().toBuffer();
    for (let index = 0; index < total.length; index++) if (out[(Math.floor(index / width) + pad) * columns + (index % width) + pad]) total[index] = level;
  }
  return total;
}

describe("selection stroke", () => {
  for (const row of fixture.cases) {
    test(`${row.position} ${row.width} equals libvips dilation minus erosion`, async () => {
      const position = row.position as StrokePosition;
      const [outward, inward] = strokeRadii(row.width, position);
      const [outer, inner] = [await morphed(outward, true), await morphed(inward, false)];
      const expected = outer.map((value, index) => value - inner[index]!);
      expect(encodeRuns(expected)).toEqual(row.runs as never);
      expect(strokeCoverage(source, width, height, row.width, position)).toEqual(expected);
    });
  }
});

const SIZE = 56;
type Shape = (typeof fixture.shapes)[number]["shape"] & { x: number; y: number; width: number; height: number };

function element(shape: Shape, paint: string): string {
  if (shape.kind === "rectangle") return `<rect x="${shape.x}" y="${shape.y}" width="${shape.width}" height="${shape.height}" ${paint}/>`;
  return `<ellipse cx="${shape.x + shape.width / 2}" cy="${shape.y + shape.height / 2}" rx="${shape.width / 2}" ry="${shape.height / 2}" ${paint}/>`;
}

async function alpha(body: string): Promise<Uint8Array> {
  const out = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${SIZE}" height="${SIZE}">${body}</svg>`)).ensureAlpha().extractChannel("alpha").toColourspace("b-w").raw().toBuffer();
  return new Uint8Array(out);
}

describe("shape stroke positions", () => {
  for (const row of fixture.shapes) {
    test(row.id, async () => {
      const shape = row.shape as Shape;
      const position = row.position as StrokePosition;
      const stroke = (w: number, extra = "") => element(shape, `fill="none" stroke="#000" stroke-width="${w}" ${extra}`);
      const wide = stroke(shapeStrokeWidth(row.strokeWidth, position));
      const oracle = await alpha(
        position === "center" ? wide
        : position === "inside" ? `<clipPath id="c">${element(shape, "")}</clipPath><g clip-path="url(#c)">${wide}</g>`
        : `<mask id="m" maskUnits="userSpaceOnUse" x="0" y="0" width="${SIZE}" height="${SIZE}"><rect width="${SIZE}" height="${SIZE}" fill="#fff"/>${element(shape, 'fill="#000"')}</mask><g mask="url(#m)">${wide}</g>`,
      );
      const [band, body] = [await alpha(wide), await alpha(element(shape, 'fill="#000"'))];
      const ours = band.map((value, index) => clippedStroke(value, body[index]!, position));
      for (const pixels of [oracle, ours]) {
        expect(Math.abs(pixels.reduce((sum, value) => sum + value, 0) / 255 - row.area)).toBeLessThanOrEqual(row.areaTolerance);
        for (const [x, y] of row.painted) expect(pixels[y! * SIZE + x!]).toBeGreaterThan(200);
        for (const [x, y] of row.clear) expect(pixels[y! * SIZE + x!]).toBeLessThan(55);
      }
    });
  }
});

test("settings, colours and the command schema", () => {
  for (const row of fixture.settings) expect(strokeSettings(row.width, row.position, row.opacity) !== null).toBe(row.valid);
  for (const row of fixture.colors) expect(strokeContentColor(row.color, row.opacity)).toBe(row.rgba);
  const ajv = new Ajv({ strict: false });
  const admits = ajv.compile({ ...schema.definitions.settings });
  for (const row of fixture.settings) expect(admits({ width: row.width, position: row.position, opacity: row.opacity })).toBe(row.valid);
  const command = ajv.compile(schema);
  expect(command({ layerId: "paint" })).toBe(true);
  expect(command({ layerId: "" })).toBe(false);
});
