/** 👁️ The SVG filter and the native preview use the same linear RGB samples. */
import { expect, test } from "bun:test";
import { mat3, vec3 } from "gl-matrix";
import { feColorMatrix, visionMatrix, type Deficiency } from "../../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

const linear = (value: number) => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
const encoded = (value: number) => Math.round(255 * Math.max(0, Math.min(1, value <= 0.0031308 ? 12.92 * value : 1.055 * value ** (1 / 2.4) - 0.055)));

test("matrix and alpha rows match the shared colour cases", () => {
  for (const { deficiency, matrix } of fixture.matrices) expect(visionMatrix(deficiency as Deficiency, 1)).toEqual(matrix);
  for (const { deficiency, severity, rgb, seen } of fixture.seen) {
    const values = feColorMatrix(visionMatrix(deficiency as Deficiency, severity));
    expect(values.slice(15)).toEqual([0, 0, 0, 1, 0]);
    const transform = mat3.create();
    for (let i = 0; i < 9; i++) transform[i] = values[(i % 3) * 5 + Math.floor(i / 3)]!;
    const sample = vec3.fromValues(linear(rgb[0]! / 255), linear(rgb[1]! / 255), linear(rgb[2]! / 255));
    expect(Array.from(vec3.transformMat3(sample, sample, transform), encoded)).toEqual(seen);
  }
});
