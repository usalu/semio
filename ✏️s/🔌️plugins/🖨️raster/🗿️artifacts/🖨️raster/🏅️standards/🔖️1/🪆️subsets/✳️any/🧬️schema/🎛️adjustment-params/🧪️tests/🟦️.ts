/** 🧪️ Every adjustment kind of the shared fixture, composited over its image and undone, against `sharp` (libvips). */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";

import { applyEffect } from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import { adjustmentEffect, brightnessContrastLine, RASTER_ADJUSTMENT_DEFAULTS, RASTER_ADJUSTMENT_KINDS, type RasterAdjustmentKind } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import kindSchema from "../../🧬️mutations/🎚️change-layer-adjustment-kind/🧬️schema/🔣️.json";
import parameterSchema from "../../🧬️mutations/🎛️change-layer-adjustment-parameter/🧬️schema/🔣️.json";

const { width, height } = fixture;
const raw = { raw: { width, height, channels: 4 as const } };
const bytes = (hex: string) => new Uint8Array(Buffer.from(hex, "hex"));
const rgb = (pixels: Uint8Array) => Array.from(pixels).filter((_, at) => at % 4 !== 3);
const worst = (a: ArrayLike<number>, b: ArrayLike<number>) => {
  expect(a.length).toBe(b.length);
  return Array.from(a).reduce((most, value, at) => Math.max(most, Math.abs(value - b[at]!)), 0);
};

const composite = (kind: string, params: Record<string, unknown>, image: Uint8Array): Uint8Array => {
  if (kind !== "brightnessContrast") return applyEffect(adjustmentEffect(kind, params), { x: 0, y: 0, width, height }, image);
  const { slope, intercept } = brightnessContrastLine(params);
  return Uint8Array.from(image, (value, at) => (at % 4 === 3 ? value : Math.round(Math.max(0, Math.min(255, value * slope + intercept * 255)))));
};

const linear = async (image: Uint8Array, a: number[], b: number[]) => rgb(new Uint8Array(await sharp(image, raw).linear([...a, 1], [...b, 0]).raw().toBuffer()));
const oracle: Record<Exclude<RasterAdjustmentKind, "noise">, (image: Uint8Array) => Promise<number[]>> = {
  brightnessContrast: image => linear(image, [2, 2, 2], [0, 0, 0]),
  levels: image => linear(image, [5, 5, 5], [-250, -250, -250]),
  curves: image => linear(image, [1, 1, 1], [55, 55, 55]),
  hueSaturation: async image => Array.from(await sharp(image, raw).removeAlpha().recomb([[0, 0, 1], [1, 0, 0], [0, 1, 0]]).raw().toBuffer()),
  colorBalance: image => linear(image, [1 - 100 / 255, 1 + 100 / 255, 1 - 200 / 255], [50, -50, 100]),
  threshold: async image => Array.from(await sharp(image, raw).removeAlpha().threshold(129, { greyscale: false }).raw().toBuffer()),
  posterize: async image => Array.from(await sharp(image, raw).removeAlpha().threshold(128, { greyscale: false }).raw().toBuffer()),
  exposure: image => linear(image, [2 ** (1 / 2.2), 2 ** (1 / 2.2), 2 ** (1 / 2.2)], [0, 0, 0]),
  vibrance: async image => Array.from(await sharp(image, raw).removeAlpha().recomb([[0.2126, 0.7152, 0.0722], [0.2126, 0.7152, 0.0722], [0.2126, 0.7152, 0.0722]]).raw().toBuffer()),
  lut: async image => Array.from(await sharp(image, raw).removeAlpha().recomb([[0, 0, 1], [0, 1, 0], [1, 0, 0]]).raw().toBuffer()),
};

test("the fixture covers every adjustment kind once", () => {
  expect(fixture.cases.map(row => row.kind)).toEqual([...RASTER_ADJUSTMENT_KINDS]);
});

for (const row of fixture.cases) {
  test(`${row.kind} composites like the oracle and undo restores the earlier composite`, async () => {
    const image = bytes(row.image);
    const params: Record<string, unknown> = { ...RASTER_ADJUSTMENT_DEFAULTS[row.kind as RasterAdjustmentKind] };
    expect(Buffer.from(composite(row.kind, params, image)).toString("hex")).toBe(row.defaults);
    const undo: [string, unknown][] = [];
    for (const change of row.changes) {
      expect(params[change.parameter]).toEqual(change.expected);
      undo.push([change.parameter, params[change.parameter]]);
      params[change.parameter] = change.value;
    }
    const out = composite(row.kind, params, image);
    expect(Buffer.from(out).toString("hex")).toBe(row.expected);
    if (row.kind !== "noise") expect(worst(rgb(out), await oracle[row.kind as Exclude<RasterAdjustmentKind, "noise">](image))).toBeLessThanOrEqual(1);
    for (const [name, value] of undo.reverse()) params[name] = value;
    expect(Buffer.from(composite(row.kind, params, image)).toString("hex")).toBe(row.defaults);
  });
}

test("noise centres on its input with the spread of its amount", async () => {
  const side = 256, flat = Uint8Array.from({ length: side * side * 4 }, (_, at) => (at % 4 === 3 ? 255 : 128));
  const out = applyEffect(adjustmentEffect("noise", { seed: 7, amount: 20, monochrome: true }), { x: 0, y: 0, width: side, height: side }, flat);
  const stats = await sharp(out, { raw: { width: side, height: side, channels: 4 } }).stats();
  for (const channel of stats.channels.slice(0, 3)) {
    expect(Math.abs(channel.mean - 128)).toBeLessThan(0.5);
    expect(Math.abs(channel.stdev - Math.sqrt((41 * 41 - 1) / 12))).toBeLessThan(0.5);
  }
});

test("invalid parameters name the offending field", () => {
  for (const row of fixture.invalid) {
    const parse = () => (row.kind === "brightnessContrast" ? brightnessContrastLine(row.params) : adjustmentEffect(row.kind, row.params));
    expect(parse).toThrow(`Invalid ${row.field}`);
  }
});

test("every change of the fixture and its undo satisfy the mutation schemas", () => {
  const parameter = semioSchemaAjvV1({ allErrors: true }).compile(parameterSchema);
  const kind = semioSchemaAjvV1({ allErrors: true }).compile(kindSchema);
  for (const row of fixture.cases) {
    for (const change of row.changes) {
      const forward = { mutation: "changeLayerAdjustmentParameter", layerId: "tone", ...change };
      expect(parameter(forward)).toBe(true);
      expect(parameter({ ...forward, expected: change.value, value: change.expected })).toBe(true);
    }
    expect(kind({ mutation: "changeLayerAdjustmentKind", layerId: "tone", newAdjustmentKind: row.kind })).toBe(true);
  }
  expect(kind({ mutation: "changeLayerAdjustmentKind", layerId: "tone", newAdjustmentKind: "levels", params: { gamma: 200, points: null } })).toBe(true);
  expect(kind({ mutation: "changeLayerAdjustmentKind", layerId: "tone", newAdjustmentKind: "sepia" })).toBe(false);
});
