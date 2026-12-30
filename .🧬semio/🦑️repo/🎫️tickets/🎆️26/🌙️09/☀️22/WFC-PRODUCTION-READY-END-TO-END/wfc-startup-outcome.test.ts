import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./wfc-startup-outcome.json" with { type: "json" };
import schema from "./wfc-startup-outcome.schema.json" with { type: "json" };
import { startupPhaseSucceeded } from "./wfc-startup-metrics.ts";

test("uncaught page errors fail startup while clean phases pass", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) expect(startupPhaseSucceeded(row.errors), row.id).toBe(row.success);
});
