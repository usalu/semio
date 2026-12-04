import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("cursor action vectors match independent clamping arithmetic", () => {
  const cases = JSON.parse(readFileSync(new URL("cursor-actions.json", import.meta.url), "utf8"));
  const schema = { type: "array", minItems: 8, items: { type: "object", additionalProperties: false, required: ["action", "args", "expected"], properties: { action: { enum: ["setCursor", "stepCursor", "stepCursorBack", "stepCursorForward"] }, args: { type: "object", additionalProperties: false, properties: { value: { type: "integer" }, delta: { type: "integer" } } }, expected: { enum: ["0", "1", "3", "end", "end-1"] } } } };
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
  for (const end of [3, 5, 37]) {
    let cursor = end;
    for (const row of cases) {
      const delta = row.action === "stepCursorBack" ? -1 : row.action === "stepCursorForward" ? 1 : row.args.delta;
      cursor = Math.max(0, Math.min(end, row.action === "setCursor" ? row.args.value : cursor + delta));
      const expected = row.expected === "end" ? end : row.expected === "end-1" ? end - 1 : Number(row.expected);
      expect(cursor).toBe(expected);
    }
  }
});
