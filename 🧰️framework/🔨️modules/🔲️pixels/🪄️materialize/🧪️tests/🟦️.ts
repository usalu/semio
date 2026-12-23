/** 🧪️ The expected ids and roots of the materialization fixture, computed from whole images: the TypeScript pixel kernels
 * apply each step, `sharp` repeats the geometry and `@noble/hashes` addresses the intents. */
import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";
import { addedChain, chain, gapChain, selectedChain } from "./🔮️oracle/🟦️.ts";

test("every step of the fixture chain has the expected id, extent and root", async () => {
  expect(await chain(fixture)).toEqual(fixture.expected);
});

test("every selection-limited edit of the fixture has the expected id, extent and root", async () => {
  expect(await selectedChain(fixture)).toEqual(fixture.expectedSelected);
});

test("every resize, transform, effect and retouch edit of the fixture has the expected id, extent and root", async () => {
  expect(await addedChain(fixture)).toEqual(fixture.expectedAdded);
});

test("every split and long stroke, mask edit, pixel write and blank layer of the fixture has the expected id, extent and root", async () => {
  expect(await gapChain(fixture)).toEqual(fixture.expectedGaps);
}, 60_000);
