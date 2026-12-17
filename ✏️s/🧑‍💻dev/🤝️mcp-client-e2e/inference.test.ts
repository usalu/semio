import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { SPECIFIC_MCP_CLIENT_E2E_PINS_V1 as pins } from "./🟦️.ts";
import crossing from "./wire-reserve.json";
import descriptor from "../../../🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🔣️.json";
import fixture from "../../../🌎️hub/🧩️compositions/🀄️wfc/🧪️tests/📦️inference-wiring/🔣️.json";

test("the published WFC component exposes the pinned service and every declared solver contract", () => {
  const services = descriptor.contributions.inferenceServices;
  const database = new Database(":memory:");
  try {
    const contracts = database.query("SELECT value ->> 'owner' AS owner, value ->> 'artifactKind' AS kind, value ->> 'inferenceSchema' AS service, value ->> '$.payload.payloadSchemaId' AS payload FROM json_each(?) ORDER BY service");
    const rows = contracts.all(JSON.stringify(services));
    const expected = fixture.routes.map(row => ({ owner: fixture.owner, ...row })).sort((a,b) => a.service.localeCompare(b.service));
    expect(rows).toEqual(expected);
    expect(services.filter(row => row.owner === pins.inferencePluginId && row.artifactKind === pins.inferenceArtifactKind && row.inferenceSchema === pins.inferenceSchema)).toHaveLength(1);
  } finally {
    database.close();
  }
});

test("the bitmap solve can still return a guest header after advancing the job", () => {
  expect(pins.inferenceSchema).toBe(crossing.step);
  const database = new Database(":memory:");
  try {
    const minimum = database.query<{ amount: number }, [number, number, number]>("SELECT ?1 - ?2 + ?3 AS amount");
    for (const { issued, remaining } of crossing.samples) {
      for (const axis of Object.keys(crossing.required) as (keyof typeof crossing.required)[]) {
        const row = minimum.get(issued[axis], remaining[axis], crossing.required[axis]);
        const needed = issued[axis] - remaining[axis] + crossing.required[axis];
        expect(row?.amount).toBe(needed);
        expect(pins.inferenceLimits.retainedPolicy[axis]).toBeGreaterThanOrEqual(needed);
      }
    }
  } finally {
    database.close();
  }
});
