import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd(),input=JSON.parse(readFileSync(process.argv[2]!,"utf8")),pid=Number(process.argv[3]);
const module=pathToFileURL(resolve(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts")).href;
const {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,hostBackfillBoundMillisecondsV1}=await import(module);
const policyFile="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
const policy=readHostCapacityPolicyV1(JSON.parse(readFileSync(policyFile,"utf8")).hostCapacity);
const at=input.host.atMs,grants=input.grants,waiters=input.waiters,own=waiters.find((row:{pid:number})=>row.pid===pid);
if(!own)throw Error("The requested waiting process is absent from the capture");
const evaluated=(queue:unknown[],host=input.host,ledger=grants)=>evaluateHostCapacityV1(policy,withUnmanagedHostV1(host,ledger,input.warden.foreign.megabytes),ledger,queue,at);
const base=evaluated(waiters),head=base.decisions[0],small=base.decisions.find((row:{id:string})=>row.id===own.request.id);
const before=waiters.find((row:{request:{id:string}})=>row.request.id===head.id);
const committed=grants.filter((row:{lentSinceMs?:number})=>row.lentSinceMs===undefined);
const drained=committed.reduce((sum:number,row:{observedMegabytes:number|null;reservedMegabytes:number})=>sum+(row.observedMegabytes??row.reservedMegabytes),0);
const withoutOtherWaiters=evaluated([own]),afterDrain=evaluated(waiters,{...input.host,availableMegabytes:Math.min(input.host.totalMegabytes,input.host.availableMegabytes+drained)},[]);
const rows=(decisions:typeof base.decisions)=>decisions.map(({id,verdict,reason,reservedMegabytes}:{id:string;verdict:string;reason:string;reservedMegabytes:number})=>({id,verdict,reason,reservedMegabytes}));
if(JSON.stringify(rows(base.decisions))!==JSON.stringify(rows(input.evaluation.decisions)))throw Error("Captured decisions do not reproduce on the current policy");
const verdict=(state:typeof base,id:string)=>state.decisions.find((row:{id:string})=>row.id===id);
console.log(JSON.stringify({head:{...head,label:before?.request.label,waitSeconds:Math.round((at-before.arrivedAtMs)/1000)},small:{...small,waitSeconds:Math.round((at-own.arrivedAtMs)/1000)},
 headroomMegabytes:base.headroomMegabytes,unrealizedMegabytes:base.unrealizedMegabytes,loadRoom:base.loadRoom,drainedRoomMegabytes:base.reachableMegabytes,backfillMilliseconds:hostBackfillBoundMillisecondsV1(policy,grants),
 smallWithoutOtherWaiters:verdict(withoutOtherWaiters,own.request.id),headAfterDrain:verdict(afterDrain,head.id),smallAfterDrain:verdict(afterDrain,own.request.id)}));
