/** 🛟️ Contract: a request the host can never serve is refused as unreachable within the time its barrier is bounded by, a growth that cannot get its full target takes the minimum it can live with (as a fresh admission does) and a growth that waited past its deadline is refused with a typed reason when only grants that never end keep it from its minimum. The numbers are those of the host that starved for fifteen hours (16 GB, 3276 MB floor, 7223 MB available, a dev server that never ends). Vectors are JSON validated by Ajv, an independent validator.
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🧬️schema/🔣️.json */
import {realHostScheduleV1} from "../../🎫️gate/⏱️schedule/🟦️.ts";
import Ajv from "ajv";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,hostGrowthPastDeadlineV1,hostLeastMegabytesV1,hostPossibleMegabytesV1,hostRequestUnreachableV1,hostUnreachableSinceV1,readHostCapacityPolicyV1,upgradeHostGrantV1,HostCapacityRefusedV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import base from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "./🧬️schema/🔣️.json";

const origin=1_000_000_000,policy=readHostCapacityPolicyV1({...base.policy,memory:{...base.policy.memory,...fixture.memory},wait:{...base.policy.wait,...fixture.wait}} as never);
const host=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:origin,platform:"darwin",cores:16,totalMegabytes:fixture.totalMegabytes,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null}) as never;
const grants=(rows:readonly {id:string;operation:string;reservedMegabytes:number;observedMegabytes:number;retainReservation?:boolean}[]):HostGrantV1[]=>rows.map(row=>({...row,jobs:1,cpu:1,admittedAtMs:origin-3_600_000,pid:1,startMs:1,bootAtMs:0,label:row.id}) as never);
const waiters=(rows:typeof fixture.vectors[number]["waiters"]):HostWaiterV1[]=>rows.map(row=>({request:{id:row.id,operation:row.operation,priority:row.priority,minimumJobs:row.minimumJobs,preferredJobs:row.preferredJobs,fixedMegabytes:row.fixedMegabytes,perJobMegabytes:row.perJobMegabytes,cpuPerJob:1,..."minimumMegabytes" in row?{minimumMegabytes:row.minimumMegabytes}:{},..."upgrade" in row?{retainReservation:true}:{}},arrivedAtMs:origin-row.waitedSeconds*1000,pid:1,startMs:1,..."upgrade" in row?{upgrade:true}:{}}) as never);

test("the vectors satisfy their schema, checked by Ajv",()=>{
 const check=new Ajv({strict:true,allowUnionTypes:true}).compile(schema);
 expect(check(fixture)).toBe(true);
 expect(check({...fixture,vectors:[{...fixture.vectors[0],defect:"Z"}]})).toBe(false);
});

test("A: a cargo request whose least need exceeds what the host can ever reach is unreachable, is refused after the unreachable time, before the aging time that bounds its barrier",()=>{
 const vector=fixture.vectors[0]!,ledger=grants(vector.grants),sample=host(vector.availableMegabytes),cargo=waiters(vector.waiters)[0]!.request;
 const least=hostLeastMegabytesV1(policy,{...cargo,minimumMegabytes:undefined as never});
 expect(least).toBe(6657);
 const reach=hostPossibleMegabytesV1(policy,sample,ledger);
 expect(reach.possibleMegabytes).toBeLessThan(least);
 const since=hostUnreachableSinceV1(undefined,{leastMegabytes:least,possibleMegabytes:reach.possibleMegabytes,nowMs:origin});
 expect(hostRequestUnreachableV1(policy,since,origin+179_999)).toBe(false);
 expect(hostRequestUnreachableV1(policy,since,origin+180_000)).toBe(true);
 expect(policy.wait.unreachableMilliseconds!).toBeLessThan(policy.wait.agingMilliseconds);
 const evaluation=evaluateHostCapacityV1(policy,sample,ledger,waiters(vector.waiters),origin),verdict=Object.fromEntries(evaluation.decisions.map(row=>[row.id,row]));
 expect(evaluation.reachableMegabytes).toBeLessThan(least);
 expect(verdict["cargo-batch-000"]!.verdict).toBe("wait");
});

test("A: an unreachable request that waited the aging time holds nothing back",()=>{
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

for(const language of ["en","de"] as const)test("C: upgradeHostGrantV1 past its deadline throws growthBlocked through in-memory ledger ports when only services keep it from its minimum ("+language+")",async()=>{
 const deadline=policy.wait.deadlineInteractiveMilliseconds!,row=fixture.deadlines[0]!,held=grants([...fixture.otherGrants,fixture.serviceGrant]),mine=held.find(grant=>grant.id==="gis-component")!,lines:string[]=[],removed:string[]=[],written:string[]=[];
 const request={id:"gis-component",operation:"graph-plan",priority:"interactive" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:row.minimumMegabytes+800,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:row.minimumMegabytes,retainReservation:true};
 const ledger={delay:realHostScheduleV1.delay,takeLock:()=>true,releaseLock:()=>undefined,holdsLock:()=>true,writeJson:(path:string)=>{written.push(path);},remove:(path:string)=>{removed.push(path);},queuePath:(directory:string,arrivedAtMs:number,id:string)=>join(directory,arrivedAtMs+"-"+id+".json"),readGrants:()=>held,readWaiters:()=>[] as HostWaiterV1[],sample:async()=>({...host(row.availableMegabytes),atMs:origin+deadline+1000})};
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 let calls=0;
 const failure=await upgradeHostGrantV1({ledger:ledger as never,directory:"memory",policy,request:request as never,control,state:()=>mine,publish:()=>undefined,requested:()=>true,stopped:()=>false,now:()=>origin+(calls++===0?0:deadline+1000),pid:mine.pid,language,write:line=>lines.push(line)}).then(()=>undefined,error=>error as unknown);
 expect(failure).toBeInstanceOf(HostCapacityRefusedV1);
 const refused=failure as HostCapacityRefusedV1;
 expect(refused.refusal).toBe("growthBlocked");
 expect(refused.values).toMatchObject({operation:"graph-plan",limit:deadline/1000,from:mine.reservedMegabytes,minimum:row.minimumMegabytes,possible:row.possibleMegabytes+row.serviceMegabytes,service:row.serviceMegabytes});
 expect(refused.message).toBe(refused.texts[language]);
 expect(refused.texts.en).toContain("Waiting longer cannot help");
 expect(refused.texts.de).toContain("Längeres Warten hilft nicht");
 expect(removed,"the waiter leaves the queue, the run keeps its reservation").toEqual([written[0]!]);
});

for(const vector of fixture.vectors.filter(row=>row.defect==="D"))test("D: "+vector.name,()=>{
 const sample=host(vector.availableMegabytes),ledger=grants(vector.grants),queue=waiters(vector.waiters);
 const evaluation=evaluateHostCapacityV1(policy,sample,ledger,queue,origin),mine=evaluation.decisions[0]!;
 expect(sample.totalMegabytes).toBe(16384);
 expect(mine.verdict).toBe(vector.expect.admitted.length>0?"admit":"wait");
 if(vector.expect.reservedMegabytes!==undefined){
  expect(mine.reservedMegabytes).toBe(vector.expect.reservedMegabytes);
  expect(mine.reason).toBe("shrunk");
  expect(mine.reservedMegabytes).toBeGreaterThanOrEqual(vector.waiters[0]!.minimumMegabytes!);
  expect(mine.reservedMegabytes).toBeLessThan(vector.waiters[0]!.fixedMegabytes+vector.waiters[0]!.perJobMegabytes);
 }
});
