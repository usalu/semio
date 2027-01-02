import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./name-stage-body-cases.json" with { type: "json" };

test("selected Name readiness agrees with the independent SQLite comparison", () => {
  const db = new Database(":memory:");
  try {
    const changed = db.query<{ ready: number }, [string | null, string | null]>("SELECT ?1 IS NOT ?2 AS ready");
    for (const row of fixture.readiness) expect(changed.get(row.name, row.baseline === "Unset" ? null : "Demo Wall")?.ready === 1).toBe(row.ready);
  } finally { db.close(); }
});
