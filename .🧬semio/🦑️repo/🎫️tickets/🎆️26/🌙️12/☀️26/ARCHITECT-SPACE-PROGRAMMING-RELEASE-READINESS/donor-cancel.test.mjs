import { readFile } from "node:fs/promises";
import { test, expect } from "bun:test";
import Ajv from "ajv";
const cases = JSON.parse(await readFile(new URL("./donor-cancel.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("./donor-cancel.schema.json", import.meta.url), "utf8"));
test("cancelled construction preserves exactly one original owner", () => {
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
  for (const row of cases) { expect(Number(row.frame) + Number(row.donor)).toBe(1); expect(row.donor).toBe(row.stage === "candidate"); }
});
