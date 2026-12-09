import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";
import { cargoMembershipReportV1, cargoMembershipUnhealableV1 } from "../🟦️.ts";

test("membership findings match the independent schema and refuse unsafe healing", () => {
  const validate = new Ajv().compile(schema);
  for (const row of cases) expect(validate(row)).toBe(true);
  expect(validate({ kind: "nameless", workspace: "." })).toBe(false);
  const report = cargoMembershipReportV1(cases as Parameters<typeof cargoMembershipReportV1>[0]);
  expect(report.findings).toEqual(cases);
  expect(cargoMembershipUnhealableV1(report.findings).map(row => row.kind)).toEqual(["nameless", "duplicate-name"]);
});
