import {retireLocalStaleUnitsV1} from "../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🟦️.ts";
import {casCollectHostV1} from "../../../../../🗄️cas/🚦️guard/🟦️.ts";
import {remeasureStaleCasUsageV1} from "../../../../../🗄️cas/📏️remeasure/🟦️.ts";
import {relieveMachineVolumeV1} from "../../../../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts";
import {runCacheMaintenanceChildV1,type CacheMaintenanceSpecV1} from "../🟦️.ts";

/** 🧒️ The program of one maintenance pass (`bun <this file> '<spec json>'`): the jobs of the cache from the code on disk now. */
if(import.meta.main){
 const spec=JSON.parse(process.argv[2]??"{}") as CacheMaintenanceSpecV1,controller=new AbortController();
 process.on("SIGTERM",()=>controller.abort());
 process.exit(await runCacheMaintenanceChildV1(spec,{
  "retire-units":async(row,signal)=>row.job==="retire-units"?retireLocalStaleUnitsV1(row.root,row.nowMs,signal,{workspace:row.workspace,intervalMilliseconds:row.intervalMilliseconds,...row.unusedMilliseconds===undefined?{}:{unusedMilliseconds:row.unusedMilliseconds}}):0,
  "remeasure-usage":async row=>remeasureStaleCasUsageV1(row.root,row.nowMs),
  "collect-store":async(row,signal)=>{if(row.job!=="collect-store")return false;let hint:unknown;const collection=await casCollectHostV1({root:row.root,home:row.home,policy:row.policy,partition:row.partition,automatic:row.automatic,...row.usedBytes===undefined?{}:{usedBytes:row.usedBytes},...row.incomingBytes===undefined?{}:{incomingBytes:row.incomingBytes},signal},found=>{hint=found;});return{collection,...hint===undefined?{}:{hint}};},
 "relieve-volume":async(row,signal,report)=>{if(row.job!=="relieve-volume")return false;await relieveMachineVolumeV1({workspace:row.workspace,home:row.home,tmp:row.tmp,uid:row.uid,environment:process.env,language:"both",report},{root:row.root,targetFreeBytes:row.targetFreeBytes,signal});return true;},
 },line=>{process.stdout.write(JSON.stringify(line)+"\n");},controller.signal));
}
