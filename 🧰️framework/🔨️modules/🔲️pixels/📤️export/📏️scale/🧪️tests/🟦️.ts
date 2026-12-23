/** 🧪️ The export size fixture against `sharp` (libvips), and the banded resize against one whole-image resize. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import sharp from "sharp";

import { ResizeJob, type ResampleFilterV1 } from "../../../🔁️resample/🟦️.ts";
import { resolveScale, ScaleError, scaledBands, type ScaleRequestV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";

const fixture: {
  sizes: { canvas: [number, number]; request: ScaleRequestV1; size?: [number, number] | null; error?: string }[];
  resizes: { from: [number, number]; to: [number, number]; filter: ResampleFilterV1 }[];
  oracle: { from: [number, number]; to: [number, number]; tolerance: number }[];
} = await Bun.file(new URL("./🧫️fixtures/🔣️.json", import.meta.url)).json();

const noise = (width: number, height: number) => Uint8Array.from({ length: width * height * 4 }, (_, i) => (i * 37 + Math.floor(i / 5) * 11) % 256);
const smooth = (width: number, height: number) => Uint8Array.from({ length: width * height * 4 }, (_, i) => {
  const x = (i >> 2) % width, y = Math.floor((i >> 2) / width);
  return [Math.round(x * 255 / (width - 1)), Math.round(y * 255 / (height - 1)), 96, 255][i % 4]!;
});

test("sizes follow the fixture and libvips keeps the same aspect", async () => {
  const validate = new Ajv().compile(schema);
  for (const { canvas, request, size, error } of fixture.sizes) {
    if (error) {
      expect(() => resolveScale(request, ...canvas)).toThrow(new ScaleError(error as never));
      continue;
    }
    expect(validate(request)).toBe(true);
    expect(resolveScale(request, ...canvas)).toEqual(size!);
    if (!size || canvas[0] * canvas[1] > 1_000_000) continue;
    const { info } = await sharp({ create: { width: canvas[0], height: canvas[1], channels: 3, background: "#000" } })
      .resize({ width: request.percent ? size[0] : request.width, height: request.percent ? size[1] : request.height, fit: request.percent ? "fill" : "inside" })
      .raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height]).toEqual(size);
  }
});

test("banded windows equal one whole-image resize", () => {
  for (const { from, to, filter } of fixture.resizes) {
    const source = noise(...from);
    const whole = new ResizeJob(from, to, filter, { x: 0, y: 0, width: to[0], height: to[1] });
    const rect = whole.sourceRect;
    const input = Uint8Array.from({ length: rect.width * rect.height * 4 }, (_, i) => source[(rect.y + Math.floor(i / (rect.width * 4))) * from[0] * 4 + rect.x * 4 + i % (rect.width * 4)]!);
    const expected = new Uint8Array(to[0] * to[1] * 4);
    while (!whole.step(input, expected, 1 << 20).done);
    const actual = new Uint8Array(expected.length);
    let rows = 0;
    for (const band of scaledBands(source, from, to, filter)) {
      expect(band.firstRow).toBe(rows);
      actual.set(band.rows, rows * to[0] * 4);
      rows += band.rows.length / (to[0] * 4);
    }
    expect(rows).toBe(to[1]);
    expect(Buffer.from(actual).equals(Buffer.from(expected))).toBe(true);
  }
});

test("lanczos export stays near libvips", async () => {
  for (const { from, to, tolerance } of fixture.oracle) {
    const source = smooth(...from);
    const expected = await sharp(source, { raw: { width: from[0], height: from[1], channels: 4 } }).resize(to[0], to[1], { kernel: "lanczos3", fit: "fill" }).raw().toBuffer();
    let worst = 0;
    for (const { firstRow, rows } of scaledBands(source, from, to, "lanczos3")) for (let i = 0; i < rows.length; i++) worst = Math.max(worst, Math.abs(rows[i]! - expected[firstRow * to[0] * 4 + i]!));
    expect(worst).toBeLessThanOrEqual(tolerance);
  }
});
