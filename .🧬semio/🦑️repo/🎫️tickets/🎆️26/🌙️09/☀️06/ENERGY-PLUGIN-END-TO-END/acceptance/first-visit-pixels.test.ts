import {expect, test} from "bun:test";
import sortBy from "lodash/sortBy.js";
import {PNG} from "pngjs";
import {visibleFirstVisitPixels} from "./first-visit-frame.ts";
import fixture from "./first-visit-pixels.json";

test.each(fixture.cases)("first visit pixels $name", row => {
  const {width, height} = fixture, image = new PNG({width, height});
  const pixels = Array.from({length: width * height}, (_, index) => index < row.count ? row.building : row.sky);
  for (const [index, color] of pixels.entries()) image.data.set(color, index * 4);
  const opaque = pixels.filter(color => color[3] === 255);
  const ignored = Math.ceil(opaque.length * 0.02) - 1;
  const oracle = [0, 1, 2].some(channel => {
    const values = sortBy(opaque.map(color => color[channel]!));
    return values[values.length - 1 - ignored]! - values[ignored]! >= 12;
  });
  const captured = PNG.sync.read(PNG.sync.write(image));
  expect(oracle).toBe(row.visible);
  expect(visibleFirstVisitPixels(captured)).toBe(row.visible);
});
