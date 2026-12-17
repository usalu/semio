import { test, expect } from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json";
import budgets from "../🎛️budgets.json";
import fixture from "./🔣️retention.json";
import { retainFramesV1, scenarioBudgetsV1 } from "../🟦️.ts";

test("budgets satisfy their schema and cover a saturated release host", () => {
  const ajv = new Ajv(), valid = ajv.validate(schema, budgets);
  expect(valid, JSON.stringify(ajv.errors)).toBe(true);
  expect(scenarioBudgetsV1.frameMilliseconds).toBeGreaterThanOrEqual(120000);
  expect(scenarioBudgetsV1.fetchMilliseconds).toBeGreaterThanOrEqual(180000);
});
test("frame retention keeps convergence frames", () => {
  for (const row of fixture.cases) {
    const result = retainFramesV1(row.frames.map(kind => ({ [kind]: {} })), row.max, row.keep, budgets.droppableFrameKinds).map(frame => Object.keys(frame)[0]);
    expect(result, row.name).toEqual(row.expected);
  }
});
