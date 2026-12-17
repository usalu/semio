import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import vectors from "./native-publication-stamp-vectors.json" with {type:"json"};
import vectorSchema from "./native-publication-stamp-vectors.schema.json" with {type:"json"};

const root=process.cwd(),library=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const stamp=await import(resolve(library,"🏗️build/🧷️format-stamps/🟨️.mjs"));
const storage=resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json");
const document=JSON.parse(readFileSync(storage,"utf8"));

test("native publication declares and guards its actual ancestry-bound format",async()=>{
 expect(new Ajv({strict:false}).validate(vectorSchema,vectors)).toBe(true);
 const table=stamp.formatStampProtocolV1(),entries=table.stamps.filter((row:{id:string})=>row.id===vectors.id);
 expect(entries).toHaveLength(1);
 expect(entries[0].pointer).toBe(vectors.pointer);
 expect(resolve(library,entries[0].schema)).toBe(storage);
 expect(document.definitions.ImageProtocol.const.publicationFormat).toBe(vectors.value);
 await import(resolve(library,"⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"));
 const db=new Database(":memory:"),sql=db.query("SELECT ?1 <> ?2 AS stale");
 for(const row of vectors.cases){
  const live=structuredClone(document);live.definitions.ImageProtocol.const.publicationFormat=row.marker;
  const registry=stamp.createFormatStampsV1({base:library,table,read:()=>live});registry.declare(vectors.id,document);
  expect(registry.idsOf(vectors.resource)).toContain(vectors.id);
  expect(registry.moved([vectors.id]).length>0).toBe(row.stale);
  expect(Boolean((sql.get(vectors.value,row.marker) as {stale:number}).stale)).toBe(row.stale);
  if(row.stale)expect(()=>registry.guard({mode:"exclusive",resource:vectors.resource})).toThrow();
  else expect(()=>registry.guard({mode:"exclusive",resource:vectors.resource})).not.toThrow();
 }
 db.close();
});
