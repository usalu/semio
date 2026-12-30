import { readFile } from "node:fs/promises";
import { test, expect } from "bun:test";
import Ajv from "ajv";
const cases = JSON.parse(await readFile(new URL("./scoped-page-close.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("./scoped-page-close.schema.json", import.meta.url), "utf8"));
test("only withdrawn or completed scoped requests authorize receiver closure", () => {
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
  for (const row of cases) {
    const outcome = row.queue === "queued" ? "withdrawn" : row.receipt ? "settled" : "inFlight";
    expect(row.outcome).toBe(outcome);
    expect(row.permit).toBe(outcome !== "inFlight");
  }
});
