import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { compareOriginalPixels } from "./media.mjs";
const { reference, palette } = JSON.parse(readFileSync(new URL("./original-raster.fixture.json", import.meta.url)));

test("source colors must appear at their authored positions", () => {
  const expected = Uint8Array.from(reference), actual = Uint8Array.from(reference);
  actual.set([255, 255, 255, 255], actual.length - 4);
  assert.deepEqual(compareOriginalPixels(expected, actual, palette), [{ expected: 4, matched: 4 }, { expected: 4, matched: 4 }]);
  const placeholder = Uint8Array.from(actual);
  for (let i = 0; i < 32; i += 4) placeholder.set([128, 128, 128, 255], i);
  assert.throws(() => compareOriginalPixels(expected, placeholder, palette), /authored position/);
  const swapped = Uint8Array.from(actual);
  swapped.set(actual.subarray(16, 32), 0); swapped.set(actual.subarray(0, 16), 16);
  assert.throws(() => compareOriginalPixels(expected, swapped, palette), /authored position/);
  assert.throws(() => compareOriginalPixels(expected, actual.subarray(4), palette), /dimensions/);
});
