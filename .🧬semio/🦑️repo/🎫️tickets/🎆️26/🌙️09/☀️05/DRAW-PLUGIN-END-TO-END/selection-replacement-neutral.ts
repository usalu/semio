/** 🔎️ Tests membership reconciliation alone; this is not an archive transaction test. */
import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {resolve,dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
const root=resolve("🧰️framework/🔨️modules/🕹️interaction/🟦️.ts");
const {validateState}=await import(pathToFileURL(root).href);
const fixture=await Bun.file(join(dirname(fileURLToPath(import.meta.url)),"selection-replacement-neutral.json")).json();
const label={native:{en:"Selection",de:"Auswahl"},reuse:{en:"Selection",de:"Auswahl"}},selection={modes:["multiple"],methods:["pick"],merges:["replace"],transitive:false,broadcast:true};
const defs=fixture.domains.map((d:any)=>({id:d.id,label,granularities:[{id:d.granularity,label,iconId:"circle"}],hierarchy:{kind:"flat"},selection,hover:{enabled:true,transitive:false,channels:["pointer"],broadcast:true}}));
const selected=Object.fromEntries(fixture.domains.map((d:any)=>[d.id,{granularity:d.granularity,ids:[d.selected]}]));
const input={selection:selected,hover:{},activeMode:{},activeGranularity:{}};
const topology=(kind:string)=>({domains:Object.fromEntries(fixture.domains.map((d:any)=>[d.id,{ordered:(kind==="same"?d.replacement:fixture.distinct[d.id]).map((id:string)=>({id,granularity:d.granularity}))}]))});
const db=new Database(":memory:");db.exec("CREATE TABLE members(domain TEXT, id TEXT)");
try{
 for(const row of fixture.domains)for(const id of row.replacement)db.query("INSERT INTO members VALUES (?, ?)").run(row.id,id);
 const same=validateState(defs,topology("same"),input),distinct=validateState(defs,topology("distinct"),input);
 for(const row of fixture.domains){const oracle=db.query("SELECT id FROM members WHERE domain = ? AND id = ?").all(row.id,row.selected).map((value:any)=>value.id);assert.deepEqual(same.selection[row.id].ids,oracle);assert.deepEqual(distinct.selection[row.id].ids,[]);}
 assert.deepEqual(input.selection,selected,"validation must not mutate the source state");
 console.log("membership reconciliation preserves reused shape and point IDs; distinct IDs prune them");
}finally{db.close();}
