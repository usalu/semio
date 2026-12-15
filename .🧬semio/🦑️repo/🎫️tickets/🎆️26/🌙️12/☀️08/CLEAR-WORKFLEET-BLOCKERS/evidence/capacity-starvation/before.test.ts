/** 🛟️ Contract: a request the host can never serve is refused as unreachable and holds nothing back, a growth that cannot get its full target takes the minimum it can live with (as a fresh admission does) and a growth that waited past its deadline is refused with a typed reason when only grants that never end keep it from its minimum. The numbers are those of the host that starved for fifteen hours (16 GB, 3276 MB floor, 7223 MB available, a dev server that never ends). Vectors are JSON validated by Ajv, an independent validator.
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🧬️schema/🔣️.json */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import {readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {evaluateHostCapacityV1} from "../../📏️decision/before-decision.ts";
import {hostLeastMegabytesV1,hostPossibleMegabytesV1,hostRequestUnreachableV1,hostUnreachableSinceV1} from "../../⛓️hold-and-wait/before-hold.ts";
const hostGrowthPastDeadlineV1:any=()=>{throw Error("absent before the fix")};
import base from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "./🧬️schema/🔣️.json";

const origin=1_000_000_000,policy=readHostCapacityPolicyV1({...base.policy,memory:{...base.policy.memory,...fixture.memory},wait:{...base.policy.wait,...fixture.wait}} as never);
const host=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:origin,platform:"darwin",cores:16,totalMegabytes:fixture.totalMegabytes,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0}) as never;
const grants=(rows:readonly {id:string;operation:string;reservedMegabytes:number;observedMegabytes:number;retainReservation?:boolean}[]):HostGrantV1[]=>rows.map(row=>({...row,jobs:1,cpu:1,admittedAtMs:origin-3_600_000,pid:1,startMs:1,bootAtMs:0,label:row.id}) as never);
const waiters=(rows:typeof fixture.vectors[number]["waiters"]):HostWaiterV1[]=>rows.map(row=>({request:{id:row.id,operation:row.operation,priority:row.priority,minimumJobs:row.minimumJobs,preferredJobs:row.preferredJobs,fixedMegabytes:row.fixedMegabytes,perJobMegabytes:row.perJobMegabytes,cpuPerJob:1,..."minimumMegabytes" in row?{minimumMegabytes:row.minimumMegabytes}:{},..."upgrade" in row?{retainReservation:true}:{}},arrivedAtMs:origin-row.waitedSeconds*1000,pid:1,startMs:1,..."upgrade" in row?{upgrade:true}:{}}) as never);

test("the vectors satisfy their schema, checked by Ajv",()=>{
 const check=new Ajv({strict:true,allowUnionTypes:true}).compile(schema);
 expect(check(fixture)).toBe(true);
 expect(check({...fixture,vectors:[{...fixture.vectors[0],defect:"Z"}]})).toBe(false);
});

test("A: a cargo request whose least need exceeds what the host can ever reach is unreachable, is refused after the unreachable time and holds back nothing behind it",()=>{
 const vector=fixture.vectors[0]!,ledger=grants(vector.grants),sample=host(vector.availableMegabytes),cargo=waiters(vector.waiters)[0]!.request;
 const least=6657;
 const evaluation=evaluateHostCapacityV1(policy,sample,ledger,waiters(vector.waiters),origin),verdict=Object.fromEntries(evaluation.decisions.map(row=>[row.id,row]));
 expect(evaluation.reachableMegabytes).toBeLessThan(least);
 expect(verdict["cargo-batch-000"]!.verdict).toBe("wait");
 expect(verdict["small-command-01"]!.verdict).toBe("admit");
});

test("A: an unreachable request that waited the aging time still holds nothing back",()=>{
 const vector=fixture.vectors[0]!,aged=vector.waiters.map(row=>row.id==="cargo-batch-000"?{...row,waitedSeconds:2000}:row);
 const evaluation=evaluateHostCapacityV1(policy,host(vector.availableMegabytes),grants(vector.grants),waiters(aged),origin);
 expect(evaluation.decisions.find(row=>row.id==="small-command-01")!.verdict).toBe("admit");
});

test("B: a growth that cannot get its full target takes the minimum it can live with, exactly as a fresh admission would",()=>{
 const vector=fixture.vectors[1]!,sample=host(vector.availableMegabytes),ledger=grants(vector.grants),queue=waiters(vector.waiters);
 const evaluation=evaluateHostCapacityV1(policy,sample,ledger,queue,origin),mine=evaluation.decisions.find(row=>row.id==="gis-component")!;
 expect(evaluation.headroomMegabytes).toBe(1812);
 expect(mine.verdict).toBe("admit");
 expect(mine.reservedMegabytes).toBe(vector.expect.reservedMegabytes!);
 expect(mine.reservedMegabytes).toBeGreaterThanOrEqual(vector.waiters[0]!.minimumMegabytes!);
 expect(mine.reservedMegabytes).toBeLessThan(vector.waiters[0]!.fixedMegabytes);
 const fresh=evaluateHostCapacityV1(policy,host(vector.availableMegabytes+512),ledger.filter(row=>row.id!=="gis-component"),[{...queue[0]!,upgrade:undefined,arrivedAtMs:origin} as never],origin).decisions[0]!;
 expect(fresh.verdict).toBe("admit");
});

test("B: a growth whose minimum does not fit either still waits",()=>{
 const vector=fixture.vectors[1]!,queue=waiters(vector.waiters.map(row=>({...row,minimumMegabytes:2600})));
 const mine=evaluateHostCapacityV1(policy,host(vector.availableMegabytes),grants(vector.grants),queue,origin).decisions[0]!;
 expect(mine.verdict).toBe("wait");
});

for(const row of fixture.deadlines)test("C: "+row.name,()=>{
 const ledger=grants([...fixture.otherGrants,fixture.serviceGrant]),verdict=hostGrowthPastDeadlineV1(policy,{waitedMilliseconds:row.waitedSeconds*1000,minimumMegabytes:row.minimumMegabytes,host:host(row.availableMegabytes),ledger,deadlineMilliseconds:row.priority==="interactive"?policy.wait.deadlineInteractiveMilliseconds!:policy.wait.deadlineBatchMilliseconds!});
 expect(verdict.verdict).toBe(row.expect as "wait");
 expect(verdict.possibleMegabytes).toBe(row.possibleMegabytes);
 expect(verdict.serviceMegabytes).toBe(row.serviceMegabytes);
});
