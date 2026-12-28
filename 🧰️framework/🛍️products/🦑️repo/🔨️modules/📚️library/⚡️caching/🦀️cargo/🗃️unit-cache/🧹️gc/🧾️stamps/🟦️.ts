/** 🧾️ The stat memos a compiler lane keeps (one small file per seen input, under the lane's stamp folder) grow without bound in a lane that is never retired; this bounds them by age and count. A removed memo only costs the next hash. */
import {readdirSync,rmSync,statSync} from "node:fs";
import {join} from "node:path";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const LANE_STAMPS_V1=schema.definitions.Policy.const;
export const LANE_STAMPS_TEXTS_V1:Readonly<Record<"en"|"de",string>>=schema.messages;

/** 🧓️ The paths that go: every file older than the age, then the oldest beyond the count (ties by path). */
export function staleStampsV1(files:readonly Readonly<{path:string;mtimeMs:number}>[],policy:Readonly<{maximumFiles:number;maximumAgeMilliseconds:number}>,nowMs:number):readonly string[]{
 const oldestFirst=[...files].sort((a,b)=>a.mtimeMs-b.mtimeMs||(a.path<b.path?-1:1)),beyond=Math.max(0,oldestFirst.length-policy.maximumFiles);
 return oldestFirst.filter((file,index)=>index<beyond||nowMs-file.mtimeMs>policy.maximumAgeMilliseconds).map(file=>file.path).sort();
}

/** 🧹️ Applies the bound to every lane of a cache root and answers what was, or with `dryRun` would be, removed. */
export function pruneLaneStampsV1(root:string,options:Readonly<{dryRun:boolean;nowMs:number;policy?:Readonly<{maximumFiles:number;maximumAgeMilliseconds:number}>;signal?:AbortSignal}>):Readonly<{files:number;bytes:number}>{
 const lanes=join(root,UNIT_CACHE_POLICY_V1.layout.lanes),list=(path:string)=>{try{return readdirSync(path,{withFileTypes:true});}catch{return [];}};
 let files=0,bytes=0;
 for(const lane of list(lanes)){
  if(!lane.isDirectory())continue;
  const folder=join(lanes,lane.name,UNIT_CACHE_POLICY_V1.layout.stamps),found:{path:string;mtimeMs:number;size:number}[]=[];
  for(const shard of list(folder))if(shard.isDirectory())for(const entry of list(join(folder,shard.name))){
   if(!entry.isFile())continue;
   const path=join(folder,shard.name,entry.name);try{const row=statSync(path);found.push({path,mtimeMs:row.mtimeMs,size:row.size});}catch{}
  }
  const sizes=new Map(found.map(file=>[file.path,file.size]));
  for(const path of staleStampsV1(found,options.policy??LANE_STAMPS_V1,options.nowMs)){
   options.signal?.throwIfAborted();
   if(!options.dryRun)rmSync(path,{force:true});
   files++;bytes+=sizes.get(path)!;
  }
 }
 return Object.freeze({files,bytes});
}
