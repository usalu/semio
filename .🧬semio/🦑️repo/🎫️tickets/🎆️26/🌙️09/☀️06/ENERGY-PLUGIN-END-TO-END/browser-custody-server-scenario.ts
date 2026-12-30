import { readFileSync } from "node:fs";
import { resolve,dirname } from "node:path";
import assert from "node:assert/strict";
import { plugin } from "bun";
import Ajv from "ajv";
const directory=resolve(".");
function receipt(id:string){const lines=readFileSync(resolve(".cache/f/runs",id,"output.log"),"utf8").split("\n");return JSON.parse(lines.find(line=>line.startsWith("{"))!).result.rows as Array<{path:string;base64?:string}>;}
const files=new Map<string,string>();
for(const id of ["20261230T023155277Z-16159-yxh8mg","20261230T023613200Z-67745-iu66jt","20261230T023841051Z-98401-7tustx","20261230T024214505Z-31302-kru2vu"]){for(const row of receipt(id))if(row.base64)files.set(resolve(directory,row.path),Buffer.from(row.base64,"base64").toString());}
for(const name of ["🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts","🧰️framework/🔨️modules/🧬️schema/✅️validator/🟦️.ts"]){const path=resolve(name);files.set(path,readFileSync(path,"utf8"));}
plugin({name:"captured-custody-overlay",setup(build){
 build.onResolve({filter:/^\//,namespace:"file"},args=>files.has(args.path)?{path:args.path,namespace:"capture"}:undefined);
 for(const namespace of ["file","capture"]){build.onResolve({filter:/^\.{1,2}\//,namespace},args=>{const path=resolve(dirname(args.importer.replace(/^capture:/,"")),args.path);if(files.has(path))return {path,namespace:"capture"};if(namespace==="capture")return {path,namespace:"capture"};});}
 build.onLoad({filter:/.*/,namespace:"capture"},args=>({contents:args.path.endsWith(".json")?"export default "+(files.get(args.path)??readFileSync(args.path,"utf8")):(files.get(args.path)??readFileSync(args.path,"utf8")),loader:args.path.endsWith(".json")?"js":"ts"}));
 build.onLoad({filter:new RegExp("^(?:"+[...files.keys()].map(path=>path.replace(/[.*+?^${}()|[\\]\\\\]/g,"\\$&")).join("|")+")$"),namespace:"file"},args=>({contents:args.path.endsWith(".json")?"export default "+(files.get(args.path)??readFileSync(args.path,"utf8")):(files.get(args.path)??readFileSync(args.path,"utf8")),loader:args.path.endsWith(".json")?"js":"ts"}));
}});
const target=(suffix:string)=>{const entry=[...files.keys()].find(path=>path.endsWith(suffix));assert(entry,suffix);return entry;};
const root=target("browser-store/🟦️.ts"),libraryPath=target("browser-store/📚️library/🟦️.ts"),activePath=target("browser-store/🔒️custody/🧱️active/🟦️.ts");
const {createBrowserStoreV1,memoryRecordStoreV1}=await import(root);
const {browserLibraryV1}=await import(libraryPath);
const {withActiveBrowserCustodyV1}=await import(activePath);
const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
const locks={request:async(name:string,options:any,run:any)=>run({name,mode:options.mode})};
const data=new Map<string,any>(),holders=new Map<string,Set<string>>();
const blobs={get:async(hash:string)=>data.get(hash),pin:async(holder:string,parts:any[])=>{const held=holders.get(holder)??new Set<string>();holders.set(holder,held);for(const part of parts){data.set(part.hash,part);held.add(part.hash);}},hold:async(holder:string,hashes:string[])=>{const held=holders.get(holder)??new Set<string>();holders.set(holder,held);const missing=[];for(const hash of hashes){if(data.has(hash))held.add(hash);else missing.push(hash);}return missing;},acknowledge:async(holder:string)=>{const released=holders.get(holder)?.size??0;holders.delete(holder);return {released,retained:0};}};
const image={hash:"abc",mediaType:"image/png",encoding:"binary",bytes:Uint8Array.of(5,6)};
let next=0;const library=browserLibraryV1(store,blobs,()=>`case-${++next}`,locks);
const id=await library.create("One","s.test");
const result=await withActiveBrowserCustodyV1(store,locks,id,async ({custody,holder}:any)=>{await blobs.pin(holder,[image]);return store.write(id,Uint8Array.of(7,8),null,{schema:"s.test",references:[image.hash],custody});});assert(result.ok);
const saved=await store.savedSnapshot(id);assert(saved);assert(await store.setThumbnailForHead(id,saved.head,Uint8Array.of(1,2,3)));
const picture=await library.thumbnail(id);assert.deepEqual([...picture.bytes],[1,2,3]);assert.equal(picture.revision,1);
const schema=JSON.parse(files.get(target("browser-store/🧬️schema/🔣️.json"))!);const validate=new Ajv({strict:true}).compile(schema.definitions.ThumbnailView);assert(validate({revision:picture.revision,bytes:[...picture.bytes]}));assert(!validate({revision:0,bytes:[...picture.bytes]}));assert(!validate({revision:1,bytes:[256]}));
const duplicate=await library.duplicate(id,"Copy");assert.deepEqual([...(await store.read(duplicate)).bytes],[7,8]);
const packed=await library.file(id);const imported=await library.open(packed);assert.deepEqual([...(await store.read(imported)).bytes],[7,8]);assert.deepEqual(await store.references(imported),[image.hash]);assert([...holders.values()].filter(held=>held.has(image.hash)).length>=3);
const denied=await store.write(id,Uint8Array.of(9),1,{});assert.equal(denied.ok,false);assert.deepEqual([...(await store.read(id)).bytes],[7,8]);
let expired:any;await withActiveBrowserCustodyV1(store,locks,id,async ({custody}:any)=>{expired=custody;});
const stalePermit=await store.write(id,Uint8Array.of(9),1,{custody:expired});assert.equal(stalePermit.ok,false);
const updated=await withActiveBrowserCustodyV1(store,locks,id,({custody}:any)=>store.write(id,Uint8Array.of(9),1,{custody}));assert(updated.ok);
assert.equal(await store.setThumbnailForHead(id,saved.head,Uint8Array.of(8)),false);assert.equal(await library.thumbnail(id),null);
await library.remove(duplicate);await library.purge(duplicate);assert.equal((await store.list({deleted:true})).some((row:any)=>row.id===duplicate),false);
console.log("PASS captured server create, guarded write, saved thumbnail, duplicate, file open, blob-backed purge and stale authority/head refusals");
