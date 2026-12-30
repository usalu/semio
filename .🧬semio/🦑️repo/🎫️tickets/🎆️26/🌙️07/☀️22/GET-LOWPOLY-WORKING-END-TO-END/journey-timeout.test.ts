import { expect, test } from "bun:test";
import { journeyTimeoutMs } from "./journey-timeout.ts";
import Ajv from "ajv";
import cases from "./journey-timeout.json";

test("an explicit case budget applies only to its named journey", () => {
  const valid = new Ajv().compile({ type: "array", items: { type: "object", required: ["name", "fallback", "expected"], properties: { name: { type: "string" }, fallback: { type: "integer" }, override: { type: "string" }, expected: { type: "integer" } }, additionalProperties: false } });
  expect(valid(cases)).toBe(true);
  for (const row of cases) expect(journeyTimeoutMs(row.name, row.fallback, row.override)).toBe(row.expected);
  expect(() => journeyTimeoutMs("boot", 240_000, "perf-import-100k:0")).toThrow();
  expect(() => journeyTimeoutMs("boot", 240_000, "perf-import-100k:bad")).toThrow();
});
