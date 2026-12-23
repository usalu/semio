/** ✏️ The pencil is a `paint-stroke` of hardness 1: hard edged coverage, judged by `sharp` (librsvg). */
import { expect, test } from "bun:test";
import sharp from "sharp";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import { pixelCases } from "../../../🖌️pixels/🧪️tests/🧮️cases/🟦️.ts";
import { paintAlphaStroke, paintStroke } from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { parsePaintStroke } from "../../../🟦️.ts";

const { width, height, applied, row, pixels, selected, onlySelected, schemaAccepts, undoRestoresThrough } = pixelCases(fixture);
const crisp = (shape: string) => sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" shape-rendering="crispEdges"><rect width="${width}" height="${height}" fill="#fff"/>${shape}</svg>`));
const bar = `<line x1="2" y1="2" x2="6" y2="2" stroke="#f00" stroke-width="2" stroke-linecap="round"/>`;

test("every case is what the rasterizer twin paints", async () => {
  for (const { name, mutation, target } of applied) {
    const { source, expected } = row(name);
    const stroke = parsePaintStroke(mutation);
    const points = stroke.points.map(({ x, y }) => [x, y] as [number, number]);
    const color = stroke.brush.color.map((channel) => Math.round(channel * 255)) as [number, number, number, number];
    const canvas = { width, height, pixels: source };
    const options = { selection: selected(name) };
    const result = target === "mask" ? await paintAlphaStroke(canvas, points, { ...stroke.brush, alpha: color[0] }, options) : await paintStroke(canvas, points, { ...stroke.brush, color }, options);
    expect(result.pixels, name).toEqual(expected);
  }
});

test("every pencil pixel is wholly painted or wholly untouched", () => {
  for (const { name, mutation, target } of applied) {
    const { source, expected } = row(name);
    const color = target === "mask" ? [255, 255, 255, 0] : mutation.brush.color.map((channel: number) => channel * 255);
    for (let at = 0; at < source.length; at += 4) {
      const pixel = String(expected.subarray(at, at + 4));
      expect([String(source.subarray(at, at + 4)), String(Uint8Array.from(color))], `${name} ${at / 4}`).toContain(pixel);
    }
  }
});

test("a bar and a disc are the librsvg crisp shapes", async () => {
  expect(row("bar").expected).toEqual(await pixels(crisp(bar)));
  expect(row("disc").expected).toEqual(await pixels(crisp(`<circle cx="4" cy="2" r="1.5" fill="#00f"/>`)));
  expect(row("selected").expected).toEqual(onlySelected("selected", await pixels(crisp(bar))));
  const coverage = row("mask").expected.filter((_, index) => index % 4 === 3);
  expect(coverage).toEqual((await pixels(crisp(bar.replace("#f00", "#000")))).filter((_, index) => index % 4 === 0));
});

test("the leaf schema accepts every case", () => { schemaAccepts(schema); });

test("undo writes back one rectangle and restores the image", undoRestoresThrough);
