/** 🧪️ The neutral resize rows: the placement law against Sharp's affine convention, the resample kernel against Sharp's
 * nearest upscale, and the command schema. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import sharp from "sharp";

import { ResizeJob } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🔁️resample/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

test("the command schema admits a resize and refuses an unknown filter", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate({ width: 8, height: 6, filter: "lanczos", constrain: true })).toBe(true);
  expect(validate({ width: 0, height: 6, filter: "lanczos", constrain: true })).toBe(false);
  expect(validate({ width: 8, height: 6, filter: "cubic", constrain: true })).toBe(false);
});

test("every placement row shows each local point where the scaled document puts it", () => {
  for (const { ratio, placement: p, expected: q } of fixture.placements) {
    const [sx, sy] = ratio as [number, number];
    for (const [u, v] of [[0, 0], [4, 0], [0, 3], [2, 5]] as const) {
      expect(q.a * u * sx + q.c * v * sy + q.x).toBeCloseTo(sx * (p.a * u + p.c * v + p.x), 9);
      expect(q.b * u * sx + q.d * v * sy + q.y).toBeCloseTo(sy * (p.b * u + p.d * v + p.y), 9);
    }
  }
});

test("every guide row follows its axis and stays in range", () => {
  const { ratio, before, after } = fixture.guides;
  expect(before.map(({ axis, position }) => ({ axis, position: Math.max(-1e6, Math.min(1e6, position * ratio[axis === "vertical" ? 0 : 1]!)) }))).toEqual(after);
});

test("the kernel's nearest upscale is Sharp's", async () => {
  const { width, height, factor } = fixture.upscale;
  const source = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) source.set([x * 60, y * 90, (x + y) * 30, 255], (y * width + x) * 4);
  const job = new ResizeJob([width, height], [width * factor, height * factor], "nearest", { x: 0, y: 0, width: width * factor, height: height * factor });
  const output = new Uint8Array(width * height * factor * factor * 4);
  const rect = job.sourceRect;
  expect(rect).toEqual({ x: 0, y: 0, width, height });
  while (!job.step(source, output, 7).done);
  const expected = await sharp(source, { raw: { width, height, channels: 4 } }).resize(width * factor, height * factor, { kernel: "nearest" }).raw().toBuffer();
  expect(Buffer.from(output).equals(expected)).toBe(true);
});
