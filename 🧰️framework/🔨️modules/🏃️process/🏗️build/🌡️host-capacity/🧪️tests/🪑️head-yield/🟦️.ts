/** 🪑️ Contract: a head of the line that cannot fit does not idle the host for ever. Smaller requests run ahead of it while it is young, nothing runs ahead while it reserves strictly (from `bypassMilliseconds` until `wait.farHeadMilliseconds` when it is far from starting, else `starvedMilliseconds`), and from then on a request that fits runs ahead only while it fits beside the head once every grant that ran when the head arrived has ended, so those requests never delay the head beyond the end of those grants; a far head past its batch deadline may in addition be delayed by at most `wait.maximumBypasses` requests that fit the room now and run ahead of it; the admitted requests equal an independent Python oracle, the live stall is one of the cases, and a warden that sheds load keeps the gate closed.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostReservationEndMillisecondsV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostReservationEndMillisecondsV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {HOST_WARDEN_POLICY_V1,hostWardenSheddingV1} from "../../🛡️warden/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Case=typeof fixture.cases[number]&{availableMegabytes?:number;grants?:number[][];headMegabytes?:number;stream?:number[]};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {ahead:number[];head:boolean}[];})();
const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=1000000000;
const request=(id:string,megabytes:number)=>({id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});

const play=(row:Case)=>{
 const grants=(row.grants??fixture.grants) as number[][],ledger:HostGrantV1[]=grants.map(([reserved,observed],at)=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:reserved!,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:observed!,priority:"batch",pid:1,startMs:1,bootAtMs:0}));
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes??fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const stream=row.stream??fixture.stream,arrived=now-row.headWaitedSeconds*1000;
 const queue:HostWaiterV1[]=[{request:request("head",row.headMegabytes??fixture.headMegabytes),arrivedAtMs:arrived,pid:1,startMs:1},...stream.map((megabytes,at)=>({request:request(`later${at}xxxxxx`,megabytes),arrivedAtMs:arrived+at+1,pid:1,startMs:1}))];
 const admitted=evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id);
 return {ahead:stream.flatMap((_,at)=>admitted.includes(`later${at}xxxxxx`)?[at]:[]),head:admitted.includes("head")};
};

test("the requests that run ahead of the head, and the head itself, equal the independent Python oracle in every phase of its wait",()=>{
 fixture.cases.forEach((row,index)=>expect(play(row as Case),row.name).toEqual(expected[index]!));
});

test("the reservation of a head ends at the starved bound of the policy, never for a policy without one",()=>{
 expect(hostReservationEndMillisecondsV1(policy)).toBe(policy.wait.starvedMilliseconds!);
 expect(hostReservationEndMillisecondsV1(policy,true)).toBe(policy.wait.farHeadMilliseconds!);
 const without={...policy,wait:{...policy.wait,starvedMilliseconds:undefined}};
 expect(hostReservationEndMillisecondsV1(without as never)).toBe(Infinity);
});

test("nothing runs ahead during the strict reservation and requests do run ahead before and after it",()=>{
 const byName=(name:string)=>play(fixture.cases.find(row=>row.name.startsWith(name))! as Case);
 expect(byName("head just arrived").ahead.length).toBeGreaterThan(0);
 expect(byName("head holds the line").ahead).toEqual([]);
 expect(byName("head aged and still reserving").ahead).toEqual([]);
 expect(byName("reservation over").ahead.length).toBeGreaterThan(0);
 expect(byName("a head that is near").ahead,"a near head keeps the next free room").toEqual([]);
 expect(byName("the live head").ahead,"the 598 MB request of the live stall").toContain(0);
});

test("a far head past its wait limit lets what fits the room run ahead, bounded by the bypass limit, and never earlier",()=>{
 const byName=(name:string)=>play(fixture.cases.find(row=>row.name.startsWith(name))! as Case);
 expect(byName("the live stall of 2026-12-21").ahead,"both requests of blocker g1-m07-558 run").toEqual([0,1]);
 expect(byName("the head is never starved").ahead.length).toBe(policy.wait.maximumBypasses);
 expect(byName("a far head that waited less").ahead).toEqual([]);
 expect(byName("a far head (7900 MB)").ahead).toEqual([0,1]);
});

test("the warden sheds load when its fresh state holds and is at danger or keeps subjects suspended, and never when stale, calm or released",()=>{
 const at=1000000,fresh={hold:true,atMs:at,level:"guard" as const,suspended:[{}] as never},policy=HOST_WARDEN_POLICY_V1;
 expect(hostWardenSheddingV1(policy,fresh,at)).toBe(true);
 expect(hostWardenSheddingV1(policy,{...fresh,level:"danger",suspended:[]},at)).toBe(true);
 expect(hostWardenSheddingV1(policy,{...fresh,suspended:[]},at),"guard without suspended subjects only holds the gate").toBe(false);
 expect(hostWardenSheddingV1(policy,{...fresh,hold:false},at)).toBe(false);
 expect(hostWardenSheddingV1(policy,fresh,at+policy.staleMilliseconds+1)).toBe(false);
 expect(hostWardenSheddingV1(policy,null,at)).toBe(false);
});
