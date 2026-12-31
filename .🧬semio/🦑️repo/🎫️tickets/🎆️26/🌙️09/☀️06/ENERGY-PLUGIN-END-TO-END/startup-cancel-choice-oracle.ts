import {Database} from "bun:sqlite";
import {strict as assert} from "node:assert";
const rows=await Bun.file(new URL("./startup-cancel-choice.fixture.json",import.meta.url)).json();const db=new Database(":memory:");
try{const select=db.query("SELECT (NOT ?1 AND ?2 AND (?3 OR ?4)) AS stalled");for(const row of rows){const result=select.get(+row.aborted,+row.opened,+row.failed,+row.proven) as {stalled:number};assert.equal(Boolean(result.stalled),row.stalled)}}finally{db.close()}
const source=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx").text();
assert.ok(source.includes("const rescue = !signal.aborted && opened !== null"));assert.ok(source.includes("stalled: !signal.aborted && rescue ? opened ?? undefined : undefined"));
console.log(`PASS ${rows.length} neutral cancellation/refusal cases and current shell guard`);
