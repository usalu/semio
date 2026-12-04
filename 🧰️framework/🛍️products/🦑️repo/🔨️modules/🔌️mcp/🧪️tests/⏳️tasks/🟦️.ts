import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";

test("the task lifecycle vectors conform to the MCP schema", () => {
  const vectors = JSON.parse(readFileSync(new URL("../🧫️fixtures/⏳️tasks.json", import.meta.url), "utf8"));
  const schema = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8"));
  const validator = new Ajv({ strict: false, formats: { "date-time": true } }).addSchema(schema);
  const verify = (definition: string, value: unknown) => validator.validate(`${schema.$id}#/$defs/${definition}`, value);
  expect(new Date(vectors.epochMs).toISOString()).toBe(vectors.task.createdAt);
  expect(verify("Task", vectors.task)).toBe(true);
  for (const [action, status] of Object.entries(vectors.outcomes)) {
    expect(verify("Task", { ...vectors.task, status }), action).toBe(true);
  }
  for (const row of vectors.retention) {
    expect(verify("TaskRequest", row.request)).toBe(true);
    expect(verify("Task", { ...vectors.task, ttl: row.ttl })).toBe(true);
    expect(Math.min(row.request.ttl || vectors.task.ttl, 86_400_000)).toBe(row.ttl);
  }
  expect(verify("Task", { ...vectors.task, ttl: 86400001 })).toBe(false);
  expect(verify("TaskRequest", { ttl: "17" })).toBe(false);
});
