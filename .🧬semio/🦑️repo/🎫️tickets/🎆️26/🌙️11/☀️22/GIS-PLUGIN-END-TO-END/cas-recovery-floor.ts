import {readFileSync,writeFileSync} from "node:fs";
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts";
const before=readFileSync(path,"utf8");
const after=before.replace("collectInOrderV1,","").replace("casMeasuredPathV1,casPartitionPolicyForV1,casReserveBytesV1,measureCasPartitionV1","casPartitionPolicyForV1,measureCasPartitionV1").replace(/^import \{volumeMountOfV1\}.*\n/m,"").replace(/function deviceOf\(path:string\):number\|undefined\{[\s\S]*?(?=\/\*\* 🧺️ Applies)/,`/** 🌊️ Relieves the partition holding the cache using the ordinary floor collectors. */
export async function relieveMachineVolumeV1(context:RealDiskContextV1,request:Readonly<{root:string;targetFreeBytes:number;signal?:AbortSignal}>):Promise<void>{
 const facts=()=>{const partition=measureCasPartitionV1(request.root);return partition===undefined?undefined:{partition:partition.partition,totalBytes:partition.totalBytes,freeBytes:partition.freeBytes};};
 await relieveVolumeFloorV1({facts,targetFreeBytes:request.targetFreeBytes,language:context.language??"both",writers:realDiskWritersV1(context),...context.report===undefined?{}:{report:context.report},...request.signal===undefined?{}:{signal:request.signal}});
}

`);
if(after===before||after.includes("casMeasuredPathV1"))throw Error("transition failed");writeFileSync(path,after);
