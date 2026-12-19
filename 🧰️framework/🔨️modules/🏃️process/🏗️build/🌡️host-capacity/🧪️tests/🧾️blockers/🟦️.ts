/** 🧾️ Contract: every waiting and growing progress line names what the waiter stands behind, in English and German: the runs of ours that hold the resource its reason names or the requests served before it, by the label of their request (the target of `repo run`), state, jobs and megabytes; the host itself when nothing of ours holds it back. The selection equals the independent Python model on every stored world of the upgrade oracle.
 * @see ./🐍️oracle/🐍️.py
 * @see ./🥒️.feature
 * @see ../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️18/GET-CODEBASE-RUNNING-END-TO-END-AGAIN/result-agents16.md */
import {realHostScheduleV1} from "../../🎫️gate/⏱️schedule/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../🔖️identity/🟦️.ts";
import {expect} from "bun:test";
import {defineTestAdapter} from "@semio-tech/framework/test/adapter";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {describeHostBlockersV1,describeHostReasonV1,evaluateHostCapacityV1,formatHostCapacityV1,hostBlockersV1,hostBootAtV1,isHostCapacityV1,readHostCapacityPolicyV1,upgradeHostGrantV1,withHostCapacityV1,type HostCapacityPolicyV1,type HostGrantV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import upgradeFixture from "../🔼️upgrade/🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import waiting from "./🧫️fixtures/⏳️waiting.json";
import pressureWait from "./🧫️fixtures/pressure-wait.json";
import laneWait from "./🧫️fixtures/lane-wait.json";
import minimumWaitFixture from "../⏳️minimum-wait/minimum-wait.json";
import waitLines from "./🧫️fixtures/wait-lines.json";
import {hostWaitingLineV1} from "../../🎫️gate/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const policy=readHostCapacityPolicyV1(decisionFixture.policy),fast=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:10}});
const expired=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:10,deadlineBatchMilliseconds:1000}});
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"ag16b-"));roots.push(root);return root;};
const sweep=()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});};
type World={name:string;host:HostSampleV1;ledger:HostGrantV1[];queue:HostWaiterV1[];nowMs:number;policy?:{maximumQuiet:number}};
const machine=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const running=(id:string,label:string,reservedMegabytes:number,pid:number,bootAtMs:number,admittedAtMs:number):HostGrantV1=>({id,operation:"run",label,jobs:8,cpu:8,reservedMegabytes,admittedAtMs,observedMegabytes:400,pid,startMs:pid===process.pid?ownProcessIdentityV1().startMs:1,bootAtMs,rampMilliseconds:600_000});
const control=(signal:AbortSignal)=>({signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});

function storedWorlds(){
 const stored=upgradeFixture as unknown as {decisions:World[];agents:World[]},worlds=new Map([...stored.decisions,...stored.agents].map(world=>[world.name,world]));
 for(const vector of fixture.vectors){
  const world=worlds.get(vector.world)!,used:HostCapacityPolicyV1=world.policy===undefined?policy:{...policy,memory:{...policy.memory,maximumQuiet:world.policy.maximumQuiet}};
  const evaluation=evaluateHostCapacityV1(used,world.host,world.ledger,world.queue,world.nowMs);
  expect(hostBlockersV1(used,world.ledger,world.queue,evaluation,vector.id,world.nowMs),`${vector.world} ${vector.id}`).toEqual(vector.expect as never);
 }
 for(const key of ["memory:named","memory:host","load:named","ramp:named","quiet-limit:named","queue-order:named","pressure-critical:host"])expect((fixture.coverage as Record<string,number>)[key]??0,key).toBeGreaterThan(0);
}

async function atTheDoor(){
 for(const [language,expected] of [["en_US.UTF-8","; behind @semio-tech/print-rs:test (running, 8 job(s), 3649 MB), @teaching/architecture-course:build (running, 8 job(s), 2861 MB)"],["de_DE.UTF-8","; hinter @semio-tech/print-rs:test (läuft, 8 Job(s), 3649 MB), @teaching/architecture-course:build (läuft, 8 Job(s), 2861 MB)"]] as const){
  const directory=fresh(),now=Date.now(),boot=hostBootAtV1(directory,now);mkdirSync(join(directory,"grants"),{recursive:true});mkdirSync(join(directory,"queue"),{recursive:true});
  for(const grant of [running("courseaaaa000001","@teaching/architecture-course:build",2861,process.pid,boot,now),running("printaaaaa000001","@semio-tech/print-rs:test",3649,process.pid,boot,now)]){writeFileSync(join(directory,"grants",grant.id+".format"),JSON.stringify({format:schema.definitions.Protocol.const.grantFormat}));writeFileSync(join(directory,"grants",grant.id+".json"),JSON.stringify(grant));}
  const abort=new AbortController(),lines:string[]=[],request:HostRequestV1={id:"dashaaaaaa000001",operation:"run",label:"@semio-tech/repo-dashboard-rs:build",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:3684,perJobMegabytes:0,cpuPerJob:1};
  const waited=withHostCapacityV1({directory,policy:fast,request,control:control(abort.signal),environment:{LANG:language},write:line=>{lines.push(line);abort.abort();},sample:async()=>({host:machine(9000),swappedOutMegabytes:0})},async()=>"admitted").catch(()=>"cancelled");
  expect(await waited).toBe("cancelled");
  expect(lines.length,language).toBe(1);
  expect(lines[0]!.endsWith(expected),lines[0]).toBe(true);
 }
}

async function pastTheDeadline(){
 for(const [language,expected,marker] of [["en_US.UTF-8","; past the wait limit of 1s: @semio-tech/print-rs:test (running, 8 job(s), 3649 MB), @teaching/architecture-course:build (running, 8 job(s), 2861 MB)","past the wait limit"],["de_DE.UTF-8","; über der Wartegrenze von 1s: @semio-tech/print-rs:test (läuft, 8 Job(s), 3649 MB), @teaching/architecture-course:build (läuft, 8 Job(s), 2861 MB)","über der Wartegrenze"]] as const){
  const directory=fresh(),now=Date.now(),boot=hostBootAtV1(directory,now);mkdirSync(join(directory,"grants"),{recursive:true});mkdirSync(join(directory,"queue"),{recursive:true});
  for(const grant of [running("courseaaaa000001","@teaching/architecture-course:build",2861,process.pid,boot,now),running("printaaaaa000001","@semio-tech/print-rs:test",3649,process.pid,boot,now)]){writeFileSync(join(directory,"grants",grant.id+".format"),JSON.stringify({format:schema.definitions.Protocol.const.grantFormat}));writeFileSync(join(directory,"grants",grant.id+".json"),JSON.stringify(grant));}
  const abort=new AbortController(),lines:string[]=[],request:HostRequestV1={id:"dashaaaaaa000001",operation:"run",label:"@semio-tech/repo-dashboard-rs:build",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:3684,perJobMegabytes:0,cpuPerJob:1};
  const waited=withHostCapacityV1({directory,policy:expired,request,control:control(abort.signal),environment:{LANG:language},write:line=>{lines.push(line);if(line.includes(marker))abort.abort();},sample:async()=>({host:machine(9000),swappedOutMegabytes:0})},async()=>"admitted").catch(()=>"cancelled");
  expect(await waited).toBe("cancelled");
  expect(lines.at(-1)!.endsWith(expected),lines.at(-1)).toBe(true);
 }
}

async function growing(){
 for(const [language,expected] of [["en","; 1 running, 0 ahead); behind @teaching/architecture-course:build (running, 8 job(s), 2861 MB)"],["de","; 1 laufen, 0 davor); hinter @teaching/architecture-course:build (läuft, 8 Job(s), 2861 MB)"]] as const){
  const now=Date.now(),a=running("courseaaaa000001","@teaching/architecture-course:build",2861,11,1,now),c:HostGrantV1={id:"dashaaaaaa000001",operation:"run",label:"@semio-tech/repo-dashboard-rs:build",jobs:1,cpu:1,reservedMegabytes:1502,admittedAtMs:now,observedMegabytes:200,priority:"interactive",pid:13,startMs:1,bootAtMs:1,quiet:true,arrivedAtMs:now,rampMilliseconds:60_000};
  const request:HostRequestV1={id:c.id,operation:"run",label:c.label,priority:"interactive",minimumJobs:8,preferredJobs:8,fixedMegabytes:404,perJobMegabytes:1000,cpuPerJob:1},lines:string[]=[];let state=c,polls=0;
  const ledger={delay:realHostScheduleV1.delay,takeLock:()=>true,releaseLock:()=>undefined,holdsLock:()=>true,writeJson:()=>undefined,remove:()=>undefined,queuePath:()=>join(fresh(),"waiter.json"),readGrants:()=>[a,state],readWaiters:()=>[] as HostWaiterV1[],sample:async()=>({...machine(9000),atMs:Date.now()})};
  const outcome=await upgradeHostGrantV1({ledger:ledger as never,directory:fresh(),policy:fast,request,control:control(new AbortController().signal),state:()=>state,publish:next=>{state=next;},requested:()=>++polls<3,stopped:()=>false,now:Date.now,pid:13,language,write:line=>lines.push(line)});
  expect(outcome).toBe("withdrawn");
  expect(lines[0]!.endsWith(expected),lines[0]).toBe(true);
 }
}

function hostItself(){
 expect([describeHostBlockersV1("en",[]),describeHostBlockersV1("de",[])]).toEqual(["the host itself (nothing of ours)","dem Rechner selbst (nichts von uns)"]);
}

function arithmetic(){
 const database=new Database(":memory:"),request:HostRequestV1={id:"dashaaaaaa000001",operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1},now=Date.now();
 try{for(const row of waiting){
  const oracle=database.query("select ?1 - ?2 - ?3 - ?4 as adjustment, ?4 - ?5 as spare").get(row.available,row.floor,row.held,row.headroom,row.ahead) as {adjustment:number;spare:number};
  expect(oracle.adjustment).toBe(row.budgetAdjustment);
  const decisions=[{id:"ahead00000000001",verdict:"admit",jobs:1,reservedMegabytes:row.ahead,reason:"fits"},{id:request.id,verdict:"wait",jobs:0,reservedMegabytes:0,reason:"memory"}] as const;
  const binding=row.binding as "available"|"budget",evaluation={floorMegabytes:row.floor,unrealizedMegabytes:row.held,headroomMegabytes:row.headroom,binding,loadRoom:null,reachableMegabytes:Number.MAX_SAFE_INTEGER,decisions};
  for(const [language,spareLabel,budgetLabel] of [["en","MB spare","MB unavailable under the managed budget"],["de","MB frei","MB im verwalteten Budget nicht verfügbar"]] as const){
   const line=hostWaitingLineV1(language,request,machine(row.available),evaluation,0,1,policy,[],[{request,pid:process.pid,startMs:1,arrivedAtMs:now}],now);
   expect(line).toContain(oracle.spare+" "+spareLabel);
   if(oracle.adjustment)expect(line).toContain(" - "+oracle.adjustment+" "+budgetLabel);
   else expect(line).not.toContain(budgetLabel);
  }
 }}finally{database.close();}
}

function pressureArithmetic(){
 const {host:sample,memory,floor,held,cases}=pressureWait;
 const measured=machine(sample.availableMegabytes);
 const host:HostSampleV1={...measured,compressedMegabytes:sample.compressedMegabytes,swapUsedMegabytes:sample.swapUsedMegabytes};
 const configured=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,...memory}});
 const database=new Database(":memory:"),request:HostRequestV1={id:"dashaaaaaa000001",operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1};
 try{
  const oracle=database.query("select ?1-?2-cast(?3/2 as integer) as available");
  const withLane=readHostCapacityPolicyV1({...configured,lightLane:pressureWait.lightLane});
  const result=evaluateHostCapacityV1(withLane,host,[],[{request,pid:1,startMs:1,arrivedAtMs:0}],1000);
  expect(host.availableMegabytes-(result.chargedMegabytes??0)-(result.laneMegabytes??0)).toBe(pressureWait.admissionAvailableWithLane);
  for(const row of cases){
   const {available}=oracle.get(sample.availableMegabytes,sample.compressedMegabytes,sample.swapUsedMegabytes) as {available:number};
   expect(available).toBe(row.available);
   expect(available-floor-held-row.headroom).toBe(row.budget);
   const evaluation={floorMegabytes:floor,unrealizedMegabytes:held,headroomMegabytes:row.headroom,chargedMegabytes:sample.availableMegabytes-row.available,binding:row.binding as "available"|"budget",loadRoom:null,reachableMegabytes:9000,decisions:[{id:request.id,verdict:"wait",jobs:0,reservedMegabytes:0,reason:"memory"}] as const};
   for(const [language,label,budget,charge] of [["en","available","unavailable under the managed budget","charged for compressed and swapped memory"],["de","verfügbar","im verwalteten Budget nicht verfügbar","für komprimierten und ausgelagerten Speicher angerechnet"]] as const){
    const line=hostWaitingLineV1(language,request,host,evaluation,0,1,configured,[],[{request,pid:1,startMs:1,arrivedAtMs:0}],1000);
    expect(line).toContain(`${sample.availableMegabytes} MB ${label}`);expect(line).toContain(`${sample.availableMegabytes-available} MB ${charge}`);
    if(row.budget)expect(line).toContain(`${row.budget} MB ${budget}`);
    else expect(line).not.toContain(budget);
   }
  }
 }finally{database.close();}
}

function printableLabel(){
 const request:HostRequestV1={id:"dashaaaaaa000001",operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:900,perJobMegabytes:0,cpuPerJob:1};
 const valid=(label:string)=>isHostCapacityV1("Request",{...request,label});
 expect(["@x/y:build","Kurs ü 🧪 @teaching/architecture-course:build","a".repeat(120)].map(valid)).toEqual([true,true,true]);
 expect(["a\u001b[31mb","a\tb","a\nb","a\u007fb","","a".repeat(121)].map(valid)).toEqual([false,false,false,false,false,false]);
}


function effectiveLaneWait(){
 const request:HostRequestV1={id:"dashaaaaaa000001",operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:2048,perJobMegabytes:0,cpuPerJob:1},now=Date.now();
 const evaluation={floorMegabytes:2048,unrealizedMegabytes:0,admissionAvailableMegabytes:6144,headroomMegabytes:4096,binding:"available" as const,loadRoom:null,reachableMegabytes:8192,decisions:[{id:request.id,verdict:"admit" as const,jobs:1,reservedMegabytes:2048,reason:"fits" as const}]};
 const oracle=new Database(":memory:");const reason=(oracle.query("select json_extract(?1, '$.effectiveReason') as reason").get(JSON.stringify(laneWait)) as {reason:string}).reason;oracle.close();expect(reason).toBe("occupied");
 for(const language of ["en","de"] as const){let facts:unknown;const line=hostWaitingLineV1(language,request,machine(6144),evaluation,1,0,policy,[],[{request,pid:process.pid,startMs:1,arrivedAtMs:now}],now,value=>{facts=value;},laneWait.effectiveReason as "occupied");expect(line).toContain(laneWait[language]);expect(line).not.toContain("undefined");expect(facts).toMatchObject({reason:laneWait.effectiveReason});expect(isHostCapacityV1("WaitProgress",facts)).toBe(true);}
}

function waitingLineCorpus(){
 const stored=upgradeFixture as unknown as {decisions:World[];agents:World[]},worlds=new Map([...stored.decisions,...stored.agents].map(world=>[world.name,world]));
 for(const row of waitLines.rows){
  const world=worlds.get(row.world)!,used:HostCapacityPolicyV1=world.policy===undefined?policy:{...policy,memory:{...policy.memory,maximumQuiet:world.policy.maximumQuiet}};
  const evaluation=evaluateHostCapacityV1(used,world.host,world.ledger,world.queue,world.nowMs),mine=evaluation.decisions.find(decision=>decision.id===row.id)!,waiter=world.queue.find(entry=>entry.request.id===row.id)!;
  expect(mine.reason,`${row.world} ${row.id}`).toBe(row.reason as never);
  const seconds=Math.round((world.nowMs-waiter.arrivedAtMs)/1000);
  for(const language of ["en","de"] as const){
   expect(hostWaitingLineV1(language,waiter.request,world.host,evaluation,world.ledger.length,seconds,used,world.ledger,world.queue,world.nowMs),`${row.world} ${row.id} ${language}`).toBe(row.lines[language].waiting);
   expect(formatHostCapacityV1(language,"waitingAgain",{seconds,operation:waiter.request.operation,reason:describeHostReasonV1(language,mine.reason as never)}),`${row.world} ${row.id} ${language} again`).toBe(row.lines[language].again);
  }
 }
 expect(waitLines.rows.some(row=>row.lines.en.waiting.includes(", short by ")&&row.lines.de.waiting.includes(", es fehlen "))).toBe(true);
}

function minimumWait(){
 const db=new Database(":memory:"),policy=readHostCapacityPolicyV1(decisionFixture.policy),request:HostRequestV1={id:"minwait000000001",operation:"graph-plan",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:minimumWaitFixture.wanted,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:minimumWaitFixture.minimum,floorMegabytes:minimumWaitFixture.floor};
 const host:HostSampleV1={version:1,atMs:0,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:5000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:null,openFilesMaximum:null,attachedImages:null};
 for(const [index,reachable] of minimumWaitFixture.reachable.entries()){
  const oracle=db.query("select min(?1,case when ?5 < ?2 or ?6 >= 60000 then ?4 else ?2 end,?3) as need, min(?1,?2,?3,?4)>?5 as unreachable").get(minimumWaitFixture.wanted,minimumWaitFixture.minimum,14336,minimumWaitFixture.floor,reachable,minimumWaitFixture.ages[index]) as {need:number;unreachable:number};
  const evaluation={floorMegabytes:2048,unrealizedMegabytes:0,headroomMegabytes:minimumWaitFixture.spare,laneMegabytes:minimumWaitFixture.lane,chargedMegabytes:minimumWaitFixture.charge,binding:"available" as const,loadRoom:null,reachableMegabytes:reachable,decisions:[{id:request.id,verdict:"wait" as const,jobs:0,reservedMegabytes:0,reason:"memory" as const}]};
  for(const language of ["en","de"] as const){const line=hostWaitingLineV1(language,request,host,evaluation,0,1,policy,[],[{request,pid:1,startMs:1,arrivedAtMs:0}],minimumWaitFixture.ages[index]!);expect(line).toContain(oracle.need+" MB");expect(oracle.need).toBe(minimumWaitFixture.need[index]);expect(line).not.toContain("{lane}");expect(line).not.toContain("{charge}");expect(line).toContain("100 MB");expect(line).toContain("200 MB");expect(line.includes(language==="en"?"this host can provide now":"dieser Rechner jetzt liefern kann")).toBe(Boolean(oracle.unreachable));expect(Boolean(oracle.unreachable)).toBe(minimumWaitFixture.unreachable[index]);}
 }db.close();
}

const run=(...bodies:(()=>unknown)[])=>async()=>{try{for(const body of bodies)await body();}catch(error){throw Object.assign(new Error(String((error as Error)?.stack??error)),{name:"AssertionError"});}finally{sweep();}return{projection:true};};

export default defineTestAdapter({implementation:"typescript",scenarios:{
 "the-door-names-the-runs-that-hold-the-memory":{subject:run(storedWorlds,atTheDoor,arithmetic,pressureArithmetic,printableLabel)},
 "the-memory-deadline-names-its-holder":{subject:run(pastTheDeadline)},
 "a-growing-run-names-what-it-waits-for":{subject:run(growing)},
 "the-host-itself-holds-it-back":{subject:run(hostItself,effectiveLaneWait,waitingLineCorpus,minimumWait)},
}});