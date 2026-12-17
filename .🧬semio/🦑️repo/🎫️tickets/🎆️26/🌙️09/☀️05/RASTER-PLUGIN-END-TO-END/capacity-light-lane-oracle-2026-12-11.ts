import { Database } from "bun:sqlite";
import { strict as assert } from "node:assert";
const cases = await Bun.file("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/light-lane.json").json();
const db = new Database(":memory:");
const query = db.query(`SELECT (?7 BETWEEN ?8 AND ?9) AND ?2 >= ?4 AND ((?1 IN ('fits','reduced','override','light-lane') AND ?2 = ?3) OR ((NOT ?5 OR ?6) AND ?1 IN ('shrunk','light-lane') AND ?2 < ?3)) AS accepted`);
for (const row of cases) {
 const result = query.get(row.reason,row.memory,row.wanted,row.minimum,Number(row.retained),Number(row.graph),row.jobs,row.minJobs,row.maxJobs) as {accepted:number};
 assert.equal(Boolean(result.accepted),row.admit,row.name);
}
console.log("Capacity light-lane SQLite oracle passed", cases.length);
