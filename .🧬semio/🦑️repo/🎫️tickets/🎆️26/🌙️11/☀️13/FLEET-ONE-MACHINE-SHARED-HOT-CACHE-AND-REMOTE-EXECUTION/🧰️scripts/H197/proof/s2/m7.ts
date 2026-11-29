import{hostBudgetBucketOfV1,type HostBudgetPlanV1}from"./m25.ts";

/** 🧺️ One thing a collector could delete: the purpose it belongs to, its id, its bytes and when it was last used. */
export type HostBudgetCandidateV1=Readonly<{purpose:string;id:string;bytes:number;lastUseMs:number}>;
/** 🎯️ One thing chosen for deletion, with the last-use bucket it fell into. */
export type HostBudgetVictimV1=Readonly<{purpose:string;id:string;bytes:number;bucket:number;lastUseMs:number}>;
export type HostBudgetVictimPlanV1=Readonly<{victims:readonly HostBudgetVictimV1[];plannedBytes:Readonly<Record<string,number>>;freedBytes:Readonly<Record<string,number>>;shortBytes:Readonly<Record<string,number>>}>;

/** 🎯️ Turns the planned evictions (an amount per purpose and last-use bucket) into the set of victims: per purpose, in the order the plan evicts them, the candidates in the planned buckets or older, the oldest first (ties by id), whole candidates until the planned bytes (at most `cycleBytes` of the purpose when given) are reached; never a candidate younger than the youngest planned bucket, so nothing in use is chosen; a purpose that cannot reach its bytes reports the `shortBytes`. Pure and language-agnostic: the Python model and a SQLite window query beside the tests choose the same victims.
 * @see ../🧬️schema/🔣️.json */
export function hostBudgetVictimsV1(input:Readonly<{nowMs:number;evictions:HostBudgetPlanV1["evictions"];cycleBytes:Readonly<Record<string,number>>;candidates:readonly HostBudgetCandidateV1[]}>):HostBudgetVictimPlanV1{
 const order:string[]=[],planned:Record<string,number>={},youngest:Record<string,number>={};
 for(const eviction of input.evictions){
  if(!(eviction.purpose in planned)){order.push(eviction.purpose);planned[eviction.purpose]=0;youngest[eviction.purpose]=Infinity;}
  planned[eviction.purpose]=planned[eviction.purpose]!+eviction.bytes;youngest[eviction.purpose]=Math.min(youngest[eviction.purpose]!,eviction.bucket);
 }
 const victims:HostBudgetVictimV1[]=[],targets:Record<string,number>={},freed:Record<string,number>={},short:Record<string,number>={};
 for(const purpose of order){
  const target=purpose in input.cycleBytes?Math.min(planned[purpose]!,input.cycleBytes[purpose]!):planned[purpose]!;
  targets[purpose]=target;
  const pool=input.candidates.filter(candidate=>candidate.purpose===purpose).map(candidate=>({candidate,bucket:hostBudgetBucketOfV1(input.nowMs-candidate.lastUseMs)})).filter(row=>row.bucket>=youngest[purpose]!).sort((a,b)=>a.candidate.lastUseMs-b.candidate.lastUseMs||(a.candidate.id<b.candidate.id?-1:a.candidate.id>b.candidate.id?1:0));
  let got=0;
  for(const row of pool){
   if(got>=target)break;
   victims.push({purpose,id:row.candidate.id,bytes:row.candidate.bytes,bucket:row.bucket,lastUseMs:row.candidate.lastUseMs});got+=row.candidate.bytes;
  }
  freed[purpose]=got;short[purpose]=Math.max(0,target-got);
 }
 return{victims,plannedBytes:targets,freedBytes:freed,shortBytes:short};
}
