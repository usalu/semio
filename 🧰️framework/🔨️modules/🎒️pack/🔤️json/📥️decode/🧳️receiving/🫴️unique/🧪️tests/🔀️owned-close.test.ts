import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️owned-close.json";

test("SQLite selects one authenticated JSON close route", () => {
  const db = new Database(":memory:");
  try {
    const route = db.query("SELECT CASE WHEN ?1 AND ?2 THEN 'refuseOverlap' WHEN ?1 THEN 'receiver' WHEN ?2 AND NOT ?3 THEN 'refuseOwner' WHEN ?2 THEN 'recoverOwned' ELSE 'beginOwned' END AS action");
    for (const row of fixture.cases) expect(route.get(Number(row.receiverPending), Number(row.ownedPending), Number(row.sameOwner))).toEqual({ action: row.action });
  } finally { db.close(); }
});
