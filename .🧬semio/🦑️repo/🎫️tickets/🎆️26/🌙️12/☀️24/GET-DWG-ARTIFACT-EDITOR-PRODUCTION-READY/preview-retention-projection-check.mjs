import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { changes } from "./preview-retention-next.mjs";
const ts=new Map([...changes].filter(([p])=>p.endsWith(".ts")).map(([p,s])=>[resolve(p),s]));
const seen=new Set();
Bun.plugin({name:"DWG held preview candidate",setup(build){
  const filter=new RegExp("^(?:"+[...ts.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$","u");
  build.onLoad({filter},({path})=>{
    const contents=ts.get(path);
    assert.notEqual(contents,undefined,path);
    seen.add(path);
    return {contents,loader:"ts"};
  });
}});
const get=p=>import(pathToFileURL(resolve(p)).href);
const base=[...changes.keys()].find(p=>p.endsWith("/📸️snapshot/🗃️tables/📇️records/🟦️.ts")).split("🗃️tables/")[0];
const [{DwgProjection},{DwgReader},{dwgProjectRecord,dwgReconstructRecord},{DWG_SQLITE_SCHEMA},{dwgRecordFixtures},{exportSqliteDatabase,importSqliteDatabase}]=await Promise.all([
  get(base+"🔢️number/🟦️.ts"),get(base+"🫳️reader/🟦️.ts"),get(base+"🗃️tables/📇️records/🟦️.ts"),get(base+"🟦️.ts"),get(base+"🧪️tests/🧰️support/📇️records/🟦️.ts"),import("@semio-tech/framework/io/sqlite-snapshot")
]);
assert.ok(seen.has(resolve(base+"🗃️tables/📇️records/🟦️.ts")));
assert.ok(seen.has(resolve(base+"🗃️tables/🟦️.ts")));
const p=await DwgProjection.create(DWG_SQLITE_SCHEMA);
await p.insert("dwg_document",["DWG.SQLite.semantic","AC1018",0n,0n]);
await p.insert("dwg_drawing",[1n]);
const fixture=await Bun.file(base+"🧪️tests/🧫️fixtures/📇️records/block-preview.json").json();
const cases=[...fixture.cases.map(p=>p.preview),undefined];
for(const [index,preview] of cases.entries()){
  const id=await p.insert("dwg_object",[1n,BigInt(index),0n,BigInt(index),0n,"","table_record",null,null,null,null,"table_record"]);
  const block=dwgRecordFixtures.find(value=>value.kind==="blockHeader");
  assert.ok(block);
  await dwgProjectRecord(p,id,{...block,value:{...block.value,...preview===undefined?{}:{blockPreview:preview}}});
}
const db=Database.deserialize(await exportSqliteDatabase(await p.finish()));
try{
 const expected=cases.map(preview=>({preview_source_version:preview?.sourceVersion??null,bytes:preview?Buffer.from(preview.bytes).toString("hex").toUpperCase():"",missing:preview==null?1:0}));
 assert.deepEqual(db.query("SELECT preview_source_version,hex(preview_bytes) AS bytes,preview_bytes IS NULL AS missing FROM dwg_block_header_record ORDER BY id").all(),expected);
 assert.throws(()=>db.run("UPDATE dwg_block_header_record SET preview_bytes=NULL WHERE preview_source_version='AC1018'"));
 assert.throws(()=>db.run("UPDATE dwg_block_header_record SET preview_source_version='AC1024' WHERE preview_source_version='AC1018'"));
 const reader=await DwgReader.create(await importSqliteDatabase(db.serialize()),DWG_SQLITE_SCHEMA);
 await reader.one("dwg_document");await reader.one("dwg_drawing");
 const rows=await reader.list("dwg_object",1,1n,2);
 assert.equal(rows.length,cases.length);
 for(const [index,row] of rows.entries()){
   const value=await dwgReconstructRecord(reader,row.rowid);
   assert.equal(value.kind,"blockHeader");
   assert.deepEqual(value.value.blockPreview??null,cases[index]??null);
 }
 await reader.finish();
 console.log(cases.length+" actual TypeScript SQLite round trips and two malformed pair refusals");
}finally{db.close();}
const bounded=await DwgProjection.create(DWG_SQLITE_SCHEMA,{maxValueBytes:16});
let sourceReads=0;
const oversized=new Proxy(new Array(32),{get(object,key){if(key!=="length")sourceReads++;return Reflect.get(object,key);}});
await assert.rejects(bounded.prepareOctets(oversized),/value limit/u);
assert.equal(sourceReads,0);
for (const value of [-1,256,1.5,NaN]) await assert.rejects(p.prepareOctets([value]),/preview byte is invalid/u);
const controller=new AbortController();
const cancellable=await DwgProjection.create(DWG_SQLITE_SCHEMA,{signal:controller.signal,onProgress:progress=>{
  if(progress.phase==="projectSnapshot"&&progress.completed===65_536&&progress.total===65_537)controller.abort();
}});
await assert.rejects(cancellable.prepareOctets(new Array(65_537).fill(17)),/cancelled/u);
console.log("Four invalid octets, pre-read budget refusal and cancellation at the copy checkpoint passed");
