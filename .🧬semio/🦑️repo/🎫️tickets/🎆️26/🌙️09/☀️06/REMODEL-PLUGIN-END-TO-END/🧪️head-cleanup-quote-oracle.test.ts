import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
const base = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🧪️tests/🧫️fixtures/";
const read = (file: string) => JSON.parse(readFileSync(new URL(base + file, import.meta.url), "utf8"));
test("SQLite checks real head release and full caller stock boundary", () => {
  const schema = read("head-cleanup-quote.schema.json"), law = read("head-cleanup-quote.json");
  expect(new Ajv({ strict: true }).validate(schema, law)).toBe(true);
  const db = new Database(":memory:");
  try {
    const query = db.query("select max(?1, ?2) as release, ?2 > ?3 as widen, ?2 <= ?4 as funded");
    for (const row of law.cases) {
      const denied = query.get(law.wrapper.release, row.snapshotBytes, law.policyRelease, row.snapshotBytes - 1) as { release: number; widen: number; funded: number };
      expect(denied).toEqual({ release: row.snapshotBytes, widen: Number(row.needsWiden), funded: 0 });
      const admitted = query.get(law.wrapper.release, row.snapshotBytes, law.policyRelease, row.snapshotBytes) as { release: number; widen: number; funded: number };
      expect(admitted.funded).toBe(1);
    }
  } finally { db.close(); }
});
