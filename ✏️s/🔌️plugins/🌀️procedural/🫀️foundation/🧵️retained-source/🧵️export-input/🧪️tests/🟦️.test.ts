import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "./🔣️.schema.json" with { type: "json" };

test("revision evidence cases follow the independent admission oracle", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  expect(validate(fixture)).toBe(true);
  for (const row of fixture.cases) {
    const eligible = row.startedStore === row.finishedStore && row.finishedStore === row.requestStore && row.confirmed && row.startedHop === row.finishedHop && row.startedGeneration === row.finishedGeneration && row.startedRun === row.finishedRun && row.started === row.finished && row.finished === row.request && !row.provisional && row.inFlight === 0 && !row.failed;
    expect(eligible).toBe(row.expect);
    const sameSource = row.startedStore === row.finishedStore && row.finishedStore === row.requestStore && row.confirmed && row.startedHop === row.finishedHop && row.startedGeneration === row.finishedGeneration && row.startedRun === row.finishedRun && row.started === row.finished && row.finished === row.request && !row.provisional && row.inFlight === 0;
    expect(sameSource && row.failed).toBe(row.expectFailed);
  }
  expect(validate({ cases: [{ ...fixture.cases[0], inFlight: -1 }] })).toBe(false);
});
