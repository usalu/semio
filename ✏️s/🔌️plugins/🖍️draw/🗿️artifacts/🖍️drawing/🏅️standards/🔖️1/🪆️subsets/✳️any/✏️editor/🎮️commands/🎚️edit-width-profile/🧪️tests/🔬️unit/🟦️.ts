/** 🧪️ The width edit planner against the shared cases; `ajv` independently checks each payload against the command schema. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import { planWidthEdit } from "../../🟦️.ts";

const stops = (rows: number[][]) => rows.map(([at, left, right]) => ({ at: at!, left: left!, right: right! }));

test("edits match the shared cases", () => {
  const valid = new Ajv({ strict: false }).compile(schema);
  for (const row of fixture.cases) {
    expect(valid({ layerId: "a", ...row.edit })).toBe(true);
    const plan = () => planWidthEdit(stops(row.stops), row.edit);
    if (row.error !== undefined) { expect(plan).toThrow(row.error); continue; }
    const own = plan(), expected = stops(row.result!);
    expect(own.length).toBe(expected.length);
    expected.forEach((stop, k) => { for (const key of ["at", "left", "right"] as const) expect(own[k]![key]).toBeCloseTo(stop[key], 9); });
  }
});
