import { test, expect } from "bun:test";
import { dsvFormat } from "d3-dsv";
import eq from "lodash/eq.js";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📤️transfer/🔣️.json";
import zero from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️stock/stock-zero-pair.json";
for (const vector of [fixture.stockPairQuote, zero]) test(`original source with availability ${vector.after}`, () => {
  const original = Buffer.from(vector.text), copy = Buffer.from(vector.text);
  expect(original.equals(copy)).toBe(true);
  expect(eq(original, original)).toBe(vector.sameOriginalIntent);
  expect(eq(original, copy)).toBe(vector.distinctOriginalIntent);
  expect(eq(original, original)).toBe(vector.pairIntentWitness);
  expect(eq(original, copy)).toBe(vector.foreignPairIntentWitness);
  expect(eq(original, null)).toBe(vector.emptyIntentWitness);
  expect(eq(original, copy)).toBe(vector.foreignSnapshotWitness);
  const delimiter = vector.text.split("\n")[0].includes(";") ? ";" : ",";
  const row = dsvFormat(delimiter).parse(vector.text)[0];
  expect(row.Id.trim()).toBe(vector.id);
  expect(Number(row.Availability.trim().replace(/^'/, ""))).toBe(vector.after);
});
