/** 🌊️ Contract: a request that waited past the aging bound heads the line against a stream of interactive requests. An interactive request still runs before a younger batch head (interactive before batch), but once the head aged it is no longer passed: the stream is drained behind it and a smaller later request is admitted only when it fits beside what the head needs, so backfilling can never delay it. The admission second equals the independent Python oracle; without aging the same stream starves the head.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../../🟦️.ts";
import base from "../../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",origin=1000000;
const oracle=(()=>{const done=Bun.spawnSync([python,"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🧫️fixtures/🔣️.json",import.meta.url))]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {agedAtSecond:number|null;neverAgedAtSecond:number|null};})();
const policyOf=(wait:Record<string,unknown>)=>readHostCapacityPolicyV1({...base.policy,wait:{...base.policy.wait,headOfLineMilliseconds:60000,interactiveAhead:true,...wait}} as never);
const request=(id:string,megabytes:number,priority:"batch"|"interactive")=>({id,operation:"command",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const grant=(id:string,megabytes:number,admittedAtMs:number):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs,observedMegabytes:megabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0}) as never;
const sample=(now:number,used:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:16,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.totalMegabytes-fixture.foreignMegabytes-used,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null}) as never;

const scenario=(wait:Record<string,unknown>)=>{
 const policy=policyOf(wait),{stream}=fixture;
 let ledger:HostGrantV1[]=stream.initialEndSeconds.map((end,at)=>grant(`seed${at}`,stream.megabytes,origin-3600000));
 const ends=new Map<string,number>(stream.initialEndSeconds.map((end,at)=>[`seed${at}`,end]));
 let queue:HostWaiterV1[]=[{request:request("head",fixture.head.megabytes,"batch"),arrivedAtMs:origin,pid:1,startMs:1}],arrivals=0,admittedAt:number|null=null;
 for(let second=0;second<fixture.horizonSeconds&&admittedAt===null;second+=fixture.stepSeconds){
  const now=origin+second*1000;
  ledger=ledger.filter(row=>!(ends.has(row.id)&&ends.get(row.id)!<=second));
  if(second%stream.arrivalEverySeconds===0)queue.push({request:request(`stream${arrivals++}`,stream.megabytes,"interactive"),arrivedAtMs:now,pid:1,startMs:1});
  const evaluation=evaluateHostCapacityV1(policy,sample(now,ledger.reduce((sum,row)=>sum+row.reservedMegabytes,0)),ledger,queue,now);
  for(const row of evaluation.decisions.filter(decision=>decision.verdict==="admit")){
   if(row.id==="head"){admittedAt=second;continue;}
   ledger=[...ledger,grant(row.id,row.reservedMegabytes,now)];ends.set(row.id,second+stream.runSeconds);
  }
  queue=queue.filter(waiter=>!evaluation.decisions.some(decision=>decision.id===waiter.request.id&&decision.verdict==="admit"));
 }
 return admittedAt;
};

test("an aged batch head is admitted the second the oracle names although interactive requests keep arriving; without aging the same stream starves it",()=>{
 expect(oracle.agedAtSecond).not.toBeNull();
 expect(scenario({})).toBe(oracle.agedAtSecond);
 expect(oracle.agedAtSecond!).toBeLessThanOrEqual(fixture.agingSeconds+fixture.stream.runSeconds+fixture.stepSeconds);
 expect(scenario({agingMilliseconds:fixture.horizonSeconds*10000})).toBe(oracle.neverAgedAtSecond);
 expect(oracle.neverAgedAtSecond).toBeNull();
});

const round=(headWaitedSeconds:number,usedMegabytes:number,streamMegabytes:number)=>{
 const policy=policyOf({}),now=origin+headWaitedSeconds*1000,ledger=[grant("running",usedMegabytes,origin-3600000)];
 const queue:HostWaiterV1[]=[{request:request("head",fixture.head.megabytes,"batch"),arrivedAtMs:origin,pid:1,startMs:1},{request:request("stream",streamMegabytes,"interactive"),arrivedAtMs:now-1000,pid:1,startMs:1}];
 return evaluateHostCapacityV1(policy,sample(now,usedMegabytes),ledger,queue,now).decisions.find(row=>row.id==="stream")!;
};

test("an interactive request runs before a younger batch head and is held behind it once it aged (backfill before that is covered by the backfill suite)",()=>{
 const small=fixture.stream.megabytes,room=fixture.totalMegabytes-fixture.foreignMegabytes-fixture.floorMegabytes;
 expect(round(fixture.agingSeconds-60,room-small-small,small),"batch head still young: interactive before batch").toMatchObject({verdict:"admit"});
 expect(round(fixture.agingSeconds+60,room-small-small,small),"head aged and blocked: nothing passes it").toMatchObject({verdict:"wait",reason:"queue-order"});
});
