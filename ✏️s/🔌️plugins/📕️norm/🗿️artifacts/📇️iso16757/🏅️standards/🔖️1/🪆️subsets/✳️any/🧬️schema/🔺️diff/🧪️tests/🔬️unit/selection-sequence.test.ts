import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { parseIso16757SelectionConstraintsRows } from "../../🟦️.ts";
import diffSchema from "../../🔣️.json";
import snapshotSchema from "../../../📸️snapshot/🔣️.json";
import vectors from "./selection-sequence.json";

test("ISO selection edits preserve ordered identity guards in SQLite", () => {
  const oracle = semioSchemaAjvV1({ strict: false }).addSchema(snapshotSchema).addSchema(diffSchema);
  const validate = oracle.getSchema(diffSchema.$id + "#/$defs/Iso16757SelectionConstraintsRows")!;
  for (const vector of vectors) {
    const delta = { steps: vector.steps };
    expect(validate(delta), vector.name + " " + JSON.stringify(validate.errors)).toBe(true);
    const parsed = parseIso16757SelectionConstraintsRows(delta);
    expect(parsed, vector.name).toEqual(delta);
    const db = new Database(":memory:");
    try {
      db.run("CREATE TABLE row_at (position INTEGER NOT NULL, id TEXT NOT NULL)");
      for (const [position, id] of vector.base.entries()) db.run("INSERT INTO row_at VALUES (?, ?)", [position, id]);
      const apply = db.transaction(() => {
        for (const step of parsed.steps) {
          if (step.inserted) {
            const { index, row } = step.inserted;
            const result = db.query("SELECT ? <> '' AND ? <= count(*) AND count(CASE WHEN id = ? THEN 1 END) = 0 AS valid FROM row_at").get(row.id, index, row.id) as { valid: number };
            if (!result.valid) throw new Error("invalid insertion");
            db.run("UPDATE row_at SET position = position + 1 WHERE position >= ?", [index]);
            db.run("INSERT INTO row_at VALUES (?, ?)", [index, row.id]);
          } else {
            const { index, expectedId } = step.removed;
            const result = db.query("SELECT count(*) = 1 AND min(position) = ? AS valid FROM row_at WHERE id = ? AND id <> ''").get(index, expectedId) as { valid: number };
            if (!result.valid) throw new Error("stale removal");
            db.run("DELETE FROM row_at WHERE position = ?", [index]);
            db.run("UPDATE row_at SET position = position - 1 WHERE position > ?", [index]);
          }
        }
      });
      if (vector.expected === null) expect(apply, vector.name).toThrow();
      else apply();
      const actual = db.query<{ id: string }, []>("SELECT id FROM row_at ORDER BY position").all().map(row => row.id);
      expect(actual, vector.name).toEqual(vector.expected ?? vector.base);
    } finally {
      db.close();
    }
  }
  for (const invalid of [{ removed: [0], inserted: [] }, { steps: [{ removed: null, inserted: null }] }, { steps: [{ removed: { index: 0, expectedId: "" }, inserted: null }] }]) {
    expect(validate(invalid)).toBe(false);
    expect(() => parseIso16757SelectionConstraintsRows(invalid)).toThrow();
  }
});
