import { expect, test } from "bun:test";
import Decimal from "decimal.js";
import { readFileSync } from "node:fs";
const path = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🛰️provisional-view/🔢️sampling.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
test("neutral boundary fixture agrees with decimal arithmetic", () => {
 for (const row of fixture.cases) {
  const limit = row.kind === "points" ? 4096 : 256;
  expect(row.outputCount).toBe(Math.min(row.inputCount, limit));
  for (const probe of row.probes) {
   const expected = row.outputCount > 1 ? new Decimal(probe.output).mul(row.inputCount - 1).div(row.outputCount - 1).floor().toNumber() : 0;
   expect(probe.input).toBe(expected);
  }
 }
});
