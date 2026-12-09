import schema from "./materialized.json" with {type:"json"};
import {snapshotWorkerReplyV1} from "../🚪️worker/🟦️.ts";
import {snapshotFingerprintExecutableV1} from "./🪪️fingerprint/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const policy=schema.definitions.Protocol.const;
type Entry=readonly [string,string|null];
export const materializationBatchSizeV1=policy.maximumFiles;

/** 🔎 Checks regular files together and leaves link identity with the original observer. */
export async function materializedBatchV1(directory:string, batch:readonly (readonly [string,Entry])[],
 observe:(path:string,entry:Entry)=>boolean,signal?:AbortSignal):Promise<string[]|undefined>{
 if(batch.length<policy.minimumFiles)return undefined;
 const rows:[string,number,boolean][]=[], positions:number[]=[], missing=new Set<number>();
 for(let i=0;i<batch.length;i++){
  const [path,entry]=batch[i]!,[fingerprint,digest]=entry;
  if(digest?.startsWith("link:")){
   if(!observe(path,entry))missing.add(i);
   continue;
  }
  const extent=fingerprint.slice(0,fingerprint.indexOf(":")), size=Number(extent);
  if(!Number.isSafeInteger(size)||size<0||String(size)!==extent)return undefined;
  positions.push(i);rows.push([path,size,snapshotFingerprintExecutableV1(fingerprint)]);
 }
 if(rows.length){
  const reply=await snapshotWorkerReplyV1(policy,{version:1,root:directory,rows},signal);
  if(reply===undefined)return undefined;
  if(!reply||typeof reply!=="object"||!("version" in reply)||reply.version!==1||!("checked" in reply)||reply.checked!==rows.length||
     !("missing" in reply)||!Array.isArray(reply.missing))throw refuseBuildV1("invalid","snapshot.invalid-snapshot-materialization-reply");
  let previous=-1;
  for(const index of reply.missing){
   if(!Number.isInteger(index)||index<=previous||index>=positions.length)throw refuseBuildV1("invalid","snapshot.invalid-snapshot-materialization-index");
   previous=index;missing.add(positions[index]!);
  }
 }
 return [...missing].sort((a,b)=>a-b).map(i=>batch[i]![0]);
}
