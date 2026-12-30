import {lstat,readdir} from "node:fs/promises";
import {join} from "node:path";
import {casSpaceTakenV1} from "../../📏️space/🟦️.ts";

/** 🔢️ Counts the objects of a store root, the bytes they take and their content bytes without reading file contents. */
export async function casUsageV1(root:string,signal?:AbortSignal):Promise<Readonly<{objects:number;bytes:number;contentBytes:number}>>{
 signal?.throwIfAborted();
 let objects=0,bytes=0,contentBytes=0;const base=join(root,"v1","o");let shards:string[];try{shards=await readdir(base);}catch{return{objects,bytes,contentBytes};}
 for(const shardName of shards){
  signal?.throwIfAborted();
  let names:string[];try{names=await readdir(join(base,shardName));}catch{continue;}
  for(const name of names){
   signal?.throwIfAborted();
   try{const info=await lstat(join(base,shardName,name));objects++;bytes+=casSpaceTakenV1(info);contentBytes+=info.size;}catch{}
  }
 }
 signal?.throwIfAborted();
 return{objects,bytes,contentBytes};
}
