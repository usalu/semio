import {Database} from "bun:sqlite";
import {expect, test} from "bun:test";
import Ajv from "ajv";
import {type Check, verdict} from "./lib.ts";
import {finishScenarioEvidence} from "./scenario-evidence.ts";
import cases from "./scenario-evidence-cases.json";

const outcomes = {type: "array", items: {enum: ["pass", "FAIL", "missing"]}};
const validate = new Ajv().compile({
  type: "array", minItems: 1, items: {
    type: "object", additionalProperties: false,
    required: ["label", "checks", "escape", "crashed", "expected"],
    properties: {
      label: {type: "string", minLength: 1}, checks: outcomes,
      escape: {enum: ["normal", "crash", "error"]}, crashed: {type: "boolean"}, expected: outcomes,
    },
  },
});

test("acceptance lifecycle cases match the neutral fixture", () => expect(validate(cases)).toBe(true));
for (const row of cases) test(row.label, async () => {
  const prior: Check = {scenario: "prior", id: "prior", detail: "", ok: true};
  const checks: Check[] = [prior, ...row.checks.map((status, index) => ({
    scenario: "tested", id: "check-" + index, detail: "", ok: status === "pass", missing: status === "missing",
  }))];
  let crashed = row.crashed;
  let escaped = false;
  await finishScenarioEvidence({
    page: {keyboard: {async press(key: string) {
      expect(key).toBe("Escape");
      escaped = true;
      if (row.escape === "crash") crashed = true;
      if (row.escape !== "normal") throw Error("keyboard request rejected");
    }}},
    check(id, ok) {
      checks.push({scenario: "tested", id, detail: "", ok: Boolean(ok)});
      return Boolean(ok);
    },
  }, checks, "tested", () => crashed);
  expect(escaped).toBe(!row.crashed);
  const database = new Database(":memory:");
  try {
    const {extra} = database.query(`
      SELECT CASE
        WHEN ($crashed = 1 OR $escape = 'crash')
          AND NOT EXISTS (SELECT 1 FROM json_each($checks) WHERE value = 'FAIL') THEN 'FAIL'
        WHEN NOT ($crashed = 1 OR $escape = 'crash')
          AND json_array_length($checks) = 0 THEN 'FAIL'
        ELSE NULL
      END AS extra
    `).get({$crashed: Number(row.crashed), $escape: row.escape, $checks: JSON.stringify(row.checks)}) as {extra: "FAIL" | null};
    expect(extra ? [...row.checks, extra] : row.checks).toEqual(row.expected);
  } finally { database.close(); }
  expect(checks.slice(1).map(verdict)).toEqual(row.expected);
});
