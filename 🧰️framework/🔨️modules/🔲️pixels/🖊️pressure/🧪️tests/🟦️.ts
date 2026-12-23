/** 🧪️ The pressure fixture through the TypeScript twin, and the law against `sharp`'s SVG rasterizer. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";
import { FULL_PRESSURE, quantizePressure, segmentCoverage, type StrokePen } from "../🟦️.ts";

type Case = (typeof fixture.cases)[number];
const points = (value: Case) => value.points as [number, number][];
const pen = (value: Case): StrokePen | undefined => (value.pressureSize || value.pressureOpacity ? { pressures: value.pressures, size: value.pressureSize, opacity: value.pressureOpacity } : undefined);
const coverage = (value: Case, x: number, y: number) => Math.max(...points(value).map((_, index) => segmentCoverage(points(value), pen(value), value.size, value.hardness, x + 0.5, y + 0.5, index)));

test("every probe of the fixture has its coverage", () => {
  for (const value of fixture.cases) for (const [x, y, expected] of value.probes) expect([value.name, x, y, coverage(value, x!, y!)]).toEqual([value.name, x, y, expected]);
  for (const [value, expected] of fixture.quantize) expect(quantizePressure(value!)).toBe(expected!);
});

test("away from the edge a hard pressed stroke covers exactly what sharp fills with circles of the interpolated radius", async () => {
  const width = 32, height = 17;
  for (const value of fixture.cases.filter((value) => value.hardness === 1)) {
    const [from, to] = points(value) as [[number, number], [number, number]];
    const circles = Array.from({ length: 401 }, (_, step) => {
      const t = step / 400, pressure = value.pressureSize ? value.pressures[0]! + (value.pressures[1]! - value.pressures[0]!) * t : FULL_PRESSURE;
      return `<circle cx="${from[0] + (to[0] - from[0]) * t}" cy="${from[1] + (to[1] - from[1]) * t}" r="${((value.size / 2) * pressure) / FULL_PRESSURE}"/>`;
    }).join("");
    const rendered = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${circles}</svg>`)).ensureAlpha().raw().toBuffer();
    let clear = 0;
    for (let y = 0; y < height; y++)
      for (let x = 0; x < width; x++) {
        const around = [-1, 0, 1].flatMap((dy) => [-1, 0, 1].map((dx) => rendered[(Math.max(0, Math.min(height - 1, y + dy)) * width + Math.max(0, Math.min(width - 1, x + dx))) * 4 + 3]!)), ours = coverage(value, x, y);
        if (around.every((alpha) => alpha === 0)) expect([value.name, x, y, ours]).toEqual([value.name, x, y, 0]);
        else if (around.every((alpha) => alpha === 255)) expect([value.name, x, y, ours > 0, ++clear > 0]).toEqual([value.name, x, y, true, true]);
      }
    if (value.name !== "lifted") expect(clear).toBeGreaterThan(8);
  }
});

test("opacity pressure lays down sharp's stroke opacity inside the brush", async () => {
  const value = fixture.cases.find((value) => value.name === "uniform half opacity")!;
  const rendered = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="32" height="17"><line x1="4.5" y1="8.5" x2="24.5" y2="8.5" stroke="#000" stroke-opacity="${128 / 255}" stroke-width="12" stroke-linecap="round"/></svg>`)).ensureAlpha().raw().toBuffer();
  expect(Math.abs(rendered[(8 * 32 + 14) * 4 + 3]! - coverage(value, 14, 8))).toBeLessThanOrEqual(1);
});
