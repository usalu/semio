import {readFileSync} from "node:fs";
import {DatabaseSync} from "node:sqlite";
import assert from "node:assert/strict";
const rows=JSON.parse(readFileSync("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🧪️tests/memory-observation.json","utf8")),db=new DatabaseSync(":memory:");
try{for(const r of rows){const a=db.prepare("select case when ?1='unmeasured' then ?2 when ?1='measured' and ?3=0 then ?4 else null end expected, case when ?1='measured' and ?3=0 then ?4 else null end learned").get(r.kind,r.previous,Number(r.overlap),r.megabytes??null);assert.equal(a.expected,r.expected);assert.equal(a.learned,r.learned)}console.log("footprint fixture agrees with SQLite:",rows.length)}finally{db.close()}
