import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";

test("construction grant distinguishes remaining turn stock from impossible demand", () => {
  const law = JSON.parse(readFileSync(resolve(import.meta.dir, "🔣️.json"), "utf8"));
  const schema = JSON.parse(readFileSync(resolve(import.meta.dir, "📐️.json"), "utf8"));
  expect(new Ajv({ strict: true }).compile(schema)(law)).toBe(true);
  const db = new Database(":memory:");
  try {
    const remaining = db.query("SELECT max(0, ? - ?) AS value");
    const admits = db.query("SELECT ? > 0 AND ? >= ? AND ? >= ? AND ? >= ? AND ? >= ? AS value");
    for (const row of law.cases) {
      const actual = row.spent.map((spent: number, index: number) => (remaining.get(row.original[index], spent) as { value: number }).value).concat(row.original[4]);
      expect(actual).toEqual(row.remaining);
      const [items, copy, capacity, release, depth] = row.original;
      const [copyDemand, capacityDemand, releaseDemand, depthDemand] = row.demand;
      const accepted = (admits.get(items, copy, copyDemand, capacity, capacityDemand, release, releaseDemand, depth, depthDemand) as { value: number }).value;
      expect(accepted ? "grant" : "ownership-limit").toBe(row.outcome);
      if (!accepted) {
        const excess = ([["copy bytes", copyDemand, copy], ["capacity bytes", capacityDemand, capacity], ["release bytes", releaseDemand, release], ["depth", depthDemand, depth]] as const).find(([, demanded, granted]) => demanded > granted) ?? ["items", 1, items];
        expect(row.refusal).toBe(`native construction exceeds original Job grant: ${excess[0]} demanded ${excess[1]}, granted ${excess[2]}`);
      }
    }
  } finally { db.close(); }
});
