import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const rows = JSON.parse(readFileSync(new URL("./wgpu-canvas-capability.json", import.meta.url), "utf8")).cases;
const db = new Database(":memory:");
const query = db.query("SELECT CASE WHEN ? IN ('pan','wheel','terminal') THEN 1 ELSE ? END AS allowed");
for (const row of rows) {
  const actual = Boolean(query.get(row.operation, Number(row.edit)).allowed);
  if (actual !== row.allowed) throw new Error(row.name);
}
console.log(`${rows.length} capability cases passed SQLite`);
