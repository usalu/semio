import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const rows = JSON.parse(readFileSync("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-engine-unit/🎭️scene-host-overlay-body-and-frame-laws/🔣️raster-progress.json", "utf8"));
const db = new Database(":memory:");
db.run("CREATE TABLE observations (idx INTEGER, sample TEXT, expected INTEGER)");
const insert = db.query("INSERT INTO observations VALUES (?, ?, ?)");
rows.forEach((v: any, i: number) => insert.run(i, JSON.stringify([v.stage, v.generation, v.completed, v.total, v.done]), Number(v.changed)));
const observed = db.query("SELECT idx, expected, CASE WHEN idx=0 THEN 0 WHEN sample IS NOT LAG(sample) OVER (ORDER BY idx) THEN 1 ELSE 0 END AS changed FROM observations ORDER BY idx").all() as { expected: number; changed: number }[];
if (observed.some(row => row.changed !== row.expected)) throw Error(JSON.stringify(observed));
console.log(`SQLite oracle passed ${observed.length} rows`);
