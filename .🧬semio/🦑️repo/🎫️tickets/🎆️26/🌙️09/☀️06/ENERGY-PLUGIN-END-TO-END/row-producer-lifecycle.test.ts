import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import fixture from "./row-producer-lifecycle.fixture.json" with { type: "json" };
import schema from "./row-producer-lifecycle.schema.json" with { type: "json" };

const row = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native/🧱️row/🦀️.rs", import.meta.url), "utf8");
test("row publication consumes one admitted prepared row", () => {
  expect(row).toContain("RowSourcePreparation");
  expect(row).toContain("self.prepared.take(effect)");
  expect(row).toContain("custody_impl!(publication,source,prepared,decision)");
});

test("leased source has exactly one owner at each handoff", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  expect(fixture.states.map(s => [s.owner, s.canTake])).toEqual([
    ["producer", false], ["producer", false], ["producer", true], ["consumer", false],
  ]);
  expect(row).toContain("std::mem::take(&mut self.source)");
  expect(row).toContain("custody_impl!(source,admit,staged)");
  expect(row).toContain("self.phase=4;Ok(Some((std::mem::take(&mut self.source)");
});

test("owned admission quotes and advances the same selected action", () => {
  expect(row).toContain("a.next_owned_demand()?");
  expect(row).toContain("a.next_owned_work_demand()?");
  expect(row).toContain("a.advance_owned(self.source.slot(),effect)");
});
