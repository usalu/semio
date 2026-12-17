import { Database } from "bun:sqlite";
import { strict as assert } from "node:assert";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
const rows=await Bun.file(root+"🧪️tests/🔬️wgpu-renderer-async-boundary/🧭️source-readers-and-frame-input-laws/close-snapshot-gate.json").json();
const sql=new Database(":memory:").query("SELECT (?1 AND NOT ?2 AND NOT ?3) AS suppress");
for(const row of rows){const result=sql.get(+row.occupied,+row.fault,+row.runtime_fault) as {suppress:number};assert.equal(Boolean(result.suppress),row.suppress,row.name);}
console.log("Close snapshot gate SQLite oracle passed",rows.length);
