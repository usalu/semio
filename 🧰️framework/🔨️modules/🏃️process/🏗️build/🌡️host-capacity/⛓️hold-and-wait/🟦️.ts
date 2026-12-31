import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {bindCatalogV1,textV1,type TextValuesV1} from "../../../📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import outOfReachTexts from "./📖️texts/🔣️.json" with {type:"json"};
import {observedTreeTotalsV1} from "../📏️decision/👁️observation/🟦️.ts";
import {chargedHostMegabytesV1,hostFloorMegabytesV1,hostGrowthOfV1,hostGrowthParentV1,HostCapacityRefusedV1,type HostCapacityPolicyV1,type HostDecisionV1,type HostGrantV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../📏️decision/🟦️.ts";

/** ⛓️ What one resolution of a hold-and-wait looks at: the live grants, the queue, what the decision of this very round said about every request, the memory that is spare right now (the headroom of the evaluation) and the clock. */
export type HostHoldAndWaitFactsV1=Readonly<{ledger:readonly HostGrantV1[];waiters:readonly HostWaiterV1[];decisions:readonly Pick<HostDecisionV1,"id"|"verdict">[];spareMegabytes:number;nowMs:number}>;

/** 🩺️ How a hold-and-wait ends: `none` (some grant can still make progress) or `preempt` (the `victims` release their grants, which frees `releasedMegabytes` for the waiting growths of the others; `holders` names every grant that waited). A growth that declared a reduced floor never waits this long: the reduced start of `decideHostCapacityV1` runs it below its estimate as soon as the spare memory carries the floor. */
export type HostHoldAndWaitVerdictV1=Readonly<{kind:"none"}>|Readonly<{kind:"preempt";victims:readonly string[];releasedMegabytes:number;holders:readonly string[];waitedMilliseconds:number}>;

const none:HostHoldAndWaitVerdictV1=Object.freeze({kind:"none"});
const needOf=(request:HostRequestV1):number=>request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes;
/** 🥇️ The order in which hold-and-wait takes grants back: `speculative` work first (-1), then `batch` (0), then every other class (1); within a class the youngest grant goes first. A pure function that every language ports as written.
 * @see ../🧪️tests/🧗️ladder/🐍️.py */
export const hostVictimRankV1=(grant:Pick<HostGrantV1,"priority"|"operation">):number=>{const priority=grant.priority??(grant.operation==="command"?"batch":"interactive");return priority==="speculative"?-1:priority==="batch"?0:1;};
const priorityOf=hostVictimRankV1;
const heldOf=(policy:HostCapacityPolicyV1,grant:HostGrantV1,nowMs:number):number=>grant.observedMegabytes===null?grant.retainReservation===true?chargedHostMegabytesV1(policy,grant,nowMs):grant.reservedMegabytes:grant.retainReservation===true?Math.max(chargedHostMegabytesV1(policy,grant,nowMs),grant.observedMegabytes):nowMs-(grant.resumedAtMs??grant.admittedAtMs)<(grant.rampMilliseconds??policy.memory.rampMilliseconds)?Math.max(grant.reservedMegabytes,grant.observedMegabytes):grant.observedMegabytes;

/** 🧲️ The live grant a waiting request keeps from progressing: the grant whose work it grows beside it (label `unit-growth:<grant id>`, `hostGrowthOfV1`) or the grant it grows in place (an upgrade request carries the id of its own live grant, as the graph plan of a slice worker does that asks for more memory in the very grant it holds: it waits behind memory that only it could return), `undefined` for every request that starts new work or whose grant is lent.
 * @see ../🧪️tests/🪢️in-place-growth/🟦️.ts */
export function hostStalledGrantV1(ledger:readonly Pick<HostGrantV1,"id"|"lentSinceMs">[],waiter:Pick<HostWaiterV1,"request"|"upgrade">):string|undefined{
 return hostGrowthOfV1(ledger,waiter)??(waiter.upgrade===true&&ledger.some(grant=>grant.id===waiter.request.id&&grant.lentSinceMs===undefined)?waiter.request.id:undefined);
}

/** 🪢️ Resolves a hold-and-wait: every running grant (one that no other grant owns) waits for the growth of its own work (requests labelled `unit-growth:<grant id>`, or its own in-place growth) for at least `wait.deadlockMilliseconds`, and this round's decision admitted nothing, so nothing is left that could return memory and the queue would wait for ever. Grants are preempted, lowest priority first, then the youngest (it lost the least running time; its finished units stay cached and it is queued again), then by id, and only as many as it takes for a waiting growth of a grant that stays, or any waiting request, to fit what is spare and what they release. A pure function of the facts: the gate applies it under the ledger lock and tells the victims through the preempt marker. Without that fit (nothing could ever be admitted) it answers `none`: the unreachable rule refuses the request.
 * @see ../🧪️tests/⛓️hold-and-wait/🟦️.ts
 * @see ../🧪️tests/⛓️hold-and-wait/🐍️oracle/🐍️.py */
export function resolveHostHoldAndWaitV1(policy:HostCapacityPolicyV1,facts:HostHoldAndWaitFactsV1):HostHoldAndWaitVerdictV1{
 const limit=policy.wait.deadlockMilliseconds;
 if(limit===undefined||facts.decisions.some(row=>row.verdict==="admit"))return none;
 const roots=facts.ledger.filter(grant=>grant.lentSinceMs===undefined&&hostGrowthParentV1(grant.label)===undefined);
 const growths=facts.waiters.filter(waiter=>hostStalledGrantV1(facts.ledger,waiter)!==undefined).sort((left,right)=>left.arrivedAtMs-right.arrivedAtMs||(left.request.id<right.request.id?-1:1));
 const stalled=new Set(growths.filter(waiter=>facts.nowMs-waiter.arrivedAtMs>=limit).map(waiter=>hostStalledGrantV1(facts.ledger,waiter)!));
 if(roots.length===0||roots.some(grant=>!stalled.has(grant.id)))return none;
 const spare=facts.spareMegabytes;
 const rank=[...roots].sort((left,right)=>priorityOf(left)-priorityOf(right)||right.admittedAtMs-left.admittedAtMs||(left.id<right.id?-1:1));
 const victims:string[]=[];let released=0;
 for(const grant of rank){
  victims.push(grant.id);released+=facts.ledger.reduce((sum,row)=>sum+(row.id===grant.id||hostGrowthParentV1(row.label)===grant.id?heldOf(policy,row,facts.nowMs):0),0);
  if(facts.waiters.some(waiter=>!victims.includes(hostStalledGrantV1(facts.ledger,waiter)??hostGrowthParentV1(waiter.request.label)??"")&&needOf(waiter.request)<=spare+released))
   return Object.freeze({kind:"preempt",victims:Object.freeze(victims),releasedMegabytes:released,holders:Object.freeze(roots.map(row=>row.label??row.operation)),waitedMilliseconds:Math.max(...growths.map(waiter=>facts.nowMs-waiter.arrivedAtMs))});
 }
 return none;
}

/** 🧮️ What this host could give out even if every grant of ours ended right now: the memory above the floor that the host holds free, that our grants hold or, while the pressure is not normal, that the compressor share the sample withholds (`memory.compressedReclaimBasisPoints` of the compressed memory, credited as available only at normal pressure) would free, within the authored budget share of the machine, and the part of the machine that other applications hold. */
export function hostPossibleMegabytesV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes"|"availableMegabytes">&Partial<Pick<HostSampleV1,"pressure"|"compressedMegabytes">>,ledger:readonly Pick<HostGrantV1,"observedMegabytes"|"reservedMegabytes"|"lentSinceMs">[]):Readonly<{floorMegabytes:number;possibleMegabytes:number;foreignMegabytes:number}>{
 const floor=hostFloorMegabytesV1(policy,host),ours=observedTreeTotalsV1(ledger.filter(grant=>grant.lentSinceMs===undefined),grant=>grant.reservedMegabytes);
 const withheld=host.pressure===undefined||host.pressure==="normal"||host.compressedMegabytes==null?0:Math.floor(host.compressedMegabytes*(policy.memory.compressedReclaimBasisPoints??0)/10000),drained=Math.min(host.availableMegabytes+withheld+ours,host.totalMegabytes);
 return Object.freeze({floorMegabytes:floor,possibleMegabytes:Math.max(0,Math.min(drained-floor,Math.floor(Math.max(0,host.totalMegabytes-floor)*policy.memory.budgetBasisPoints/10000))),foreignMegabytes:Math.max(0,host.totalMegabytes-drained)});
}

/** ⏲️ Whether a growth that waited past its deadline can never be served while resident services run: its least need (`minimumMegabytes`) exceeds what this host could give out without the memory the `interactive-service` grants hold (`possibleMegabytes`, their resident `serviceMegabytes` left out) yet fits with it. Waiting longer cannot help (a service never ends by itself), so the answer is `refuse`; before the deadline, or when the services are not what keeps it from its least (it fits without them, or no host state serves it at all and the unreachable rule decides), the answer is `wait`. A pure function that every language ports as written.
 * @see ../🧪️tests/🛟️capacity-starvation/🟦️.ts */
export function hostGrowthPastDeadlineV1(policy:HostCapacityPolicyV1,facts:Readonly<{waitedMilliseconds:number;minimumMegabytes:number;host:Pick<HostSampleV1,"totalMegabytes"|"availableMegabytes">;ledger:readonly HostGrantV1[];deadlineMilliseconds:number}>):Readonly<{verdict:"wait"|"refuse";possibleMegabytes:number;serviceMegabytes:number}>{
 const services=facts.ledger.filter(grant=>grant.operation==="interactive-service"&&grant.lentSinceMs===undefined),serviceMegabytes=services.reduce((sum,grant)=>sum+(grant.observedMegabytes??grant.reservedMegabytes),0);
 const possibleMegabytes=hostPossibleMegabytesV1(policy,facts.host,facts.ledger.filter(grant=>!services.includes(grant))).possibleMegabytes;
 const blocked=facts.waitedMilliseconds>=facts.deadlineMilliseconds&&facts.minimumMegabytes>possibleMegabytes&&facts.minimumMegabytes<=possibleMegabytes+serviceMegabytes;
 return Object.freeze({verdict:blocked?"refuse":"wait",possibleMegabytes,serviceMegabytes});
}

/** 🎯️ The least memory a request must get to run at all: its reduced floor, else its declared minimum, else its fixed memory plus the memory of its least jobs (a request that declares no minimum cannot start below what its least jobs need), never below the policy minimum a reduced start needs. A host that can never give out that much cannot serve the request, however long it waits. A pure function that every language ports as written. */
export function hostLeastMegabytesV1(policy:HostCapacityPolicyV1,request:Pick<HostRequestV1,"minimumMegabytes"|"floorMegabytes"|"fixedMegabytes"|"minimumJobs"|"perJobMegabytes">):number{
 return Math.max(policy.estimates.minimumMegabytes,request.floorMegabytes??request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes);
}

/** 🚧️ Starts, keeps or ends the timer of an unreachable request: the moment since which its least need exceeded everything the host could give out, `undefined` once it fits again, so memory that other applications give back for a moment restarts the count. */
export function hostUnreachableSinceV1(previous:number|undefined,facts:Readonly<{leastMegabytes:number;possibleMegabytes:number;nowMs:number}>):number|undefined{
 return facts.leastMegabytes>facts.possibleMegabytes?previous??facts.nowMs:undefined;
}

/** 🧭️ What one waiting process has seen of a request that no release of ours can satisfy: since when without a break, when it looked last, and the most the host could have given in that time. */
export type HostOutOfReachV1=Readonly<{sinceMs:number;seenMs:number;mostMegabytes:number}>;

/** 🧭️ Follows a waiting request over its readings: `undefined` as soon as what can really come free (the figure the head of the line is judged by, `reachableMegabytes` of the decision) carries its least need. A break of more than `gapMilliseconds` between two readings starts anew, because nobody saw what could have come free meanwhile. A pure function.
 * @see ../🧪️tests/🧭️out-of-reach/🟦️.ts */
export function hostOutOfReachV1(previous:HostOutOfReachV1|undefined,facts:Readonly<{atMs:number;leastMegabytes:number;reachableMegabytes:number;gapMilliseconds:number}>):HostOutOfReachV1|undefined{
 if(facts.leastMegabytes<=facts.reachableMegabytes)return undefined;
 const held=previous!==undefined&&facts.atMs-previous.seenMs<=facts.gapMilliseconds?previous:undefined;
 return Object.freeze({sinceMs:held?.sinceMs??facts.atMs,seenMs:facts.atMs,mostMegabytes:Math.max(held?.mostMegabytes??0,facts.reachableMegabytes)});
}

/** 🛰️ The other machine whose published line (`<store>/v1/origins/<origin>/waiters.json`, at most five minutes old) shows the most room that carries `needMegabytes` and fewest waiting calls first: `undefined` without a store or such a machine. The store is named by `SEMIO_FLEET_STORE_ROOT`, else by `.cache/f/machine.json` of the checkout of `SEMIO_WORKSPACE_ROOT`; only local files of the replica are read.
 * @see ../🧪️tests/🧭️out-of-reach/🟦️.ts */
export function hostRoomElsewhereV1(environment:Readonly<Record<string,string|undefined>>,needMegabytes:number,nowMs:number):Readonly<{machine:string;room:number}>|undefined{
 const json=(path:string):Record<string,unknown>|undefined=>{try{return JSON.parse(readFileSync(path,"utf8")) as Record<string,unknown>;}catch{return undefined;}};
 const workspace=environment.SEMIO_WORKSPACE_ROOT,store=environment.SEMIO_FLEET_STORE_ROOT||(workspace?json(join(workspace,".cache","f","machine.json"))?.storeRoot:undefined);
 if(typeof store!=="string"||store==="")return undefined;
 const origins=join(store,"v1","origins");let names:string[];
 try{names=readdirSync(origins);}catch{return undefined;}
 const found=names.flatMap(machine=>{const row=json(join(origins,machine,"waiters.json")),room=row?.grantableMegabytes,count=row?.count,at=row?.atMs;return typeof room==="number"&&typeof count==="number"&&typeof at==="number"&&nowMs-at<=300000&&room>=needMegabytes?[{machine,room,count}]:[];}).sort((left,right)=>left.count-right.count||right.room-left.room||(left.machine<right.machine?-1:1))[0];
 return found===undefined?undefined:Object.freeze({machine:found.machine,room:found.room});
}

const OUT_OF_REACH_TEXTS_V1=bindCatalogV1("host-capacity-out-of-reach",outOfReachTexts).catalog;

/** 🚫️ The refusal of a call that was out of reach for the whole window, with the words of `./📖️texts/🔣️.json`: the machine with the room is named when `values` carries `machine` and `room`. Its kind is `memoryUnreachable`, as for every need the machine cannot give.
 * @see ./📖️texts/🔣️.json */
export function hostOutOfReachRefusalV1(language:"en"|"de",values:TextValuesV1):HostCapacityRefusedV1{
 const text=(spoken:"en"|"de"):string=>textV1(OUT_OF_REACH_TEXTS_V1,values.machine===undefined?"refused":"refused-elsewhere",spoken,values);
 return new HostCapacityRefusedV1("memoryUnreachable",text(language),Object.freeze({en:text("en"),de:text("de")}),Object.freeze({...values}));
}

/** 🛟️ Whether a waiting call is never ended as out of reach: it asks to stand aside (`quiet`), shrinks by itself (`elastic`), is needed by another run (`prerequisite`), grows a grant it holds (`upgrade`), serves (`interactive-service`), takes part in another grant (`holder`) or is the growth of a unit.
 * @see ../🧪️tests/🧭️out-of-reach/🟦️.ts */
export function hostOutOfReachExemptV1(request:Pick<HostRequestV1,"operation"|"quiet"|"elastic"|"prerequisite"|"holder"|"label">,upgrade:boolean):boolean{
 return upgrade||request.quiet===true||request.elastic===true||request.prerequisite===true||request.operation==="interactive-service"||request.holder!==undefined||hostGrowthParentV1(request.label)!==undefined;
}

/** 🚫️ Whether an unreachable request is refused now: its need exceeded everything the host could give out for `wait.unreachableMilliseconds`, so waiting cannot help and the stage that asked fails with an actionable message instead of queueing for ever. A policy without the field never refuses.
 * @see ../🧪️tests/⛓️hold-and-wait/🟦️.ts */
export function hostRequestUnreachableV1(policy:HostCapacityPolicyV1,since:number|undefined,nowMs:number):boolean{
 return since!==undefined&&policy.wait.unreachableMilliseconds!==undefined&&nowMs-since>=policy.wait.unreachableMilliseconds;
}
