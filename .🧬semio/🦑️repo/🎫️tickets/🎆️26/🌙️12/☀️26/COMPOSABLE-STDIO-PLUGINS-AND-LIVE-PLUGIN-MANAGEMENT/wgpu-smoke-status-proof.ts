import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import { memberStatusMatches } from "./wgpu-smoke-status";
const cases = [
  ["Install", null, "Install", "Available", true],
  ["Reload", null, "Install", "Available", false],
  ["Install", "Example · Available", "Install", "Available", true],
  ["Install", "Example · loaded", "Install", "Available", false],
  ["Reload", "Example · 1.0 · loaded", "Reload", "loaded", true],
  [null, null, "Install", "Available", false],
] as const;
const db = new Database(":memory:");
try {
  const oracle = db.query("SELECT CASE WHEN ?1 = ?3 AND (?2 IS NULL OR substr(?2, -length(?4) - 3) = ' · ' || ?4) THEN 1 ELSE 0 END AS matched");
  for (const [hub, local, action, status, expected] of cases) {
    assert.equal(memberStatusMatches(hub, local, action, status), expected);
    assert.equal((oracle.get(hub, local, action, status) as { matched: number }).matched === 1, expected);
  }
  console.log("Six member status cases match the SQLite oracle");
} finally { db.close(); }
