/** ♻️ Contract: the ledger gives a grant back only when its holder is dead (the ledger reclaims the row itself) or when it is orphaned and holds next to nothing (the holder's own client releases it at its next heartbeat, with the notice `grantReleased`); a grant with a job under it, above the keep floor, of a resident service or lent is never reclaimed. The answers are hand-computed in the fixture and equal the Rust function.
 * @see ./🔣️.json
 * @see ./🦀️.rs
 * @see ../../📏️decision/🟦️.ts (`reclaimHostGrantV1`) */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {formatHostCapacityV1,newHostCapacityIdV1,reclaimHostGrantV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostGrantV1,type HostSampleV1} from "../../🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import fixture from "./🔣️.json";
import {manualHostScheduleV1} from "../⏱️manual-schedule/🟦️.ts";

const now=1_000_000_000,policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);

test.each(fixture.cases)("$name",row=>{
 const extra=row as {retainReservation?:boolean;operation?:string;lentAgeMilliseconds?:number};
 const grant={id:"reclaimxxxxxx",operation:extra.operation??"run",jobs:1,cpu:1,reservedMegabytes:fixture.reservedMegabytes,admittedAtMs:now-3_600_000,observedMegabytes:row.observedMegabytes,priority:(extra.operation??"run")==="command"?"batch":"interactive",pid:10,startMs:1,bootAtMs:0,
  ...row.lowAgeMilliseconds===null?{}:{lowSinceMs:now-row.lowAgeMilliseconds},...row.childlessAgeMilliseconds===null?{}:{childlessSinceMs:now-row.childlessAgeMilliseconds},
  ...extra.retainReservation===true?{retainReservation:true}:{},...extra.lentAgeMilliseconds===undefined?{}:{lentSinceMs:now-extra.lentAgeMilliseconds}} as unknown as HostGrantV1;
 expect(reclaimHostGrantV1(policy,grant,now,row.alive)??null as unknown).toBe(row.expected);
});

test("the shipped policy is the policy of the cases",()=>{
 expect(buildPolicy.hostCapacity.memory.idle).toMatchObject({afterMilliseconds:600000,childlessAfterMilliseconds:120000,observedBasisPoints:4000,releaseBasisPoints:5000,keepMegabytes:512});
});

test("the release notice names the grant in both languages",()=>{
 const facts={id:"reclaimxxxxxx",operation:"run",reserved:3000,observed:0,idle:700};
 expect(formatHostCapacityV1("en","grantReleased",facts)).toBe("[capacity] released the run grant reclaimxxxxxx: 3000 MB were reserved but only 0 MB held and no job or compiler ran under it for 700 s; the work that still runs here is no longer booked, so start it again to book capacity");
 expect(formatHostCapacityV1("de","grantReleased",facts)).toBe("[capacity] die Zusage run reclaimxxxxxx wurde freigegeben: 3000 MB waren reserviert, aber nur 0 MB belegt und seit 700 s lief kein Job und kein Compiler darunter; was hier noch läuft, ist nicht mehr eingeplant, daher die Arbeit erneut starten, um Kapazität zu buchen");
});

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
const sampled=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const holder=async(cpuOf:(now:()=>number)=>()=>number,afterwards:(held:{row:string;lines:string[];manual:ReturnType<typeof manualHostScheduleV1>})=>Promise<void>)=>{
 const manual=manualHostScheduleV1(10),cpuMicroseconds=cpuOf(manual.now);
 const rules={afterMilliseconds:1000,childlessAfterMilliseconds:1000,observedBasisPoints:1500,keepMegabytes:512,keepBasisPoints:20000};
 const live=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,idle:rules},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const directory=mkdtempSync(join(tmpdir(),"hcrc-"));roots.push(directory);const lines:string[]=[];
 const options:HostCapacityOptionsV1={directory,policy:live,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8"},write:line=>{lines.push(line);},sample:async()=>({host:sampled(),swappedOutMegabytes:0}),observe:async()=>0,children:()=>[],cpuMicroseconds};
 await manual.drive(withHostCapacityV1({...options,schedule:manual.schedule,now:manual.now},async handle=>{await afterwards({row:join(directory,"grants",`${handle.id}.json`),lines,manual});}));
};

test("the holder of an orphaned empty grant releases it at its next heartbeat and says so once",async()=>{
 await holder(()=>()=>0,async held=>{
  const limit=held.manual.now()+8000;while(held.manual.now()<limit&&existsSync(held.row))await held.manual.drive(held.manual.schedule.delay(20,control.signal));
  expect(existsSync(held.row),"the row is gone").toBe(false);
  await held.manual.drive(held.manual.schedule.delay(200,control.signal));
  expect(held.lines.filter(line=>line.includes("released the command grant"))).toHaveLength(1);
 });
},20000);

test("a holder whose own process keeps working keeps its grant, whatever its tree holds",async()=>{
 await holder(now=>{const start=now();return()=>(now()-start)*900;},async held=>{
  await held.manual.drive(held.manual.schedule.delay(2500,control.signal));
  expect(existsSync(held.row),"the row stays").toBe(true);
  expect(held.lines.filter(line=>line.includes("released"))).toHaveLength(0);
 });
},20000);
