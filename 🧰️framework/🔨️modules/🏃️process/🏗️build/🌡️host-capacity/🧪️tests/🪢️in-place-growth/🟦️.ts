/** 🪢️ Contract: a running grant that asks to grow in place (the graph plan of a slice worker, which waits behind memory that only it could return) is a stalled holder like a grant that waits for a growth beside it: when every grant that is not lent stalls and nothing is admitted, the hold-and-wait is resolved by preempting it instead of starving the queue for ever, and the verdict of every case equals the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {hostGrowthLabelV1,hostStalledGrantV1,readHostCapacityPolicyV1,resolveHostHoldAndWaitV1,type HostGrantV1,type HostWaiterV1} from "../../🟦️.ts";
import base from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,{kind:string;victims?:string[];releasedMegabytes?:number}>;})();
const policy=readHostCapacityPolicyV1({...base.policy,wait:{...base.policy.wait,deadlockMilliseconds:fixture.deadlockMilliseconds}} as never);
type Case=typeof fixture.cases[number];
const request=(id:string,megabytes:number,more:object={})=>({id,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,...more});
const facts=(item:Case)=>{
 const ledger=item.grants.map(row=>({id:row.id,operation:row.id.startsWith("plan")?"graph-plan":"command",jobs:1,cpu:1,reservedMegabytes:row.reserved,admittedAtMs:row.admittedMs,observedMegabytes:row.observed,pid:1,bootAtMs:0,priority:row.priority,label:row.id.startsWith("plan")?"graph-plan":row.id,..."lent" in row?{lentSinceMs:1}:{}}) as unknown as HostGrantV1);
 const growths=item.growths.map(row=>({request:row.inPlace?request(row.grant,item.grants.find(grant=>grant.id===row.grant)!.reserved+row.megabytes,{label:"graph-plan"}):request(`${row.grant}-ask`,row.megabytes,{operation:"cargo-growth",label:hostGrowthLabelV1(row.grant)}),arrivedAtMs:row.arrivedMs,pid:1,...row.inPlace?{upgrade:true}:{}}) as unknown as HostWaiterV1);
 const queued=item.queued.map(row=>({request:request(row.id,row.megabytes),arrivedAtMs:1,pid:2}) as unknown as HostWaiterV1),waiters=[...growths,...queued];
 return {ledger,waiters,decisions:waiters.map(row=>({id:row.request.id,verdict:"wait" as const})),spareMegabytes:item.spareMegabytes,nowMs:fixture.nowMs};
};

for(const item of fixture.cases)test(`resolution: ${item.name} equals the oracle`,()=>{
 const verdict=resolveHostHoldAndWaitV1(policy,facts(item)),want=expected[item.name]!;
 expect<string>(verdict.kind).toBe(want.kind);
 if(verdict.kind==="preempt"){expect(verdict.victims).toEqual(want.victims!);expect(verdict.releasedMegabytes).toBe(want.releasedMegabytes!);}
});

test("the failure of 2026-11-29: the graph plan that waits to grow in place is the victim and the queue is served",()=>{
 const verdict=resolveHostHoldAndWaitV1(policy,facts(fixture.cases[0]!));
 expect(verdict).toMatchObject({kind:"preempt",victims:["plan-aaaa1111"],releasedMegabytes:3073});
});

test("an in-place growth belongs to its own live grant that is not lent, a plain request to none",()=>{
 const item=fixture.cases[0]!,{ledger,waiters}=facts(item);
 expect(hostStalledGrantV1(ledger,waiters[0]!)).toBe("plan-aaaa1111");
 expect(hostStalledGrantV1(ledger,waiters[1]!),"a request that starts new work").toBeUndefined();
 expect(hostStalledGrantV1([{...ledger[0]!,lentSinceMs:1}],waiters[0]!)).toBeUndefined();
 expect(hostStalledGrantV1([],waiters[0]!)).toBeUndefined();
 expect(hostStalledGrantV1(ledger,{...waiters[0]!,upgrade:undefined}),"not an upgrade").toBeUndefined();
});
