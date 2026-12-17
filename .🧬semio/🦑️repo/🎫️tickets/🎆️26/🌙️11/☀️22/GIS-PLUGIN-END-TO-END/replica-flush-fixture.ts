import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const root = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon";
const rows = JSON.parse(readFileSync(`${root}/🧪️tests/flush-deadlines.json`, "utf8"));
const db = new Database(":memory:");
const oracle = db.query("SELECT CASE WHEN ?1 = 0 AND ?2 > 0 THEN ?3 + ?5 ELSE ?4 END AS deadline");
for (const row of rows) if ((oracle.get(row.queued, row.added, row.now, row.deadline, row.delay) as { deadline: number }).deadline !== row.expected) throw Error("deadline fixture disagrees with SQLite");
db.close();
console.log(`SQLite validates ${rows.length} flush deadline vectors.`);
