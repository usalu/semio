import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("./codec-deadline-fixture.json", import.meta.url), "utf8"));
const source = readFileSync(new URL("./🦀️.rs", import.meta.url), "utf8");
test("codec deadline vectors use an absolute bounded runtime clock", () => {
  const schema = { type: "object", required: ["cases"], additionalProperties: false, properties: {
    cases: { type: "array", items: { type: "object", required: ["id", "now", "wall", "deadline"], additionalProperties: false,
      properties: { id: { type: "string" }, now: { type: "integer", minimum: 0 }, wall: { type: "integer", minimum: 0 }, deadline: { type: "integer", minimum: 0 } } } }
  } };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) expect(row.now + row.wall).toBe(row.deadline);
  expect(source).toContain("self_issued_budget(1, clock,");
  expect(source).toContain("scoped_codec_budget(scope)");
  expect(source).toContain("budget.retained.work.absolute_deadline_us = budget.deadline_us");
});
