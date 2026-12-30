import { readFile } from "node:fs/promises";
import { test, expect } from "bun:test";
import Ajv from "ajv";
const cases = JSON.parse(await readFile(new URL("./receiver-work.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("./receiver-work.schema.json", import.meta.url), "utf8"));
test("receiver ownership moves require original work", () => {
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
  for (const row of cases) { expect(row.progress).toBe(row.funded); expect(row.minimumWork).toBe(Number(row.funded)); }
});
