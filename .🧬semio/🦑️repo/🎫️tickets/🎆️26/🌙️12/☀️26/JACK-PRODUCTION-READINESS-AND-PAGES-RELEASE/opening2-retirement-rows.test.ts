import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {join} from "node:path";
import cases from "./opening-retirement.cases.json";
import schema from "./opening-retirement.schema.json";
import pins from "./opening2-retirement-pins.json";
import {publicationRowsForCore2V1} from "./core2-publication-rows";
import {openingRetirement2RowsV1,projectOpeningRetirement2V1} from "./opening2-retirement-rows";
const generated=join(import.meta.dirname,"🗑️generated");
test("neutral projection fixture validates",()=>expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true));
test("the pinned opening stage projects every exact row and retains unrelated rows",async()=>{
 const old=await publicationRowsForCore2V1(generated,"after"),before=await openingRetirement2RowsV1(generated,"before"),after=await openingRetirement2RowsV1(generated,"after"),db=new Database(":memory:");
 db.run("CREATE TABLE expected(phase TEXT,path TEXT,sha TEXT,PRIMARY KEY(phase,path))");db.run("CREATE TABLE actual(phase TEXT,path TEXT,sha TEXT,PRIMARY KEY(phase,path))");
 for(const phase of ["before","after"] as const)for(const row of pins.entries)db.run("INSERT INTO expected VALUES (?,?,?)",[phase,row.path,phase==="before"?row.base:row.after]);
 for(const [phase,rows] of [["before",before],["after",after]] as const)for(const row of pins.entries)db.run("INSERT INTO actual VALUES (?,?,?)",[phase,row.path,rows.files.find(x=>x.path===row.path)?.sha??null]);
 expect((db.query("SELECT COUNT(*) AS n FROM expected e JOIN actual a USING(phase,path) WHERE e.sha IS NOT a.sha").get() as any).n).toBe(0);
 const changed=new Set(pins.entries.map(x=>x.path));for(const row of old.files)if(!changed.has(row.path))expect(after.files.find(x=>x.path===row.path)?.sha).toBe(row.sha);for(const path of old.deletes)expect(after.deletes).toContain(path);
 for(const row of pins.entries.filter(x=>x.base===null)){expect(before.deletes).toContain(row.path);expect(after.deletes).not.toContain(row.path)}db.close();
});
for(const c of cases)test(c.name,async()=>{
 const old=await publicationRowsForCore2V1(generated,"after"),base={files:old.files.map(x=>({...x})),deletes:[...old.deletes]};
 switch(c.mode){case "base":base.files.find(x=>x.path===pins.entries[0].path)!.sha="f".repeat(64);break;case "occupied":base.files.push({path:pins.entries.find(x=>x.base===null)!.path,sha:"a".repeat(64)});break;case "deleted":base.deletes.push(pins.entries[1].path);break;case "duplicate":base.files.push({...base.files[0]!});break}
 let valid=true;try{projectOpeningRetirement2V1(base,pins.entries,"after")}catch{valid=false}
 const db=new Database(":memory:");const row=db.query("SELECT ? = 0 AS valid").get(c.mode==="ok"?0:1) as any;db.close();expect(valid).toBe(Boolean(row.valid));expect(valid).toBe(c.valid);
});
