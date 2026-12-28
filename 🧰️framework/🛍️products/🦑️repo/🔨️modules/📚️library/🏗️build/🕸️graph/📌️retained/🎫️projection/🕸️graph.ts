import {createHash} from "node:crypto";
import {constants} from "node:fs";
import {lstat,open} from "node:fs/promises";
import {dirname,join} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {decodeGraphRecordsV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📇️records/🟨️.mjs";
import {graphSnapshotPolicyV1,GRAPH_LIMITS_V1} from "../../📏️policy/🟦️.ts";
import type {BuildGraphV1} from "../../📋️model/🟦️.ts";
import {withGraphReadProofV1,type GraphProjectionBindingV1,type GraphReadProjectionV1} from "./🟦️.ts";

/** 🕸️ Reads and verifies the bounded retained graph under its live parent-issued proof. */
export async function withGraphReadProofGraphV1<T>(binding:GraphProjectionBindingV1,reference:GraphReadProjectionV1,control:ResourceLeaseControl,verifySource:()=>Promise<void>,body:(graph:BuildGraphV1,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 return withGraphReadProofV1(binding,reference,control,verifySource,async recheck=>{
  const read=async(path:string)=>{if(path.length>256)throw Error("Bounded graph record path required");await recheck();const before=await lstat(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size<0n||before.size>BigInt(graphSnapshotPolicyV1.maximumSnapshotBytes))throw Error("Bounded graph record required");
   const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));try{const matches=(actual:typeof before)=>actual.isFile()&&["dev","ino","size","nlink","mtimeNs","ctimeNs"].every(key=>actual[key as keyof typeof actual]===before[key as keyof typeof before]);if(!matches(await file.stat({bigint:true})))throw Error("Retained graph record changed");const bytes=Buffer.alloc(Number(before.size));for(let offset=0;offset<bytes.length;){await recheck();const row=await file.read(bytes,offset,Math.min(GRAPH_LIMITS_V1.snapshotReadChunkBytes,bytes.length-offset),offset);if(!row.bytesRead)throw Error("Retained graph record shortened");offset+=row.bytesRead;await control.yieldContinuation()}if((await file.read(Buffer.alloc(1),0,1,bytes.length)).bytesRead||!matches(await file.stat({bigint:true}))||!matches(await lstat(path,{bigint:true})))throw Error("Retained graph record changed");await recheck();return bytes}finally{await file.close()}};
  const manifest=await read(binding.graphPath);try{if(createHash("sha256").update(manifest).digest("hex")!==binding.graphDigest)throw Error("Retained graph digest changed");const graph=await decodeGraphRecordsV1(manifest,async(digest:string)=>{if(!/^[a-f0-9]{64}$/u.test(digest))throw Error("Canonical graph record required");return read(join(dirname(binding.graphPath),digest+".gz"))},{policy:graphSnapshotPolicyV1.records as never}) as BuildGraphV1;checkResourceLeaseControl(control);await recheck();const result=await body(graph,recheck);await recheck();return result}finally{manifest.fill(0)}
 });
}
