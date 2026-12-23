/** 🪛️ The layer stack rows. */
import { expect, test } from "bun:test";
import { previewStack } from "../🪟️layers/🟦️.ts";
import stacks from "./🧫️fixtures/🪟️stacks.json";

for (const row of stacks) test(`preview stack: ${row.name}`, () => {
  expect(previewStack(JSON.stringify({ layers: row.layers }), row.edit)).toEqual(row.expected);
});
