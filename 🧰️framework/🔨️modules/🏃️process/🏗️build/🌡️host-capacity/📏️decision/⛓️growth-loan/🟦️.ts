import type {HostCapacityPolicyV1,HostGrantV1,HostWaiterV1} from "../🟦️.ts";

/** ⛓️ Identifies growth requests whose live parent has waited through the declared deadlock bound. */
export function stalledHostGrowthsV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):readonly Readonly<{parent:string;waiter:HostWaiterV1}>[]{
 const limit=policy.wait.deadlockMilliseconds;if(limit===undefined)return [];
 return waiters.flatMap(waiter=>{const label=waiter.request.label;if(!label?.startsWith("unit-growth:"))return [];const parent=label.slice(12);return nowMs-waiter.arrivedAtMs>=limit&&ledger.some(grant=>grant.id===parent&&grant.lentSinceMs===undefined)?[{parent,waiter}]:[];});
}

/** 💤️ Recognizes only plain grants observed below the authored idle release share. */
export function blockedHostGrantV1(policy:HostCapacityPolicyV1,grant:HostGrantV1,nowMs:number):boolean{
 const idle=policy.memory.idle,limit=policy.wait.deadlockMilliseconds,low=grant.lowSinceMs,observed=grant.observedMegabytes;
 return idle!==undefined&&limit!==undefined&&low!==undefined&&observed!==null&&nowMs-low>=limit&&observed*10000<grant.reservedMegabytes*(idle.releaseBasisPoints??idle.observedBasisPoints)&&grant.lentSinceMs===undefined&&grant.quiet!==true&&grant.holder===undefined&&grant.operation!=="graph-plan"&&grant.label!=="graph-farm"&&!grant.label?.startsWith("unit-growth:");
}

/** 🤲️ Temporarily books the blocked plain grants at their observed memory. */
export function lendIdleToStalledGrowthV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):readonly HostGrantV1[]|undefined{
 const stalled=stalledHostGrowthsV1(policy,ledger,waiters,nowMs);if(stalled.length===0)return undefined;
 const parents=new Set(stalled.map(row=>row.parent));let changed=false;
 const rows=ledger.map(grant=>{if(parents.has(grant.id)||!blockedHostGrantV1(policy,grant,nowMs))return grant;const amount=Math.ceil(grant.observedMegabytes!);if(amount>=grant.reservedMegabytes)return grant;changed=true;return Object.freeze({...grant,reservedMegabytes:amount});});
 return changed?Object.freeze(rows):undefined;
}

/** 🔎️ Reports the same stalled waiters and blocked charges used by the loan. */
export function hostWaitForCyclesV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number){
 const stalled=stalledHostGrowthsV1(policy,ledger,waiters,nowMs),parents=new Set(stalled.map(row=>row.parent));
 const blocked=ledger.filter(grant=>!parents.has(grant.id)&&blockedHostGrantV1(policy,grant,nowMs)&&Math.ceil(grant.observedMegabytes!)<grant.reservedMegabytes);
 if(blocked.length===0)return [];
 return stalled.map(({parent,waiter})=>Object.freeze({parent,waiter:waiter.request.id,waitedMilliseconds:Math.max(0,nowMs-waiter.arrivedAtMs),needMegabytes:waiter.request.fixedMegabytes+waiter.request.minimumJobs*waiter.request.perJobMegabytes,blocked,blockedObservedMegabytes:blocked.reduce((sum,grant)=>sum+grant.observedMegabytes!,0),blockedChargedMegabytes:blocked.reduce((sum,grant)=>sum+grant.reservedMegabytes,0)}));
}
