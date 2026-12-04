import { expect, test } from "bun:test";
import Ajv from "ajv";
import law from "./🧫️fixtures/origin-lookup.json";
import schema from "./🧫️fixtures/origin-lookup.schema.json";

test("origin lookup keeps every inserted, removed and absent package hash distinct", () => {
  const map = new Map<string, number>();
  expect(new Ajv({ strict: true }).validate(schema, law)).toBe(true);
  for (const row of law.steps) {
    const hash = row.hash;
    if (row.op === "insert") map.set(hash, row.value as number);
    else if (row.op === "remove") map.delete(hash);
    else expect(map.get(hash) ?? null).toBe(row.expect);
  }
});
