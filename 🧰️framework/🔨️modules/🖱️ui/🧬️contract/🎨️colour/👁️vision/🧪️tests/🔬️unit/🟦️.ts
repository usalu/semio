/** 🧪️ Matrices against the published table, colours and pixel jobs against the shared cases; the sRGB transfer is cross-checked live with @asamuzakjp/css-color. */
import { describe, expect, test } from "bun:test";
import { convert } from "@asamuzakjp/css-color";
import fixture from "../🧫️fixtures/🔣️.json";
import { feColorMatrix, simulateColour, VisionJob, visionMatrix, type Deficiency } from "../../🟦️";
import { linearChannel, type Rgb } from "../../../🌈️spaces/🟦️";

const bytes = (rgb: Rgb) => rgb.map(value => Math.round(value * 255));

function job(pixels: number[], deficiency: Deficiency, severity: number): VisionJob {
  const created = VisionJob.create(Uint8Array.from(pixels), deficiency, severity);
  if (!(created instanceof VisionJob)) throw new Error(created.refusal);
  return created;
}

describe("colour vision", () => {
  test("published matrices and identity", () => {
    for (const row of fixture.matrices) {
      expect(visionMatrix(row.deficiency as Deficiency, 1)).toEqual(row.matrix as never);
      expect(visionMatrix(row.deficiency as Deficiency, 0)).toEqual([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
      const values = feColorMatrix(visionMatrix(row.deficiency as Deficiency, 1));
      expect(values.length).toBe(20);
      expect([values.slice(0, 3), values.slice(5, 8), values.slice(10, 13)]).toEqual(row.matrix);
      expect(values[18]).toBe(1);
    }
  });
  test("colours", () => {
    for (const row of fixture.seen) {
      const rgb: Rgb = [row.rgb[0]! / 255, row.rgb[1]! / 255, row.rgb[2]! / 255];
      expect(bytes(simulateColour(row.deficiency as Deficiency, row.severity, rgb)), JSON.stringify(row)).toEqual(row.seen);
      const linear = rgb.map(linearChannel);
      expect(convert.colorToRgb(`color(srgb-linear ${linear.join(" ")})`).slice(0, 3).map(Math.round)).toEqual(row.rgb);
    }
  });
  test("pixel jobs resume, refuse and cancel", () => {
    for (const row of fixture.jobs) {
      const running = job(row.pixels, row.deficiency as Deficiency, row.severity);
      expect(running.finish()).toEqual({ refusal: "incomplete" });
      expect(running.advance(3)).toEqual({ completed: 3, total: row.pixels.length / 4, done: false });
      expect(running.advance(1000)).toEqual({ completed: row.pixels.length / 4, total: row.pixels.length / 4, done: true });
      expect(Array.from(running.finish() as Uint8Array)).toEqual(row.seen);
    }
    expect(VisionJob.create(new Uint8Array(3), "protan", 1)).toEqual({ refusal: "shape" });
    const cancelled = job([1, 2, 3, 4], "protan", 1);
    cancelled.cancel();
    expect(cancelled.advance(1)).toEqual({ refusal: "cancelled" });
    expect(cancelled.finish()).toEqual({ refusal: "cancelled" });
  });
});
