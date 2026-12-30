/** 🔤️ The browser's own German collation files the neutral names in the same order. */
import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

test("the neutral names are in dictionary order", () => {
  expect(fixture.dictionary.toReversed().sort(new Intl.Collator("de").compare)).toEqual(fixture.dictionary);
});
