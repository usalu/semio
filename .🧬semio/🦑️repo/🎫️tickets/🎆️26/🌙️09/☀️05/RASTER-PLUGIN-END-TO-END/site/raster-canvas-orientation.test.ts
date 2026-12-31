import { expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "./raster-canvas-orientation.json" with { type: "json" };
import schema from "./raster-canvas-orientation.schema.json" with { type: "json" };
import { canvasOrientationPixelsV1 } from "./raster-canvas-orientation-gate.ts";
import { rasterReleaseScenarioNamesV1 } from "./raster-release-browser.ts";

test("the release requires whole-canvas orientation and exact history", () => {
  expect(rasterReleaseScenarioNamesV1(true).filter(name => name === "Canvas rotation, flips and exact history")).toHaveLength(1);
});

test("whole-canvas orientation fixture and merged layers match independent Sharp output", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  expect(new Set(fixture.cases.map(row => row.action)).size).toBe(5);
  const base = canvasOrientationPixelsV1(fixture.base);
  const top = canvasOrientationPixelsV1(fixture.top);
  const combined = canvasOrientationPixelsV1(fixture.combined);
  expect(await sharp(base.data, { raw: base.info })
    .composite([{ input: top.data, raw: top.info, left: fixture.origin.x, top: fixture.origin.y }]).raw().toBuffer()).toEqual(combined.data);
  const sharpOps = new Map([
    ["rotateClockwise", (image: sharp.Sharp) => image.rotate(90)],
    ["rotateCounterclockwise", (image: sharp.Sharp) => image.rotate(270)],
    ["rotate180", (image: sharp.Sharp) => image.rotate(180)],
    ["flipHorizontal", (image: sharp.Sharp) => image.flop()],
    ["flipVertical", (image: sharp.Sharp) => image.flip()],
  ]);
  for (const row of fixture.cases) {
    const expected = canvasOrientationPixelsV1(row.pixels);
    const transform = sharpOps.get(row.action);
    expect(transform).toBeDefined();
    const actual = await transform!(sharp(combined.data, { raw: combined.info })).raw().toBuffer({ resolveWithObject: true });
    expect(actual.data).toEqual(expected.data);
    expect([actual.info.width, actual.info.height, actual.info.channels]).toEqual([expected.info.width, expected.info.height, 4]);
  }
});
