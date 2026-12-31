import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./omitted-glb.json";

test("SQLite independently projects Add provenance and restores its inverse", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE state (omitted INTEGER NOT NULL CHECK (omitted IN (0, 1)))");
    for (const row of cases) {
      db.run("DELETE FROM state");
      db.run("INSERT INTO state VALUES (?)", [Number(row.base)]);
      db.run("UPDATE state SET omitted = omitted OR ?", [Number(row.source)]);
      expect(db.query<{ omitted: number }, []>("SELECT omitted FROM state").get()?.omitted).toBe(Number(row.expected));
      db.run("UPDATE state SET omitted = ?", [Number(row.base)]);
      expect(db.query<{ omitted: number }, []>("SELECT omitted FROM state").get()?.omitted).toBe(Number(row.base));
    }
  } finally { db.close(); }
});
