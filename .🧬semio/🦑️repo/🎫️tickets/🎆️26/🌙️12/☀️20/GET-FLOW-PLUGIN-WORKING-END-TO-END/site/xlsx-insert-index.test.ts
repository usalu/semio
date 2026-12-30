import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
const base="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/";
test("worksheet insert keeps physical insertion index distinct from part ordinal",async()=>{
 const rows=JSON.parse(await readFile(base+"worksheet-insert-inventory.json","utf8")),valid=rows.find((x:{expected:boolean})=>x.expected);
 const db=new Database(":memory:");
 try{const oracle=db.query("select json_extract(?,?) partIndex,json_extract(?,?) partOrdinal").get(JSON.stringify(valid),"$.partIndex",JSON.stringify(valid),"$.partOrdinal") as {partIndex:number;partOrdinal:number};expect(oracle.partIndex).toBe(0);expect(oracle.partOrdinal).toBe(2);expect(oracle.partIndex).not.toBe(oracle.partOrdinal)}finally{db.close()}
 const inventory=await readFile(base+"worksheet-insert-inventory.rs","utf8"),layout=await readFile(base+"worksheet-append-layout.rs","utf8");
 expect(inventory).toMatch(/pub\s+part_insert_index\s*:\s*usize/);expect(inventory).toMatch(/part_insert_index\s*:\s*shape\.part\.index/);expect(layout).toMatch(/part\s*:\s*inventory\.part_insert_index/);
});
