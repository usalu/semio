import {TEST_WARDEN_DOORS_V1} from "../🎛️policy/🟦️.ts";
/** 🦺️ Contract: the warden never signals an MCP or stdio server (nor a subject that holds one), never picks a victim whose resident part is negligible against the deficit, prefers the subjects that grow, does not cycle suspensions and resumes (it resumes only after unbroken calm and cancels the youngest subject for requeue instead of suspending again), and admission agrees with it: while the guard is critical, or sheds at guard, neither the capacity gate nor the compile broker admits new work. Every case of the fixtures is written by the independent Python oracle.
 * @see ../🐍️.py
 * @see ../🧫️fixtures/🔣️.json
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {availableAdmissionV1,ADMISSION_POLICY_V1} from "../../../../../📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {decideHostWardenV1,unadmittedWardenRootsV1,growingWardenSubjectsV1,hostWardenHoldsV1,markWardenSubjectsV1,HOST_WARDEN_POLICY_V1,HOST_WARDEN_TABLES_V1,type HostWardenActionV1,type HostWardenHostV1,type HostWardenPreviousV1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";

const policy=HOST_WARDEN_POLICY_V1,oracle=fileURLToPath(new URL("../🐍️.py",import.meta.url)),python=testPythonV1()??Bun.which("python3")??"python3";
const model=(mode:string):any=>{const done=Bun.spawnSync([python,"-I",oracle,mode]);if(done.exitCode!==0)throw Error(done.stderr.toString());return JSON.parse(done.stdout.toString());};
const mutable=<T>(value:unknown):T=>value as T;
const named=(prefix:string)=>fixture.decisions.filter(row=>row.name.startsWith(prefix));
const decide=(row:(typeof fixture.decisions)[number])=>decideHostWardenV1(policy,mutable<HostWardenHostV1>(row.host),mutable<HostWardenSubjectV1[]>(row.subjects),mutable<HostWardenPreviousV1>(row.previous));
const ids=(actions:readonly HostWardenActionV1[],action:string)=>actions.filter(item=>item.action===action).map(item=>item.id);

test("victim table: no case of the fixtures ever suspends or cancels a service, and a stopped service is resumed",()=>{
 const withService=fixture.decisions.filter(row=>row.subjects.some(subject=>(subject as {service?:boolean}).service===true));
 expect(withService.length).toBeGreaterThanOrEqual(3);
 for(const row of withService){
  const services=new Set(row.subjects.filter(subject=>(subject as {service?:boolean}).service===true).map(subject=>subject.id)),actions=decide(row).actions;
  expect(actions.filter(action=>services.has(action.id)&&action.action!=="resume"),row.name).toEqual([]);
  for(const subject of row.subjects)if(services.has(subject.id)&&subject.suspended)expect(actions,row.name).toContainEqual({action:"resume",id:subject.id,reason:"calm"});
 }
});

test("victim table: the resident part, its share of the deficit and growth decide who is suspended",()=>{
 const only=(prefix:string)=>named(prefix)[0]!;
 expect(ids(decide(only("victim table: an MCP")).actions,"suspend"),"the 616 MB service is spared, the ordinary 900 MB process goes").toEqual(["p102"]);
 expect(ids(decide(only("victim table: a subject whose resident part is negligible")).actions,"suspend"),"9 MB resident of 616 MB is no victim").toEqual(["p102"]);
 expect(ids(decide(only("victim table: the resident part must reach")).actions,"suspend"),"70 MB resident is below the 78 MB share of the deficit, 85 MB is above").toEqual(["p102"]);
 expect(ids(decide(only("victim table: a growing subject")).actions,"suspend")).toEqual(["p101"]);
 expect(ids(decide(only("victim table: without growth")).actions,"suspend")).toEqual(["p102"]);
 expect(ids(decide(only("victim table: a service in danger")).actions,"cancel")).toEqual(["p102","p103"]);
});

test("victim table: the resident part is the footprint minus the nonresident part and every scope that reaches a service is a service, as the independent Python oracle says",()=>{
 const expected=model("--marks");
 expect(fixture.marks.length).toBeGreaterThanOrEqual(2);
 fixture.marks.forEach((row,index)=>{
  const found=markWardenSubjectsV1(mutable<HostWardenRowV1[]>(row.rows),mutable<HostWardenSubjectV1[]>(row.subjects),HOST_WARDEN_TABLES_V1);
  expect(JSON.parse(JSON.stringify(found)),row.name).toEqual(expected[index]);
  expect(expected[index],`stored expectation of ${row.name}`).toEqual((row as {expect:unknown}).expect);
 });
});

test("victim table: growth flags equal the independent Python oracle",()=>{
 const expected=model("--growings");
 expect(fixture.growings.length).toBeGreaterThanOrEqual(2);
 fixture.growings.forEach((row,index)=>{
  const history=new Map<string,Readonly<{atMs:number;megabytes:number;growing:boolean}>>(),flags=row.samples.map(sample=>growingWardenSubjectsV1(history,[{id:"s",pid:1,kind:"test",rank:1,elapsedSeconds:1,megabytes:sample.megabytes,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true}],sample.atMs,policy)[0]!.growing===true);
  expect(flags,row.name).toEqual(expected[index]);
  expect(expected[index],`stored expectation of ${row.name}`).toEqual((row as {expect:unknown}).expect);
 });
});

test("a grant that books 0 MB is no subject: an idle holder is never counted above its grant",()=>{
 const row=fixture.granted.find(item=>item.name.startsWith("a grant that books 0 MB"))!;
 expect((row as {expect:{pid:number}[]}).expect.map(subject=>subject.pid)).toEqual([70]);
});

test("critical guard blocks admission: the capacity gate and the compile broker hold while the warden is critical or sheds, the stall rescue is the only way through",()=>{
 const base={hold:true,atMs:1000000,guardMegabytes:1638,host:{availableMegabytes:4159}},suspended=[{id:"1.a",pid:1,start:"s",kind:"granted",sinceMs:999000}];
 expect(hostWardenHoldsV1(policy,{...base,level:"danger",suspended:[]},256,1010000,"cargo"),"danger holds the gate").toBe(true);
 expect(hostWardenHoldsV1(policy,{...base,level:"guard",suspended},256,1010000,"cargo"),"a guard that has suspended subjects holds the gate").toBe(true);
 expect(hostWardenHoldsV1(policy,{...base,level:"guard",suspended:[]},256,1010000,"cargo"),"a guard that sheds nothing lets a small unit pass").toBe(false);
 const unit={predictedBytes:268435456,availableBytes:3500000000,totalBytes:17179869184,runningUnrealizedBytes:0,runningUnits:0,waitedMilliseconds:0,granted:true,policy:ADMISSION_POLICY_V1.available};
 expect(availableAdmissionV1({...unit,wardenLevel:"danger"})).toEqual({admit:false,reason:"warden"});
 expect(availableAdmissionV1({...unit,wardenLevel:"guard",wardenShedding:true})).toEqual({admit:false,reason:"warden"});
 expect(availableAdmissionV1({...unit,wardenLevel:"guard",wardenShedding:false})).toEqual({admit:true,reason:"granted"});
 expect(availableAdmissionV1({...unit,wardenLevel:"danger",forced:true})).toEqual({admit:true,reason:"granted"});
});

test("admission and warden agree: a tick that suspends work leaves a state that holds the work the tick would otherwise have admitted",()=>{
 const row=named("victim table: a growing subject")[0]!,decision=decide(row);
 expect(ids(decision.actions,"suspend").length).toBeGreaterThan(0);
 const state={hold:decision.hold,atMs:1000000,level:decision.level,guardMegabytes:decision.guardMegabytes,host:{availableMegabytes:row.host.availableMegabytes},suspended:ids(decision.actions,"suspend").map(id=>({id,pid:1,start:"s",kind:"bun-eval",sinceMs:1000000}))};
 expect(hostWardenHoldsV1(policy,state,1536,1001000,"cargo-orchestration")).toBe(true);
});

test("no suspend and resume oscillation: a host that flickers between tight and calm every 3 s resumes nothing without 20 s of unbroken calm and suspends nothing again within the hold window of a resume",()=>{
 const tick=500,host=(available:number):HostWardenHostV1=>({totalMegabytes:16384,availableMegabytes:available,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null,intervalMilliseconds:tick});
 const make=(index:number,seconds:number):HostWardenSubjectV1=>({id:`p${index}`,pid:index,kind:"bun-eval",rank:53,elapsedSeconds:seconds,megabytes:700,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true});
 const run=(flicker:boolean)=>{
  let subjects=[make(1,40),make(2,50),make(3,60),make(4,5000)],previous:HostWardenPreviousV1={level:"calm",calmTicks:0,calmMilliseconds:0},lastResumeMs:number|undefined,lastCancelMs:number|undefined;
  const log:{atMs:number;action:string;id:string;reason:string}[]=[];let calmRun=0;
  for(let atMs=0;atMs<=600000;atMs+=tick){
   const tight=flicker?Math.floor(atMs/3000)%2===0:atMs<3000;
   const available=tight?1500:8000;
   subjects=subjects.map(subject=>subject.suspended?{...subject,suspendedSeconds:subject.suspendedSeconds+tick/1000}:subject).map(subject=>({...subject,elapsedSeconds:subject.elapsedSeconds+(atMs===0?0:tick/1000)}));
   const decision=decideHostWardenV1(policy,host(available),subjects,{...previous,...lastResumeMs===undefined?{}:{resumedSeconds:Math.floor((atMs-lastResumeMs)/1000)},...lastCancelMs===undefined?{}:{cancelledSeconds:Math.floor((atMs-lastCancelMs)/1000)}});
   calmRun=available>=2457?calmRun+tick:0;
   for(const action of decision.actions){
    log.push({atMs,action:action.action,id:action.id,reason:action.reason});
    if(action.action==="suspend")subjects=subjects.map(subject=>subject.id===action.id?{...subject,suspended:true,suspendedSeconds:0}:subject);
    if(action.action==="resume"){subjects=subjects.map(subject=>subject.id===action.id?{...subject,suspended:false,suspendedSeconds:0}:subject);lastResumeMs=atMs;if(action.reason==="calm")expect(calmRun,`resume at ${atMs} ms after only ${calmRun} ms of calm`).toBeGreaterThanOrEqual(policy.resumeCalmSeconds*1000);}
    if(action.action==="cancel"){subjects=subjects.filter(subject=>subject.id!==action.id);lastCancelMs=atMs;}
   }
   previous={level:decision.level,calmTicks:decision.calmTicks,swapMilliseconds:decision.swapMilliseconds,calmMilliseconds:decision.calmTicks===0?0:(previous.calmMilliseconds??0)+tick};
  }
  return log;
 };
 const flicker=run(true),resumes=flicker.filter(entry=>entry.action==="resume"),suspends=flicker.filter(entry=>entry.action==="suspend"),cancels=flicker.filter(entry=>entry.action==="cancel");
 for(const resume of resumes)for(const suspend of suspends)if(suspend.atMs>=resume.atMs)expect(suspend.atMs-resume.atMs,`suspend of ${suspend.id} ${suspend.atMs-resume.atMs} ms after a resume`).toBeGreaterThanOrEqual(policy.resumeHoldSeconds*1000);
 cancels.forEach((cancel,index)=>{if(index>0)expect(cancel.atMs-cancels[index-1]!.atMs,"the guard cancels at most one subject per resumeSettleSeconds").toBeGreaterThanOrEqual(policy.resumeSettleSeconds*1000);});
 expect(suspends.length+resumes.length,"ten minutes of flicker: a handful of suspensions and resumes, not one per flicker (200 flickers)").toBeLessThanOrEqual(8);
 expect(cancels.length,"the shortage is answered by requeueing, one subject at a time").toBeGreaterThan(0);
 expect(run(false).filter(entry=>entry.action==="resume").length,"a host that stays calm resumes what it suspended").toBeGreaterThan(0);
});

test("the graph service needs no capacity grant: its loader and its children are services, never unadmitted, never claimed for, never cancelled",()=>{
 const row=fixture.marks.at(-1)!,marked=markWardenSubjectsV1(mutable<HostWardenRowV1[]>(row.rows),mutable<HostWardenSubjectV1[]>(row.subjects),HOST_WARDEN_TABLES_V1);
 expect(marked.map(subject=>subject.service===true),"the service, its child and an ordinary loader").toEqual([true,true,false]);
 const rows=mutable<HostWardenRowV1[]>(row.rows),roots=unadmittedWardenRootsV1(rows,marked,[],undefined,TEST_WARDEN_DOORS_V1);
 expect(roots.map(subject=>subject.pid),"only the ordinary loader asks for a grant").toEqual([200]);
 const danger=decideHostWardenV1(policy,{totalMegabytes:16384,availableMegabytes:300,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null},marked.map(subject=>({...subject,unadmitted:"refused" as const})),{level:"guard",calmTicks:0});
 expect(danger.actions.map(action=>action.id),"at danger the compile work is shed, never the service").toEqual(["p200"]);
});

/** 🎯️ The victim of a danger cancel is the cheapest to redo among those whose end alone covers what is missing, never the oldest compile only because it is the largest (spare -706 MB, 2026-12-08: a 50 minute cargo test of 812 MB was ended while younger units were running); when none covers it the largest goes first and the cheapest covering unit follows. The decisions equal the independent Python oracle (every case of the fixtures is checked against it by the main warden suite). */
test("victim selection: a younger unit that alone covers the deficit is cancelled before the long running compile; without one the largest goes first",()=>{
 const covering=decide(named("victim selection 2026-12-08: the 50 minute")[0]!),partial=decide(named("victim selection 2026-12-08: when no unit")[0]!);
 expect(ids(covering.actions,"cancel")).toEqual(["p302"]);
 expect(ids(partial.actions,"cancel")).toEqual(["p311","p312"]);
 expect(ids(covering.actions,"suspend")).toEqual([]);
});
