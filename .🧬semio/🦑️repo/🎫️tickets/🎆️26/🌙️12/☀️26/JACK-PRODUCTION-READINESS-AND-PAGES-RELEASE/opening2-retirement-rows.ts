import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile} from "node:fs/promises";
import {join} from "node:path";
import {publicationRowsForCore2V1} from "./core2-publication-rows";
import pins from "./opening2-retirement-pins.json";

type Row=Readonly<{path:string;sha:string}>;
type Projection=Readonly<{files:readonly Row[];deletes:readonly string[]}>;
type Entry=Readonly<{path:string;base:string|null;after:string}>;
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function physical(path:string){const s=await lstat(path);assert(s.isFile()&&!s.isSymbolicLink(),path);return readFile(path)}
/** 🧾 Reads the pinned manifest and verifies every compact base and postimage blob. */
export async function openingRetirement2EntriesV1(generated:string):Promise<readonly Entry[]>{
 assert.match(pins.stage,/^q[1-9][0-9]?$/u);
 const dir=join(generated,pins.stage),data=await physical(join(dir,"stage.json"));
 assert.equal(hash(data),pins.stageSha256);
 const stage=JSON.parse(data.toString());assert.equal(stage.id,pins.stage);assert.deepEqual(stage.deletes,[]);assert(pins.entries.length>0);
 assert.deepEqual(stage.bases,Object.fromEntries(pins.entries.map(row=>[row.path,row.base])));assert.deepEqual(stage.blobs,Object.fromEntries(pins.entries.map(row=>[row.path,row.after])));
 for(const row of pins.entries){assert.equal(hash(await physical(join(dir,"blob",row.after))),row.after,row.path);if(row.base!==null)assert.equal(hash(await physical(join(dir,"base",row.base))),row.base,row.path)}
 assert.equal(hash(await physical(join(dir,"stage.json"))),pins.stageSha256);
 return pins.entries;
}
/** 🧩 Projects the full post-pw cut across the exact staged transition. */
export function projectOpeningRetirement2V1(core:Projection,entries:readonly Entry[],phase:"before"|"after"):Projection{
 assert(phase==="before"||phase==="after");assert.deepEqual(entries,pins.entries);
 const files=new Map(core.files.map(row=>[row.path,row.sha])),deletes=new Set(core.deletes);assert.equal(files.size,core.files.length);assert.equal(deletes.size,core.deletes.length);
 for(const path of deletes)assert(!files.has(path),path);
 let overlap=0;
 for(const row of entries){
  assert(!deletes.has(row.path),row.path);
  if(files.has(row.path)){assert.notEqual(row.base,null);assert.equal(files.get(row.path),row.base,row.path);overlap++}
  const value=phase==="before"?row.base:row.after;if(value===null)deletes.add(row.path);else files.set(row.path,value);
 }
 assert.equal(overlap,1,"Only the exact post-pw worker may overlap");
 return {files:[...files].map(([path,sha])=>({path,sha})),deletes:[...deletes]};
}
/** 🧷 Holds every unchanged post-pw release row and the selected transition phase. */
export async function openingRetirement2RowsV1(generated:string,phase:"before"|"after"):Promise<Projection>{
 const [core,entries]=await Promise.all([publicationRowsForCore2V1(generated,"after"),openingRetirement2EntriesV1(generated)]);
 return projectOpeningRetirement2V1(core,entries,phase);
}
