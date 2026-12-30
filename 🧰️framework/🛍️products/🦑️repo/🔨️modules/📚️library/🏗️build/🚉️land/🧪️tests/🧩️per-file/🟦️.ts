/** 🧩️ Law: the fleet run of a gate concerns one test file at a time. A refusal or failure of one file is asked again on another worker within the declared asks and then runs here after the fleet pass while the others stay remote; a file no worker has room for waits queued for the declared time; every file has exactly one verdict or runs here; every file is named with where it ran and why.
 * @see ../../🛰️remote/🟦️.ts
 * @see ../../🧬️schema/🔣️.json `gates.remote` */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../../🟦️.ts";
import {landRunGatesV1,type LandGatePortsV1} from "../../🔬️gates/🟦️.ts";
import {landRemoteFleetV1,type LandRemotePortV1} from "../../🛰️remote/🟦️.ts";

type Expected={ran:"fleet"|"here";why:string|null;queued:number[];avoided:string[];slept:number[]};
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🔣️.json"),"utf8")) as {policy:{waitSeconds:number;pollSeconds:number;attempts:number;infrastructureRefusals:number};cases:{name:string;files:string[];expected:Expected[]}[]};
const policy=(parallel:number):LandPolicyV1=>{const base=readLandPolicyV1(),{infrastructureRefusals,...remote}=fixture.policy;return {...base,gates:{...base.gates,fleetCircuit:{infrastructureRefusals,unsubmittedRefusals:base.gates.fleetCircuit.unsubmittedRefusals},remote:{...base.gates.remote,...remote,parallel}}};};
const changeset={entries:[],bytes:new Map()} as unknown as LandChangesetV1;
const done=(file:string,status="passed",extra:Record<string,unknown>={},origin="g1-m09")=>({kind:"done",origin,exitCode:status==="failed"?1:0,seconds:2,stderr:"",streamed:false,result:{files:[{file,status,...extra}]}});
const local=(reason:string,worker?:string,retryAfterMilliseconds?:number)=>({kind:"local",reason,detail:"said",...worker===undefined?{}:{worker},...retryAfterMilliseconds===undefined?{}:{retryAfterMilliseconds}});
const answer=(letter:string,file:string)=>({p:()=>done(file),f:()=>done(file,"failed",{error:"(fail) t [1ms]"}),i:()=>local("infrastructure"),w:()=>local("worker-policy","g1-m01"),x:()=>local("remote-failed-local-redo","g1-m02"),e:()=>done(file,"skipped",{notRun:"capacity",error:"waiting"},"g1-m03"),b:()=>local("no-idle-machine"),q:()=>local("queue-timeout"),n:()=>local("no-idle-machine",undefined,10000),l:()=>local("no-idle-machine",undefined,1e9),t:()=>local("no-endpoint")} as Record<string,()=>object>)[letter]!();

const run=async(scripts:readonly string[])=>{
 let clock=0;const files=scripts.map((_,index)=>`lib/f${index}.ts`),seen:Expected[]=files.map(()=>({ran:"here",why:null,queued:[],avoided:[],slept:[]})),turn=files.map(()=>0),notices:string[]=[];let current=0;
 const offload=(async(input:{file:string;queue?:boolean;queueMilliseconds?:number;avoid?:string[]})=>{
  current=files.indexOf(input.file);const script=scripts[current]!,letter=script[Math.min(turn[current]!++,script.length-1)]!;
  seen[current]!.queued.push(input.queue===true?input.queueMilliseconds!/1000:0);seen[current]!.avoided=[...input.avoid??[]];
  if(letter==="q"&&input.queue===true)clock+=input.queueMilliseconds!;
  return answer(letter,input.file);
 }) as never;
 const port=landRemoteFleetV1("/root",{},{offload,now:()=>clock,sleep:async milliseconds=>{seen[current]!.slept.push(milliseconds/1000);clock+=milliseconds;}},policy(1));
 const outcome=await port({gate:{kind:"tests",paths:files},changeset,language:"en",notice:line=>notices.push(line)});
 return {files,seen,outcome,notices};
};
const WHY:readonly (readonly [string,string])[]=[["no worker had room within","bound"],["no worker is predicted","predicted"],["ask(s) failed","attempts"],["the fleet cannot run it","refused"]];

test("every case of the fixture runs as the independent Python oracle says, and every file is named with where it ran and why",async()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as Expected[][];
 for(const [index,row] of fixture.cases.entries()){
  const {files,seen,outcome,notices}=await run(row.files),open=outcome.kind==="partial"?outcome.open.map(item=>item.file):outcome.kind==="unavailable"?files:[];
  files.forEach((file,at)=>{
   const here=open.includes(file),line=notices.find(entry=>entry.startsWith(file+": runs here")),ran=notices.find(entry=>entry.startsWith(file+": ran on"));
   seen[at]!.ran=here?"here":"fleet";seen[at]!.why=line===undefined?null:WHY.find(([text])=>line.includes(text))![1];
   expect(ran===undefined,row.name+" "+file).toBe(here);expect(line===undefined,row.name+" "+file).toBe(!here);
  });
  expect(seen,row.name).toEqual(row.expected);
  expect(seen,"oracle "+row.name).toEqual(expected[index]!);
 }
});

test("one refused file of many leaves the other verdicts standing in a partial answer, which never says it ran everything",async()=>{
 const offload=(async(input:{file:string})=>input.file.endsWith("bad.ts")?local("no-endpoint"):done(input.file,input.file.endsWith("red.ts")?"failed":"passed",{error:"(fail) t"})) as never;
 const port=landRemoteFleetV1("/root",{},{offload},policy(4)),files=["a.ts","bad.ts","red.ts","c.ts","d.ts","e.ts"];
 const outcome=await port({gate:{kind:"tests",paths:files},changeset,language:"de",notice:()=>{}});
 expect(outcome).toMatchObject({kind:"partial",passed:false,open:[{file:"bad.ts",reason:"no-endpoint"}]});
 expect(outcome.kind==="partial"?outcome.failures!.map(item=>item.file):[]).toEqual(["red.ts"]);
});

test("a run that fails without naming a test is a failure of that file, never a pass",async()=>{
 const offload=(async(input:{file:string})=>({...done(input.file),exitCode:1})) as never;
 const outcome=await landRemoteFleetV1("/root",{},{offload},policy(1))({gate:{kind:"tests",paths:["a.ts"]},changeset,language:"en"});
 expect(outcome).toMatchObject({kind:"verdict",passed:false,failures:[{file:"a.ts",names:[],detail:"exit 1"}]});
});

test("the typecheck is asked again after a failed worker and names the worker that judged it",async()=>{
 const avoided:(string[]|undefined)[]=[],notices:string[]=[];let asked=0;
 const offload=(async(input:{avoid?:string[]})=>{avoided.push(input.avoid);return asked++===0?local("remote-failed-local-redo","g1-m02"):{kind:"done",origin:"g1-m05",exitCode:0,seconds:3,stderr:"",streamed:false,result:{kind:"typecheck",exitCode:0,tail:"clean"}};}) as never;
 const outcome=await landRemoteFleetV1("/root",{},{offload},policy(1))({gate:{kind:"typecheck",paths:["a.ts"]},changeset,language:"en",notice:line=>notices.push(line)});
 expect(outcome).toMatchObject({kind:"verdict",worker:"g1-m05",passed:true});expect(avoided).toEqual([undefined,["g1-m02"]]);
 expect(notices).toEqual(["typecheck: g1-m02 did not verify it (remote-failed-local-redo: said); asking another worker (ask 2 of at most 3)","typecheck: ran on g1-m05 (3 s)"]);
});

const scratch=async<T>(work:(directory:string)=>Promise<T>):Promise<T>=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-per-file-"));
 try{
  for(const file of ["lib/a.ts","lib/b.ts","lib/🧪️tests/🟦️.ts"]){mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),"export const a=1;\n");}
  return await work(directory);
 }finally{rmSync(directory,{recursive:true,force:true});}
};
const staged:LandChangesetV1={stage:{version:1,id:"per-file",lane:"T1",title:"per-file",bases:{},deletes:[]},entries:[{path:"lib/a.ts",op:"write",base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([["lib/a.ts",new TextEncoder().encode("export const a=1;\n")]])};
const FILES=["lib/🧪️tests/one.ts","lib/🧪️tests/two.ts"];
const gates=(directory:string,ports:LandGatePortsV1)=>landRunGatesV1({root:directory,overlay:directory,cacheDirectory:join(directory,"cache"),changeset:staged,language:"en",bench:false},{affected:async()=>FILES,rust:async()=>({passed:true,lines:[]}),bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),notice:()=>{},now:()=>0,...ports});
const partial=(passed:boolean,open:string,reason:string):LandRemotePortV1=>async call=>call.gate.kind==="typecheck"?{kind:"verdict",worker:"g1-m06",seconds:1,passed:true,lines:[]}:{kind:"partial",worker:"g1-m06",seconds:1,passed,lines:[],failures:passed?[]:[{file:call.gate.paths.find(file=>file!==open)!,names:["remote red"],detail:""}],open:[{file:open,reason,detail:""}]};

test("a gate runs here only the files the fleet left open, merges both verdicts and says both places",()=>scratch(async directory=>{
 for(const [there,here,status] of [[true,true,"passed"],[false,true,"failed"],[true,false,"failed"]] as const){
  const ran:string[][]=[];
  const rows=await gates(directory,{remote:partial(there,FILES[1]!,"no-endpoint"),tests:async request=>{ran.push([...request.files]);return {passed:here,lines:[],failures:here?[]:[{file:request.files[0]!,names:["local red"],detail:""}]};}});
  const row=rows.find(item=>item.id==="tests")!;
  expect(ran).toEqual([[FILES[1]!]]);expect(row.status,`${there} ${here}`).toBe(status);
  expect(row.ran).toEqual({kind:"fleet",detail:"g1-m06 + 1 file(s) on this machine"});
  if(!there)expect(row.detail.join("\n")).toContain("remote red");
  if(!here)expect(row.detail.join("\n")).toContain("local red");
 }
}));

test("an unexplained red of the local rest stays a red beside remote reds, and a file the fleet failed for is not offered to it again",()=>scratch(async directory=>{
 const offers:unknown[]=[];
 const rows=await gates(directory,{remote:partial(false,FILES[1]!,"infrastructure"),tests:async request=>{offers.push(await request.offload?.(FILES[1]!,new AbortController().signal));return {passed:false,lines:["boom"]};}});
 expect(offers).toEqual([undefined]);
 expect(rows.find(item=>item.id==="tests")!.detail.join("\n")).toContain("boom");
 offers.length=0;
 const asked:string[]=[];
 await gates(directory,{remote:async call=>{asked.push(call.gate.paths.join(","));return partial(true,FILES[1]!,"queue-timeout")(call);},tests:async request=>{offers.push(await request.offload?.(FILES[1]!,new AbortController().signal));return {passed:true,lines:[]};}});
 expect(asked.filter(paths=>paths===FILES[1]),"a file without room may be offered again while this machine waits for capacity").toHaveLength(1);
}));
