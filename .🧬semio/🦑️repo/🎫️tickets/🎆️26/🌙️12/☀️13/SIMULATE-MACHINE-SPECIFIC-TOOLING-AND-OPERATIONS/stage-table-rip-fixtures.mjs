import assert from "node:assert/strict";import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/",row=JSON.parse(await readFile(import.meta.dir+"/table-rip-cut.json","utf8")).cases[0],fields=Object.keys(row.tool),once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)},edits=[];
async function edit(n,fn){let path=root+n,before=await readFile(path,"utf8");edits.push([path,before,fn(before)]);}
await edit("🧪️tests/🧫️fixtures/🔣️.json",s=>once(s,'    "process3_recipe_cold_saw_crosscut": 28','    "process3_recipe_cold_saw_crosscut": 28,\n    "process3_measure_table_rip": 71,\n    "process3_recipe_table_rip": 21'));
await edit("🧪️tests/🧫️fixtures/🚦️public/🔣️.json",s=>once(s,'"domainTables": 79','"domainTables": 81'));
await edit("🧪️tests/🚦️public/🟦️.ts",s=>once(s,'"domainTables":79','"domainTables":81'));
await edit("🧪️tests/🟦️.ts",s=>s+`
test("Process3d SQLite preserves table rip setup without pose",async()=>{
 const word=(v:number)=>{const d=new DataView(new ArrayBuffer(8));d.setFloat64(0,v);return{bits:d.getBigUint64(0)}};const expected=full("0000000000000000");
 expected.workshop.machines[0]!.capabilities[0]!.recipe={recipe:"tableRip",${fields.map(x=>x+':"'+x+'"').join(',')}};
 expected.stepPayloads.push({id:"rip",input:"stock",label:"Rip",enabled:true,origin:undefined,measure:{measure:"tableRip",${fields.map(x=>x+':word('+row.tool[x]+')').join(',')},station:word(${row.station}),fence:word(${row.fence}),feed:[word(${row.feed[0]}),word(${row.feed[1]})]}});
 const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
 const sqlite=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});expect(sqlite.query("SELECT feed_start_ieee754_bits FROM process3_measure_table_rip").get()).toEqual({feed_start_ieee754_bits:BigInt.asIntN(64,word(${row.feed[0]}).bits)});
 expect(sqlite.query("SELECT count(*) AS n FROM process3_measure_pose WHERE measure_id=(SELECT id FROM process3_measure WHERE variant=?)").get("tableRip")).toEqual({n:0n});expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);sqlite.close();
});
`);
assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Table rip archive fixtures staged.");
