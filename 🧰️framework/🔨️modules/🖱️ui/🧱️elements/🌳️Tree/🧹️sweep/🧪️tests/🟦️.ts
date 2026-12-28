/** 🔬️ The swept row ranges; lodash independently cuts the same ranges. */
import { expect, test } from "bun:test";
import slice from "lodash/slice";
import { sweptRangeV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

for (const row of fixture.cases) test(row.name, () => {
  expect(sweptRangeV1(fixture.members, row.start, row.current)).toEqual(row.range);
  const from = fixture.members.indexOf(row.start), to = fixture.members.indexOf(row.current);
  if (to >= 0) expect(from <= to ? slice(fixture.members, from, to + 1) : slice(fixture.members, to, from + 1).reverse()).toEqual(row.range);
});
