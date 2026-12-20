import {lstat} from "node:fs/promises";
import {dirname,isAbsolute,join,resolve} from "node:path";
import {readBoundedRecordV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativePartitionOfV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {nativeDirectoryUsageRecordPathV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📏️usage/🟦️.ts";
import {nativeDirectoryProtocolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📋️contract/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,pattern=new RegExp(policy.faultPattern,"u");
export type DependencyCapacityEvidenceV1=Readonly<{root:string;usedBytes:number;requestBytes:0;maximumPhysicalBytes:number}>;
export type DependencyCapacityObservationV1=Readonly<{bytes:number;atMs:number;maximumPhysicalBytes:number}>;

/** 🧾️ Accepts exact directory-meter evidence only for the local dependency partition. */
export function dependencyCapacityEvidenceV1(lines:readonly string[],root:string):Readonly<DependencyCapacityEvidenceV1&{line:string}>|undefined{
 if(!isAbsolute(root)||resolve(root)!==root)return;
 for(const line of lines){
  const found=pattern.exec(line);
  if(!found)continue;
  try{
   const chain=JSON.parse(found[1]!) as readonly Readonly<{name?:string;message?:string}>[];
   const owner=chain.findIndex(row=>row?.name===policy.name&&typeof row.message==="string");
   const detail=chain[owner+1];
   if(owner<0||detail?.name!=="object"||typeof detail.message!=="string")continue;
   const proof=JSON.parse(detail.message) as DependencyCapacityEvidenceV1;
   if(validateJsonSchemaSubset(schema.definitions.Evidence,proof,schema).length===0&&proof.root===root&&proof.usedBytes>proof.maximumPhysicalBytes)return {...proof,line};
  }catch{}
 }
}

/** ⏳️ Releases a proven quota hold only when a later owned measurement fits the current partition cap. */
export function dependencyCapacityFitsV1(observed:DependencyCapacityObservationV1|undefined,failedAtMs:number,now:number):boolean{
 return observed!==undefined&&validateJsonSchemaSubset(schema.definitions.Observation,observed,schema).length===0&&observed.atMs>failedAtMs&&observed.atMs<=now&&observed.bytes<=observed.maximumPhysicalBytes;
}

/** 📋️ Reads the manager's bounded usage receipt for the attached directory while its caller holds the shared volume. */
export async function readDependencyCapacityV1(root:string,signal:AbortSignal):Promise<DependencyCapacityObservationV1|undefined>{
 try{
  const partition=nativePartitionOfV1(root);
  if(!partition?.attached||partition.root!==root)return;
  const anchor=join(dirname(root),nativeDirectoryProtocolV1().anchor),before=await lstat(anchor);
  if(!before.isFile())return;
  const record=await readBoundedRecordV1(nativeDirectoryUsageRecordPathV1(root),policy.maximumUsageRecordBytes,{signal,physical:true,freshAfter:before.mtimeMs});
  if(!record)return;
  const after=await lstat(anchor);
  if(before.dev!==after.dev||before.ino!==after.ino||before.size!==after.size||before.mtimeMs!==after.mtimeMs||before.ctimeMs!==after.ctimeMs)return;
  const row=JSON.parse(record.text),observed={bytes:row.bytes,atMs:row.atMs,maximumPhysicalBytes:partition.maximumPhysicalBytes};
  if(validateJsonSchemaSubset(schema.definitions.Observation,observed,schema).length===0&&observed.atMs>=Math.ceil(before.mtimeMs)&&observed.atMs<=Math.ceil(record.modifiedMs))return observed;
 }catch{}
}
