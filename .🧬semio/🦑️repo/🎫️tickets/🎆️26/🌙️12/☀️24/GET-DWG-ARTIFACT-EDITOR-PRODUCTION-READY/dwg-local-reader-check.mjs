import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {homedir} from "node:os";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";

const cacheRoot=process.argv[2]??join(homedir(),".bun","install","cache","@mlightcad","libredwg-web@0.10.1@@@1");
const asset=process.argv[3]??"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🖼️assets/🏛️architectural/🏛️architectural.dwg";
const {LibreDwg,Dwg_File_Type}=await import(pathToFileURL(resolve(cacheRoot,"dist/libredwg-web.js")).href);
const input=new Uint8Array(await Bun.file(asset).arrayBuffer());
const reader=await LibreDwg.create(resolve(cacheRoot,"wasm")+sep);
const ptr=reader.dwg_read_data(input.buffer,Dwg_File_Type.DWG);assert.ok(ptr,"independent reader did not return a drawing");
try{
 const db=reader.convert(ptr),model=db.tables.BLOCK_RECORD.entries.find(entry=>entry.name==="*Model_Space");assert.ok(model);
 const counts={};for(const entity of model.entities)counts[entity.type]=(counts[entity.type]??0)+1;
 const hash=createHash("sha256").update(input).digest("hex"),lines=model.entities.filter(entity=>entity.type==="LINE");
 const length=lines.reduce((sum,{startPoint:a,endPoint:b})=>sum+Math.hypot(b.x-a.x,b.y-a.y,b.z-a.z),0);
 assert.equal(hash,"52d14a7bdb946099d3cf16fd276d19bd8924348fd02b2ddd0003cd4f6b34cce7");
 assert.equal(model.entities.length,48);assert.equal(counts.LINE,22);assert.equal(counts.INSERT,12);assert.equal(counts.DIMENSION,14);assert.ok(Math.abs(length-7044)<1e-8);
 console.log(JSON.stringify({hash,entities:model.entities.length,counts,length}));
}finally{reader.dwg_free(ptr)}
