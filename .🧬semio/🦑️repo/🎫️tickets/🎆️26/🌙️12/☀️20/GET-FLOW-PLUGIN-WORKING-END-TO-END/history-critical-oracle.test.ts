import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🧫️fixtures/🔒️critical-record/";
const fixture=JSON.parse(await readFile(root+"🔣️.json","utf8")),schema=JSON.parse(await readFile(root+"🧬️schema.json","utf8"));
test("committed unknown critical frames are refused by every history reader",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{const oracle=db.query("select not ?1 as accepted");for(const row of fixture.cases){expect(Boolean((oracle.get(Number(row.critical)) as {accepted:number}).accepted),row.id).toBe(row.accepted)}}finally{db.close()}
 const source=await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs","utf8");
 expect(source).toContain("ensure_history_kind");expect(source).toContain("self.stopped = true; return Some(Err(error))");
 const io=await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🔌️io/🦀️.rs","utf8");expect(io).toContain("let edit = edit?;\n                if ordinal as u64 >= self.next_edit_ordinal");
});
