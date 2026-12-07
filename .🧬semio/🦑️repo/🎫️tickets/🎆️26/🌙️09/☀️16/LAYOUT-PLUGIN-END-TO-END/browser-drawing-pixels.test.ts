import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import sharp from "sharp";
import { bluePaintCount } from "./browser-drawing-pixels.mjs";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/viewer-painted-drawing.fixture.json", import.meta.url), "utf8"));
const { x, y, width, height, rgba } = fixture.rectangle;
const interior = [x + 20, y + 20, width - 40, height - 40];
const exterior = [x - 30, y + 20, 20, height - 40];

async function render(dx, color) {
  const size = 1200;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}">
    <rect width="${size}" height="${size}" fill="white"/>
    <rect x="${size / 2 + x + dx}" y="${size / 2 + y}" width="${width}" height="${height}" fill="${color}"/>
  </svg>`;
  return sharp(Buffer.from(svg)).removeAlpha().raw().toBuffer({ resolveWithObject: true });
}

test("counts the authored rectangle and keeps the neighbouring page clear", async () => {
  const authored = await render(0, `rgb(${rgba.slice(0, 3).join(",")})`);
  expect(bluePaintCount(authored, interior)).toBe(interior[2] * interior[3]);
  expect(bluePaintCount(authored, exterior)).toBe(0);
});

test("rejects a wrong-position and wrong-color image of the same rectangle", async () => {
  const shifted = await render(-130, "blue");
  const wrongColor = await render(0, "red");
  expect(bluePaintCount(shifted, interior)).toBe(0);
  expect(bluePaintCount(shifted, exterior)).toBeGreaterThan(0);
  expect(bluePaintCount(wrongColor, interior)).toBe(0);
  expect(() => bluePaintCount(wrongColor, [600, 0, 2, 2])).toThrow(RangeError);
});
