import {readdirSync,readFileSync,statSync} from "node:fs";
import {basename,dirname,isAbsolute,join} from "node:path";
import unitSchema from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json" with {type:"json"};
import type {CasHolderV1} from "./🟦️.ts";
import {parseProcessIdentityV1,processHolderAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const policy=unitSchema.definitions.Policy.const;
const keys=unitSchema.definitions.Eviction.properties.unitKeys;
const unitKey=new RegExp(keys.items.pattern,"u");
const laneOfPins=/^(.+)\.\d+\.jsonl$/u;
const variant=new RegExp(unitSchema.definitions.UnitEntryVariantName.pattern,"u");

/** 🧾️ Collects bounded key evidence only for successful removals from the declared unit entry index. */
export class UnitEvictionEvidenceV1{
 private readonly counts=new Map<string,number>();
 private omitted=0;
 private greatest="";

 observe(holder:CasHolderV1,file:string):void{
  if(holder.kind!=="unit-cache"||!isAbsolute(holder.root)||!variant.test(basename(file)))return;
  const directory=join(holder.root,policy.layout.entries),key=basename(dirname(file));
  if(!unitKey.test(key)||file!==join(directory,key.slice(0,2),key,basename(file))||
   !holder.indexes.some(index=>index.directory===directory))return;
  const prior=this.counts.get(key);
  if(prior!==undefined){this.counts.set(key,prior+1);return;}
  if(this.counts.size===keys.maxItems){
   if(key>this.greatest){this.omitted++;return;}
   this.omitted+=this.counts.get(this.greatest)!;
   this.counts.delete(this.greatest);
   this.greatest="";
   for(const retained of this.counts.keys())if(retained>this.greatest)this.greatest=retained;
  }
  this.counts.set(key,1);
  if(key>this.greatest)this.greatest=key;
 }

 fields():Readonly<{unitKeys:string[];omittedUnitKeys:number}>{
  return{unitKeys:[...this.counts.keys()].sort(),omittedUnitKeys:this.omitted};
 }
}

/** 📌️ Whether a process that is still running holds the lane: one of its live markers names it. */
const heldLane=(lane:string):boolean=>{
 let names:string[];try{names=readdirSync(join(lane,policy.layout.live));}catch{return false;}
 return names.some(name=>{try{const holder=parseProcessIdentityV1(JSON.parse(readFileSync(join(lane,policy.layout.live,name),"utf8")));return holder!==undefined&&processHolderAliveV1(holder);}catch{return false;}});
};

/** 📌️ The entry files of unit-cache holders that a lane pinned (the keys in the fresh pin files `<lane>.<build>.jsonl` of the holder's pin folder, `pins` of the unit-cache schema): the capacity eviction never takes them. A pin file pins nothing once it is older than its time to live or its lane folder is gone; while the volume is `pressed` (below the hard disk watermark) only the pins of a lane that a running process holds count. */
export function pinnedUnitEntriesV1(held:Readonly<{holders:readonly CasHolderV1[];entries:readonly Readonly<{holder:string;file:string}>[]}>,nowMs:number,pressed=false):Set<string>{
 const pinned=new Set<string>(),keysOf=new Map<string,Set<string>>();
 for(const holder of held.holders){
  if(holder.kind!=="unit-cache"||!isAbsolute(holder.root))continue;
  const directory=join(holder.root,policy.layout.pins),keys=new Set<string>();
  let names:string[];try{names=readdirSync(directory);}catch{continue;}
  for(const name of names)try{
   const file=join(directory,name),info=statSync(file);
   if(!name.endsWith(".jsonl")||!info.isFile()||info.size>policy.pins.maximumFileBytes||nowMs-info.mtimeMs>policy.pins.ttlMilliseconds)continue;
   const lane=laneOfPins.exec(name)?.[1],folder=lane===undefined?undefined:join(holder.root,policy.layout.lanes,lane);
   if(folder!==undefined&&(!statSync(folder).isDirectory()||pressed&&!heldLane(folder)))continue;
   for(const line of readFileSync(file,"utf8").split("\n"))if(unitKey.test(line))keys.add(line);
  }catch{}
  keysOf.set(holder.holder,keys);
 }
 for(const entry of held.entries)if(keysOf.get(entry.holder)?.has(basename(dirname(entry.file))))pinned.add(entry.file);
 return pinned;
}
