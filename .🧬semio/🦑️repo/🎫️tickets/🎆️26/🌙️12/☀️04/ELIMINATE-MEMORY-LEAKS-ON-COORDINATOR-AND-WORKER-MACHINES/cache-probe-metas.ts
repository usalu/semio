/** 🔬️ Measures the retained heap of the cache store's per-entry structures on real sidecars (read-only): K sidecars of the live store parsed and shared as the store holds them, plus index rows, reported as bytes and cells per entry. Usage: bun cache-probe-metas.ts <store v1 root> <count> */
import {readdir,readFile} from "node:fs/promises";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
import {RemoteCacheIndexV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🗂️index/🟦️.ts";
import {shareRemoteCacheMetaStringsV1,type RemoteCacheMetaV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🏷️retention/🟦️.ts";

const root=process.argv[2]!,limit=Number(process.argv[3]??50000),paths:string[]=[];
const base=join(root,".meta");
outer:for(const namespace of await readdir(base))for(const kind of await readdir(join(base,namespace)))for(const prefix of await readdir(join(base,namespace,kind))){for(const name of await readdir(join(base,namespace,kind,prefix))){paths.push(join(namespace,kind,prefix,name.slice(0,-5)));if(paths.length>=limit)break outer;}}
const settle=()=>{Bun.gc(true);Bun.gc(true);const stats=heapStats();return {heap:stats.heapSize,objects:stats.objectCount,types:stats.objectTypeCounts as Record<string,number>};};
const delta=(label:string,before:ReturnType<typeof settle>,after:ReturnType<typeof settle>,count:number)=>{
 const types=Object.fromEntries(Object.keys(after.types).map(name=>[name,(after.types[name]??0)-(before.types[name]??0)]).filter(([,value])=>Math.abs(value as number)>count/10).sort((left,right)=>(right[1] as number)-(left[1] as number)).map(([name,value])=>[name,Math.round((value as number)/count*100)/100]));
 console.log(JSON.stringify({label,count,bytesPerEntry:Math.round((after.heap-before.heap)/count),cellsPerEntry:Math.round((after.objects-before.objects)/count*100)/100,types}));
};
let before=settle();const metas=new Map<string,RemoteCacheMetaV1>();for(const path of paths){const text=await readFile(join(base,path+".json"),"utf8").catch(()=>undefined);if(text!==undefined)metas.set(path,shareRemoteCacheMetaStringsV1(JSON.parse(text) as RemoteCacheMetaV1));}
let after=settle();delta("metas shared",before,after,metas.size);
let refs=0,sources=0,externs=0,units=0;for(const meta of metas.values()){refs+=meta.refs.length;sources+=meta.declaration?.sources.length??0;externs+=meta.declaration?.externs.length??0;units+=meta.declaration?.units?.length??0;}
console.log(JSON.stringify({refs:refs/metas.size,sources:sources/metas.size,externs:externs/metas.size,units:units/metas.size}));
before=settle();const compact=new RemoteCacheIndexV1();for(const [path,meta] of metas)compact.setMeta(compact.upsert(path,500,Date.now()),JSON.parse(JSON.stringify(meta)));after=settle();delta("compact index (key, row and sidecar)",before,after,metas.size);console.log(JSON.stringify({footprintPerEntry:Math.round(compact.footprintBytes/metas.size),digests:compact.digests.count,paths:compact.paths.extent}));
before=settle();const index=new Map<string,{size:number;accessed:number}>();for(const path of paths)index.set(path.slice(0)+"",{size:500,accessed:Date.now()});after=settle();delta("index rows",before,after,paths.length);
before=settle();const tuples=[...index].map(([key,row])=>({key,...row}));after=settle();delta("collect plan rows (transient)",before,after,paths.length);
console.log(tuples.length>0);
