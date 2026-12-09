import {compressedOwnedV1,memorySafetyActiveV1,memoryMovingNowV1,memoryShortNowV1,memorySafetyReleasingV1,memoryVictimFloorV1,queuedRunV1} from "../🌊️pressure/🟦️.ts";
import type {HostWardenActionV1,HostWardenDecisionV1,HostWardenHostV1,HostWardenPolicyV1,HostWardenSubjectV1} from "../🟦️.ts";

/** 🪓️ What raised the memory safety depth (schema `Trigger`): the compressed memory, the swap in use, the compressed plus swapped memory together, a sustained swap-out rate, or a suspended subject that sat compressed too long. */
export type HostMemorySafetyTriggerV1="compressed-ceiling"|"swap-ceiling"|"backing-ceiling"|"swap-churn"|"swap-exhausted";
/** 🪓️ The verdict of the memory safety law: the depth (2 danger, 1 guard, 0 calm), what raised it, the megabytes to free, the subjects to terminate (SIGTERM, then SIGKILL after the grace), and whether suspending or resuming is barred. */
export type HostMemorySafetyV1=Readonly<{depth:0|1|2;trigger:HostMemorySafetyTriggerV1|null;deficitMegabytes:number;terminate:readonly Readonly<{id:string;trigger:HostMemorySafetyTriggerV1}>[];suspend:readonly string[];suspendBlocked:boolean;resumeBlocked:boolean;underServiceMinimumMegabytes:number}>;
/** 🪓️ What the law reads besides the host and the subjects: whether the swap-out rate was sustained (the leaky swap timer of the decision), and the megabytes of the subjects already ended whose processes still exist (credited as freed). */
export type HostMemorySafetyInputV1=Readonly<{swapSustained:boolean;pending?:ReadonlyMap<string,number>;quietSeconds?:number}>;

/** 🪓️ Whether the swap is nearly full while compressed plus swapped memory is above its guard ceiling: a static hold of this kind never recovers by itself, whoever holds it (a kernel client, a helper), so managed work is ended before the swap runs out. Real headroom decides, never the current swap-file total (macOS grows the swap files on demand and keeps the used part sticky): the free swap plus the growable swap (free space of the swap volume minus `swapDiskReserveMegabytes`) is below `memoryDeficitMinimumMegabytes` while the host is active (`memorySafetyActiveV1`).
 * @see ../🧬️schema/🔣️.json (`Policy.memorySwapFullBasisPoints`) */
export function memorySwapExhaustedV1(policy:HostWardenPolicyV1,host:HostWardenHostV1):boolean{
 const used=host.swapUsedMegabytes,free=host.swapFreeMegabytes??null;
 return used!==null&&free!==null&&used+free>0&&used*10000>=(used+free)*policy.memorySwapFullBasisPoints&&(host.compressedMegabytes??0)+used>=Math.floor(host.totalMegabytes*policy.memoryBackingGuardBasisPoints/10000)&&free+Math.max(0,(host.swapVolumeFreeMegabytes??0)-policy.swapDiskReserveMegabytes)<policy.memoryDeficitMinimumMegabytes&&memorySafetyActiveV1(policy,host);
}

const weightOf=(subject:Pick<HostWardenSubjectV1,"megabytes"|"nonresidentMegabytes"|"stoppedFootprintMegabytes">):number=>Math.max(subject.megabytes,subject.nonresidentMegabytes??0,subject.stoppedFootprintMegabytes??0);
type ShelterV1=Pick<HostWardenSubjectV1,"megabytes"|"nonresidentMegabytes"|"stoppedFootprintMegabytes"|"service"|"underService"|"interactiveService">;
const sheltered=(subject:ShelterV1,underServiceMinimumMegabytes:number):boolean=>subject.interactiveService===true||subject.service===true&&!(subject.underService===true&&weightOf(subject)>=underServiceMinimumMegabytes);

/** 🪓️ The memory safety law of 2026-12-06 (the host panicked with 12.9 GiB compressed and 9 GB swapped while the warden only suspended: a stopped process keeps its compressed memory): compressed and swapped memory count as consumed whoever owns them, and when the compressed memory, the swap in use or both together reach a danger ceiling (shares of the physical memory, `memory*BasisPoints` of the policy), or the swap-out rate stays high with the OS under pressure or a guard ceiling reached by memory that is under pressure now (the guard a recovered host still holds while the law releases never turns a leftover swap-out timer into a danger), managed work is terminated, never suspended: the victims are the largest footprints first (resident plus compressed: the largest consumers), a suspended one before a running one of the same size (it frees its compressed memory without losing progress), then the least work lost per megabyte freed; the last-resort stage and infrastructure after everything else; a subject whose footprint is below `memoryVictimMinimumMegabytes` (or its share of the distance) is never a victim, nor is a run that holds no admission yet (`queuedRunV1`: it waits in the queue of the gate), and a compression below `memoryOwnedShareBasisPoints` owned by our processes raises no ceiling (law of 2026-12-06 evening: idle doors holding 250 to 700 MB were ended as `suspended-compressed` while 7 GB were available and the OS pressure was normal); interactive services and system services never; until the freed megabytes (the ones already ended count) cover the distance to the guard ceilings, at most `memoryTerminateMaximumPerTick` per tick. From a guard ceiling on (reached by compressed memory or while the host is active, never by stale swap or the release hold alone), a subject suspended for `memorySuspendBriefSeconds` is terminated too: suspension is only a brief measure while compressed and swapped memory are below danger. The swap in use is sticky (the OS keeps the pages of idle long-lived processes swapped long after the pressure ended): the swap and the compressed plus swapped ceilings reach danger only while the OS is under pressure or the swap-out rate is sustained, otherwise they stop at guard (admissions held, nothing terminated for them), so stale swap alone never terminates new work; the compressed memory ceiling is a danger ceiling on its own. Pure: no clock, no I/O.
 * Law of 2026-12-07 (one ranking for guard and danger: a subject that is not build-critical (`capCritical`) before a critical one, then a suspended one, then the least sunk progress (elapsed time), then the largest footprint; a critical subject that can be paused is paused first and ended only on a later tick when it still sits suspended above the line; under `swap-churn` or `swap-ceiling` whose swap is not ours (run 12, 2026-12-07: a 375 MB root within its 2925 MB grant was killed at 6.5 GB of swap of which Claude and fseventsd held almost all) (the owned nonresident memory of the subjects is below `memoryChurnManagedShareBasisPoints` of the swap in use) nothing is ended and only what can be paused is paused). Law of 2026-12-07 (three roots, among them a 260 MB door that held nothing, were killed in one tick for `swap-churn`): the deficit is capped to what ending the candidates can relieve (their footprints, never the swap total, which stays used after the processes end), at most one victim is ended per tick unless the compressed or swapped memory still grows (`memoryGrowthMegabytesPerMinute`), a footprint below `memoryVictimTinyMegabytes` (a door, a quiet run) is never a victim, and under `swap-churn` a growing subject that can be suspended is suspended instead of ended. Law of 2026-12-07 (run 14: two pool-children ended seconds after the pause that relieved the swap): a suspended subject is relief, never a victim, and its nonresident memory is not counted as managed share; it stays paused until memory is calm and is ended only at true exhaustion (the swap exhausted or the available memory below the danger line), by the same ranking and never a door.
 * @see ../🧬️schema/🔣️.json (`Policy`)
 * @see ../🧪️tests/🪓️memory-safety/🟦️.test.ts */
export function decideHostMemorySafetyV1(policy:HostWardenPolicyV1,host:HostWardenHostV1,all:readonly HostWardenSubjectV1[],input:HostMemorySafetyInputV1):HostMemorySafetyV1{
 const total=host.totalMegabytes,line=(basis:number):number=>Math.floor(total*basis/10000),compressed=host.compressedMegabytes??0,swap=host.swapUsedMegabytes??0;
 const active=memorySafetyActiveV1(policy,host),released=!active&&memorySafetyReleasingV1(policy,input.quietSeconds);
 const lines=[
  ["compressed-ceiling",compressedOwnedV1(policy,host)?compressed:0,line(policy.memoryCompressedGuardBasisPoints),line(policy.memoryCompressedDangerBasisPoints),true],
  ["swap-ceiling",swap,line(policy.memorySwapGuardBasisPoints),line(policy.memorySwapDangerBasisPoints),active],
  ["backing-ceiling",compressed+swap,line(policy.memoryBackingGuardBasisPoints),line(policy.memoryBackingDangerBasisPoints),active],
 ] as const,short=memoryShortNowV1(policy,host,input.swapSustained),moving=memoryMovingNowV1(policy,host,input.swapSustained),depths=lines.map(([name,value,guard,danger,live])=>name!=="compressed-ceiling"&&!moving?0:live?value>=danger?name==="compressed-ceiling"||short?2:1:value>=guard?1:0:released&&value>=guard?1:0);
 const exhausted=memorySwapExhaustedV1(policy,host),reached=Math.max(exhausted?2:0,...depths) as 0|1|2,live=Math.max(exhausted?2:0,...lines.map(([name,value,guard,danger,on])=>on&&(name==="compressed-ceiling"||moving)?value>=danger?name==="compressed-ceiling"||short?2:1:value>=guard?1:0:0)),churn=input.swapSustained&&(host.pressure!=="normal"||live>=1),depth:0|1|2=churn?2:reached;
 const raised=lines.find(([,value,guard,,live],at)=>depths[at]===reached&&reached>0&&(live||value>=guard)),trigger:HostMemorySafetyTriggerV1|null=depth===0?null:reached===2||!churn?raised?.[0]??"swap-exhausted":"swap-churn";
 const reach=Math.max(policy.memoryDeficitMinimumMegabytes,...lines.map(([,value,guard,,live])=>live||exhausted?value-guard:0)),floor=memoryVictimFloorV1(policy,reach),worsening=(host.compressedGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute||(host.swapGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute;
 const dire=exhausted||host.availableMegabytes<Math.min(policy.dangerMaximumMegabytes,Math.max(policy.dangerMinimumMegabytes,Math.floor(total*policy.dangerBasisPoints/10000)));
 const pending=input.pending??new Map<string,number>(),eligible=(subject:HostWardenSubjectV1):boolean=>subject.infrastructure!==true&&subject.door!==true&&!sheltered(subject,policy.memoryUnderServiceMinimumMegabytes)&&subject.canCancel&&!queuedRunV1(subject)&&weightOf(subject)>=Math.max(floor,policy.memoryVictimTinyMegabytes)&&!pending.has(subject.id);
 const relief=all.filter(eligible).reduce((sum,subject)=>sum+weightOf(subject),0),deficit=depth===2?Math.min(reach,relief):0;
 const terminate:{id:string;trigger:HostMemorySafetyTriggerV1}[]=[],suspend:string[]=[],chosen=new Set<string>();
 let freed=[...pending.values()].reduce((sum,megabytes)=>sum+megabytes,0);
 const take=(subject:HostWardenSubjectV1,because:HostMemorySafetyTriggerV1):void=>{terminate.push({id:subject.id,trigger:because});chosen.add(subject.id);freed+=weightOf(subject);};
 if(depth===2){
  const last=(subject:HostWardenSubjectV1):number=>Number(subject.lastResort===true),critical=(subject:HostWardenSubjectV1):number=>Number(subject.capCritical===true);
  const relieved=all.reduce((sum,subject)=>sum+(subject.suspended?subject.nonresidentMegabytes??0:0),0),owned=host.compressedOwnedMegabytes!=null?Math.max(0,host.compressedOwnedMegabytes-relieved):all.every(subject=>typeof subject.nonresidentMegabytes==="number")?all.reduce((sum,subject)=>sum+(subject.suspended?0:subject.nonresidentMegabytes!),0):null,unmanaged=!exhausted&&(trigger==="swap-churn"||trigger==="swap-ceiling")&&(owned===null||owned*10000<policy.memoryChurnManagedShareBasisPoints*(compressed+swap));
  const victims=all.filter(candidate=>eligible(candidate)&&!chosen.has(candidate.id)).sort((left,right)=>critical(left)-critical(right)||last(left)-last(right)||Number(right.suspended)-Number(left.suspended)||left.elapsedSeconds-right.elapsedSeconds||weightOf(right)-weightOf(left)||left.pid-right.pid);
  const perTick=worsening?policy.memoryTerminateMaximumPerTick:1;
  let acted=0;
  for(const subject of victims){
   if(freed>=deficit||acted>=perTick||terminate.length>=policy.memoryTerminateMaximumPerTick)break;
   const pause=subject.canSuspend&&!subject.suspended&&(subject.capCritical===true||trigger==="swap-churn"&&subject.growing===true);
   if(subject.suspended&&!dire)continue;
   if(subject.pauseIneffective===true&&!dire)continue;
   if(unmanaged&&(owned!==null||!pause))continue;
   acted++;
   if(pause){suspend.push(subject.id);chosen.add(subject.id);continue;}
   take(subject,trigger!);
  }
 }
 return Object.freeze({depth,trigger,deficitMegabytes:deficit,terminate:Object.freeze(terminate),suspend:Object.freeze(suspend),suspendBlocked:depth===2,resumeBlocked:depth===2,underServiceMinimumMegabytes:policy.memoryUnderServiceMinimumMegabytes});
}

/** 🪓️ The decision after the memory safety law: from a guard ceiling on the level is at least guard and holds admissions, at a danger ceiling it is danger with the trigger of the ceiling; no subject is suspended or resumed at danger (a service is still resumed), what the law terminates is one cancel of reason `danger` per subject (it replaces any other action on the subject), and `terminated` names the trigger of each of them for its alarm.
 * @see decideHostMemorySafetyV1 */
export function applyHostMemorySafetyV1(decision:HostWardenDecisionV1,safety:HostMemorySafetyV1,all:readonly (ShelterV1&Pick<HostWardenSubjectV1,"id">)[]):Readonly<{decision:HostWardenDecisionV1;terminated:ReadonlyMap<string,HostMemorySafetyTriggerV1>}>{
 if(safety.depth===0)return{decision,terminated:new Map()};
 const services=new Set(all.filter(subject=>sheltered(subject,safety.underServiceMinimumMegabytes)).map(subject=>subject.id)),terminated=new Map(safety.terminate.map(entry=>[entry.id,entry.trigger] as const));
 const kept:HostWardenActionV1[]=decision.actions.filter(action=>!terminated.has(action.id)&&!(safety.suspendBlocked&&action.action==="suspend")&&!(safety.resumeBlocked&&action.action==="resume"&&!services.has(action.id)));
 const actions=[...kept.filter(action=>!safety.suspend.includes(action.id)),...safety.suspend.map(id=>({action:"suspend" as const,id,reason:"danger" as const})),...safety.terminate.map(entry=>({action:"cancel" as const,id:entry.id,reason:"danger" as const}))];
 const level=safety.depth===2?"danger" as const:decision.level==="calm"?"guard" as const:decision.level,trigger=safety.depth===2||decision.level==="calm"?safety.trigger:decision.trigger;
 return{decision:Object.freeze({...decision,level,hold:true,trigger,actions:Object.freeze(actions)}),terminated};
}
