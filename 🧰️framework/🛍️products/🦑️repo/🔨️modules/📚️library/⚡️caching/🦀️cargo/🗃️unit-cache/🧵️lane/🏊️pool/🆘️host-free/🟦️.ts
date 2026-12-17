import {converse,type NativeReclaimRunV1} from "../../../🧹️gc/🦀️native/🟦️.ts";
import {laneMessageV1} from "../../../🚪️launch/🟦️.ts";
import hostDiskPolicy from "../../../../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json" with {type:"json"};
import type {CacheTargetPlanV1} from "../../../../../💾️storage/🧾️ledger/🟦️.ts";

const GIB=1024**3,gib=(bytes:number):string=>(bytes/GIB).toFixed(1),shown=3;
/** 🆘️ What a targeted disk reclaim did for a lane that cannot be born for lack of host free space: the bytes it freed and the biggest consumers of the cache (`id` and bytes held), largest first. */
export type LaneHostFreeReliefV1=Readonly<{freedBytes:number;consumers:readonly Readonly<{id:string;bytes:number}>[]}>;
/** 🔌️ Runs one targeted disk reclaim for at least `deficitBytes`; replaceable by tests. */
export type LaneHostFreeReliefPortV1=(request:Readonly<{deficitBytes:number;signal?:AbortSignal}>)=>Promise<LaneHostFreeReliefV1>;

/** 📊️ Sums the removals of the plans of a reclaim and ranks the plans by the bytes they hold, largest first, at most `shown` of them. Pure and language-agnostic.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json */
export function summarizeHostFreeReliefV1(plans:readonly Pick<CacheTargetPlanV1,"id"|"totalBytes"|"removals">[]):LaneHostFreeReliefV1{
 const consumers=plans.filter(plan=>plan.totalBytes>0).map(plan=>({id:plan.id,bytes:plan.totalBytes})).sort((a,b)=>b.bytes-a.bytes||(a.id<b.id?-1:1)).slice(0,shown);
 return Object.freeze({freedBytes:plans.reduce((sum,plan)=>sum+plan.removals.reduce((inner,row)=>inner+row.bytes,0),0),consumers:Object.freeze(consumers)});
}

/** 🆘️ The reclaim port that runs `repo cache gc --reclaim=<bytes> --json` in `workspace` (the ledger collector: least recently used first, never a held or recently used unit, progress and cancellation included) and summarizes its plans; a failing collection throws, an aborted `signal` rethrows as an abort.
 * @see ../../../🧹️gc/🔮️growth/♻️derived/🟦️.ts */
export function hostFreeReliefPortV1(options:Readonly<{workspace?:string;run?:NativeReclaimRunV1}>={}):LaneHostFreeReliefPortV1{
 return async request=>{
  request.signal?.throwIfAborted();
  const lines:string[]=[],finished=await(options.run??converse)({directory:options.workspace??process.cwd(),args:["cache","gc","--reclaim="+Math.max(1,Math.floor(request.deficitBytes)),"--area="+hostDiskPolicy.workerAreas.join(","),"--json","--language=en"],environment:{SEMIO_CACHE_BACKGROUND:"1"},signal:request.signal,onOutput:line=>{lines.push(line);},onReport:()=>{}});
  request.signal?.throwIfAborted();
  if(finished.code===130)throw new DOMException("reclaim cancelled","AbortError");
  if(finished.code!==0)throw Error("repo cache gc exited with "+finished.code);
  return summarizeHostFreeReliefV1((JSON.parse(lines.join("\n")) as {plans:readonly Pick<CacheTargetPlanV1,"id"|"totalBytes"|"removals">[]}).plans);
 };
}

/** 💬️ The refusal of a lane that stays without room after the bounded wait and one reclaim, in `language`: the deficit in GiB, what was freed, the biggest consumers and the command that frees more. */
export function hostFreeShortTextV1(language:"en"|"de",facts:Readonly<{lane:string;seconds:number;needBytes:number;keepBytes:number;freeBytes:number;deficitBytes:number;relief:LaneHostFreeReliefV1}>):string{
 return laneMessageV1("poolBirthShort",{lane:facts.lane,seconds:facts.seconds,deficit:gib(facts.deficitBytes),need:gib(facts.needBytes),keep:gib(facts.keepBytes),free:gib(facts.freeBytes),freed:gib(facts.relief.freedBytes),bytes:Math.max(1,Math.floor(facts.deficitBytes)),consumers:facts.relief.consumers.length===0?laneMessageV1("poolBirthNoConsumers",{},language):facts.relief.consumers.map(row=>row.id+" ("+gib(row.bytes)+" GiB)").join(", ")},language);
}
