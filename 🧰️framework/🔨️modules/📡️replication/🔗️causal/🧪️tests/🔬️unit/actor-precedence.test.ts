import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../🧫️fixtures/🔣️actor-precedence.json";

test("envelope actor precedence agrees with SQLite", () => {
  const db = new Database(":memory:");
  try {
    const select = db.query("SELECT coalesce(?1, ?2, ?3, 'unknown') AS actor");
    for (const row of fixture.cases) expect((select.get(row.metadata,row.operation,row.edit) as {actor:string}).actor).toBe(row.expected);
  } finally { db.close(); }
});
