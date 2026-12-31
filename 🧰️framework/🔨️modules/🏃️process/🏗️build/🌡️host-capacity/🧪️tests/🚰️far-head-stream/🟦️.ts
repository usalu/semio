/** 🚰️ Contract: a stream of smaller requests never passes a head of the line for ever. Replayed round by round through the decision, a head that fits once the running work ends starts although one more smaller request arrives every few seconds and fewer than `wait.maximumBypasses` of them ever run at once; the start and the number of requests that ran ahead equal an independent Python oracle under the pinned policy, and under the shipped policy (light lane and backfill horizon included) the head starts within `wait.starvedMilliseconds` and one run.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`decideHostCapacityV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {pinnedBuildPolicyV1,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),base=1000000000;
const policyOf=(value:unknown)=>readHostCapacityPolicyV1((value as {hostCapacity:unknown}).hostCapacity);
const request=(id:string,megabytes:number)=>({id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const grant=(id:string,megabytes:number,admittedAtMs:number):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs,observedMegabytes:megabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0});

const replay=(policy:HostCapacityPolicyV1,world:Readonly<{unmanagedMegabytes:number;holders:readonly (readonly number[])[]}>=fixture)=>{
 const {stream,tickSeconds:tick,totalMegabytes:total}=fixture;
 let running=world.holders.map(([megabytes,ends],at)=>({grant:grant(`holder${at}xxxxxxx`,megabytes!,base-600000),ends:ends!})),queue:HostWaiterV1[]=[{request:request("headxxxxxxxx",fixture.headMegabytes),arrivedAtMs:base,pid:1,startMs:1}],started=0;
 for(let second=0;second<=fixture.untilSeconds;second+=tick){
  const now=base+second*1000;
  running=running.filter(row=>row.ends>second);
  if(second>0&&second%stream.everySeconds===0)queue.push({request:request(`later${String(second).padStart(6,"0")}`,stream.megabytes),arrivedAtMs:now,pid:1,startMs:1});
  const ledger=running.map(row=>row.grant),held=ledger.reduce((sum,row)=>sum+row.reservedMegabytes,0);
  const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:64,totalMegabytes:total,availableMegabytes:total-world.unmanagedMegabytes-held,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
  const admitted=evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(row=>row.verdict==="admit");
  if(admitted.some(row=>row.id==="headxxxxxxxx"))return {headStartsSeconds:second,startedAhead:started};
  for(const row of admitted)running.push({grant:grant(row.id,row.reservedMegabytes,now),ends:second+stream.runSeconds});
  queue=queue.filter(waiter=>!admitted.some(row=>row.id===waiter.request.id));
  started+=admitted.length;
 }
 return {headStartsSeconds:null,startedAhead:started};
};

test("a head of the line under an unending stream of smaller requests starts when the independent Python oracle says it does",()=>{
 const done=Bun.spawnSync([python,"-I",oracle],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});
 expect(done.exitCode,new TextDecoder().decode(done.stderr)).toBe(0);
 expect(replay(policyOf(pinnedBuildPolicyV1))).toEqual(JSON.parse(new TextDecoder().decode(done.stdout)));
});

test("under the shipped policy the head starts within the starved bound and one run",()=>{
 const policy=policyOf(shipped),found=replay(policy,fixture.shippedWorld);
 expect(found.startedAhead,"the count of running requests alone never stops the stream").toBeGreaterThan(policy.wait.maximumBypasses);
 expect(found.headStartsSeconds).not.toBeNull();
 expect(found.headStartsSeconds!).toBeLessThanOrEqual(policy.wait.starvedMilliseconds!/1000+fixture.stream.runSeconds);
});
