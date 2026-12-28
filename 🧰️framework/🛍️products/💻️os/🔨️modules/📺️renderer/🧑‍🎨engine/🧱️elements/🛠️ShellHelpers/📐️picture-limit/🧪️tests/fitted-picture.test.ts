/** 📐️ A fitted picture uses positive integral sides within its pixel budget. */
import { expect, test } from "bun:test";
import { fittedPictureSizeV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/fitted-picture.json" with { type: "json" };

for (const { width, height, maximumPixels, fitted } of fixture) {
  test(`${width} × ${height} fits ${maximumPixels} pixels`, () => {
    const actual = fittedPictureSizeV1(width, height, maximumPixels);
    expect(actual).toEqual(fitted);
    expect(actual.width * actual.height).toBeLessThanOrEqual(maximumPixels);
  });
}
