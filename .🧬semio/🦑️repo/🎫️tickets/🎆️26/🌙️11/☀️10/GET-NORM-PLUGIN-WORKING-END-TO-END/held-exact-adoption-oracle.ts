import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {Database} from "bun:sqlite";
const base=import.meta.dir+"/",cases=JSON.parse(readFileSync(base+"held-exact-adoption.json","utf8")).cases,schema=JSON.parse(readFileSync(base+"held-exact-adoption.schema.json","utf8"));
const db=new Database(":memory:");try{const q=db.query("SELECT (?1 AND ?2 AND ?3 AND ?4 AND ?5 AND ?6 AND ?7 AND ?8) AS accepted");for(const row of cases){assert.deepEqual(Object.keys(row).sort(),[...schema.properties.cases.items.required].sort());const values=[row.issued,row.live,row.control,row.cut,row.overlay,row.selection,row.before,row.after];assert.ok(values.every(value=>typeof value==='boolean'));assert.equal(Boolean((q.get(...values.map(Number)) as {accepted:number}).accepted),row.accept,row.id)}console.log("Validated "+cases.length+" held exact adoption design rows with SQLite.")}finally{db.close()}
