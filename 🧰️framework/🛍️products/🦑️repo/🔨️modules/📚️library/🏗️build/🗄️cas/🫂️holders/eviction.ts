import {basename,dirname,isAbsolute,join} from "node:path";
import unitSchema from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json" with {type:"json"};
import type {CasHolderV1} from "./🟦️.ts";

const policy=unitSchema.definitions.Policy.const;
const keys=unitSchema.definitions.Eviction.properties.unitKeys;
const unitKey=new RegExp(keys.items.pattern,"u");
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
