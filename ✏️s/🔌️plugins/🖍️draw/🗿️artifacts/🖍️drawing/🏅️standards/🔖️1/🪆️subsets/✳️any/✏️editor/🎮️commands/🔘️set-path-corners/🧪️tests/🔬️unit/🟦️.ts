/** 🧪️ The corner planner against the shared cases; `ajv` independently checks each payload against the command schema. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import { planPathCorners } from "../../🟦️.ts";

const corners = (rows: number[][]) => rows.map(([index, radius]) => ({ index: index!, radius: radius! }));

test("plans match the shared cases", () => {
  const valid = new Ajv({ strict: false }).compile(schema);
  for (const row of fixture.cases) {
    expect(valid({ layerId: "a", radius: row.radius, ...(row.index === null ? {} : { index: row.index }) })).toBe(row.radius >= 0);
    const plan = () => planPathCorners(fixture.square as never, corners(row.current), row.index, row.radius);
    if (row.error !== undefined) expect(plan).toThrow(row.error);
    else expect(plan()).toEqual(row.result === null ? null : corners(row.result!));
  }
});
