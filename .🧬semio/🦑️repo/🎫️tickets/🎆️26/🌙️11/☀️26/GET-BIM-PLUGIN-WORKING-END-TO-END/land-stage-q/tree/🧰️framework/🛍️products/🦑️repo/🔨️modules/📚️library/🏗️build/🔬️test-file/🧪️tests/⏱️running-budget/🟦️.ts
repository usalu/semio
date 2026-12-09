/** ⏱️ Law: a test file's time budget counts only the time its child runs. The wait for a capacity grant is its own bound, reported apart (`waitedMs`); a file that got no grant within the bound is not run (`notRun` capacity), which is neither a pass nor a failure: the run is incomplete, retry later (exit code 3). Every file that ran reports the time it ran against the budget it was given. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";
import {runTestFileRoutesV1} from "../../🏃️run/🟦️.ts";
import {createTestFileCapacityV1,TestFileCapacityExpiredV1,type TestFileCapacityV1} from "../../🛂️capacity/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {readTestFileTablesV1,renderTestFileResultV1,routeTestFilesV1,testFileResultV1,validateTestFileDocumentV1,type TestFileRowV1} from "../../🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};
import {CARGO_PREPARATION_CEILING_FACTOR_V1} from "../../🏃️run/🦀️cargo-phases/🟦️.ts";

const root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const here="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🧫️fixtures",passing=here+"/🟢️passing/🟦️.ts";
const ajv=new Ajv({strict:false,allowUnionTypes:true}),check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Result"});
const filled=(rows:readonly Record<string,unknown>[]):TestFileRowV1[]=>rows.map(row=>({mode:"plain",table:null,suite:"plain",...row}) as TestFileRowV1);
const grant={environment:{},megabytes:0},tables=new Map() as ReturnType<typeof readTestFileTablesV1>;
const nothing=()=>{};

test("the verdict of a run, its schema validity and the budget and wait lines each row prints agree with the independent Python reading on every case, in both languages",()=>{
 const found=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"..","..","🧬️schema","🔣️.json")],{encoding:"utf8"});
 expect(found.status,found.stderr).toBe(0);
 const theirs=JSON.parse(found.stdout) as {id:string;status:string;counts:unknown;valid:boolean;fragments:{budget?:[number,number];waited?:number}[]}[];
 corpus.cases.forEach((row,at)=>{
  const rows=filled(row.rows),result=testFileResultV1(rows,1,false),answer=theirs[at]!;
  expect(answer.id).toBe(row.id);expect(result.status,row.id).toBe(answer.status as never);expect(result.status,row.id).toBe(row.status as never);
  expect(result.counts,row.id).toEqual(answer.counts as never);
  expect(check(result),row.id+JSON.stringify(check.errors?.[0])).toBe(true);expect(answer.valid,row.id).toBe(true);expect(validateTestFileDocumentV1("Result",result),row.id).toEqual([]);
  for(const language of ["en","de"] as const){
   const lines=renderTestFileResultV1(result,language).split("\n");
   rows.forEach((file,index)=>{
    const line=lines[index]!,expected=answer.fragments[index]!;
    if(expected.budget!==undefined){expect(line,row.id+" "+file.file).toContain(` ${expected.budget[0]} `);expect(line).toContain(` ${expected.budget[1]} s`);}
    else expect(line).not.toContain("running budget");
    if(file.status==="passed"||file.status==="failed")expect(line.includes("waited")||line.includes("wartete"),row.id+" "+file.file).toBe(expected.waited!==undefined);
   });
  }
 });
 expect(theirs.map(answer=>answer.status)).toContain("incomplete");expect(theirs.map(answer=>answer.status)).toContain("failed");
 const invalid=JSON.parse(JSON.stringify(testFileResultV1(filled([{file:"a.ts",status:"passed",seconds:1,runningMs:1.5}]),1,false)));
 expect(check(invalid)).toBe(false);expect(validateTestFileDocumentV1("Result",invalid).length).toBeGreaterThan(0);
});

test("the wait for a capacity grant never counts as running time: the row reports the wait apart, the running time and the budget the file was given, and the wait is asked with its own bound",async()=>{
 let clock=0;const asked:(number|undefined)[]=[];
 const capacity:TestFileCapacityV1=async(_suite,_environment,body,_cargo,wait)=>{asked.push(wait?.milliseconds);clock+=500000;return body(grant);};
 const routes=routeTestFilesV1(root,[passing],tables),run=(extra:object)=>runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{tables,notice:nothing,now:()=>clock,capacity,...extra});
 const result=await run({});
 const row=result.files[0]!;
 expect(["passed","failed"]).toContain(row.status);expect(row.waitedMs).toBe(500000);expect(row.runningMs).toBe(0);expect(row.seconds).toBe(0);
 expect(row.budgetMs).toBeGreaterThanOrEqual(routes[0]!.budgetMs);
 expect(check(result)).toBe(true);
 expect(asked).toEqual([policy.capacityWaitMs]);
 await run({capacityWaitMs:4321});
 expect(asked).toEqual([policy.capacityWaitMs,4321]);
 await run({capacityWaitMs:null});
 expect(asked).toEqual([policy.capacityWaitMs,4321,undefined]);
 expect(renderTestFileResultV1(result,"en")).toContain("waited 500 s for capacity");
 expect(renderTestFileResultV1(result,"de")).toContain("wartete 500 s auf Kapazität");
},120000);

test("a file that got no capacity grant within the bound is not run: no child started, neither passed nor failed, the run is incomplete and `repo test-file` answers with exit code 3 and the notice in both languages",async()=>{
 const expired:TestFileCapacityV1=async()=>{throw new TestFileCapacityExpiredV1(120400,"[capacity] waiting 12s for cargo-orchestration");};
 const routes=routeTestFilesV1(root,[passing],tables),notices:string[]=[];
 const result=await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{tables,notice:line=>notices.push(line),capacity:expired});
 expect(result.files).toHaveLength(1);
 expect(result.files[0]).toMatchObject({status:"not-run",notRun:"capacity",waitedMs:120400,seconds:0,error:"[capacity] waiting 12s for cargo-orchestration"});
 expect(result.files[0]!.runningMs).toBeUndefined();
 expect(result.status).toBe("incomplete");expect(result.counts).toMatchObject({failed:0,passed:0,notRun:1});
 expect(check(result)).toBe(true);
 expect(notices.join("\n")).toContain("not run");expect(notices.join("\n")).toContain("cargo-orchestration");
 expect(renderTestFileResultV1(result,"en")).toContain("NOT RUN (capacity, retry later)");
 expect(renderTestFileResultV1(result,"de")).toContain("NICHT AUSGEFÜHRT (Kapazität");
 expect(renderTestFileResultV1(result,"en")).toContain("INCOMPLETE");
 const written:string[]=[],code=await runTestFileCliV1(root,["--json","--",passing],{SEMIO_TEST_FILE_OFFLOAD:"never"},line=>written.push(line),{directory:root,notice:nothing,run:{capacity:expired},vitest:async()=>({root:".",include:[],exclude:[],environment:"node"})});
 expect(code).toBe(3);expect((JSON.parse(written.join("\n")) as {status:string}).status).toBe("incomplete");
},120000);

test("the capacity gate stops a wait that outlasts its bound with the wait it printed, never stops a grant that was admitted in time even when the body runs longer than the bound, and a failing body stays its own error",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-test-file-capacity-"));
 try{
  const hold=(async(options:{control:{signal:AbortSignal};write?:(line:string)=>void},body:(handle:unknown)=>Promise<unknown>)=>{
   if(options.write===undefined)throw Error("no writer");
   options.write("[capacity] waiting 7s for test-file: memory pressure");
   const abandoned=new Promise<never>((_accept,fail)=>{options.control.signal.addEventListener("abort",()=>fail(options.control.signal.reason),{once:true});});
   return Promise.race([abandoned,new Promise<never>(()=>{})]).then(()=>body({environment:{},plan:{memoryMegabytes:1}}));
  }) as never,admitted=(async(_options:unknown,body:(handle:unknown)=>Promise<unknown>)=>body({environment:{SEMIO_X:"1"},plan:{memoryMegabytes:64}})) as never;
  const quiet=()=>{};
  const stuck=createTestFileCapacityV1({directory,hold,write:quiet}),error=await stuck("suite",{},async()=>1,undefined,{milliseconds:30}).then(()=>undefined,reason=>reason as TestFileCapacityExpiredV1);
  expect(error).toBeInstanceOf(TestFileCapacityExpiredV1);expect(error!.code).toBe("capacity-wait-expired");
  expect(error!.holder).toContain("waiting 7s for test-file");expect(error!.waitedMs).toBeGreaterThanOrEqual(25);
  const fast=createTestFileCapacityV1({directory,hold:admitted,write:quiet});
  expect(await fast("suite",{},async grant=>{await new Promise(done=>setTimeout(done,90));return grant.environment.SEMIO_X;},undefined,{milliseconds:30})).toBe("1");
  await expect(fast("suite",{},async()=>{throw Error("child failed");},undefined,{milliseconds:30})).rejects.toThrow("child failed");
  const cancelled=new AbortController(),pending=stuck("suite",{},async()=>1,undefined,{milliseconds:1000,signal:cancelled.signal});cancelled.abort(Error("scheduler cancelled"));await expect(pending).rejects.toThrow("scheduler cancelled");
 }finally{rmSync(directory,{recursive:true,force:true});}
});


test("cargo waits for the scheduler before capacity and starts its execution budget after both admissions",async()=>{
 let clock=0,capacityCalls=0,children=0,executionBudget=0,preparationBudget=0;const route={...routeTestFilesV1(root,[passing],tables)[0]!,mode:"cargo" as const,runner:"cargo-test",selection:{program:"repo" as const,manifest:"Cargo.toml",crate:"missing-fixture",kind:"lib" as const,target:null,arguments:["cargo","--","test","-p","missing-fixture","--lib"]}},capacity:TestFileCapacityV1=async(_suite,environment,body,_args,wait)=>{capacityCalls++;expect(environment.SEMIO_SCHEDULED_JOB).toBe("owned-fixture");expect(wait?.signal).toBeDefined();clock+=2000;return body(grant);};
 const {createNativeBuildCallerCapabilitiesV1}=await import("../../../📥️caller/🟦️.ts"),bootstrap=async(root:string,args:readonly string[],environment:NodeJS.ProcessEnv)=>createNativeBuildCallerCapabilitiesV1(root,args,"nx",environment);
 const schedule=(async(options:any)=>{expect(capacityCalls).toBe(0);clock+=500000;options.environment.SEMIO_SCHEDULED_JOB="owned-fixture";try{await options.work({jobId:"owned-fixture",signal:new AbortController().signal,progress:()=>{}});return{exit:"ok",shared:false};}finally{delete options.environment.SEMIO_SCHEDULED_JOB;}}) as never;
 let fingerprints=0;
 const result=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables,notice:nothing,ensureWarden:nothing,now:()=>clock,capacity,schedule,cargoFingerprint:async()=>{fingerprints++;return"fixture-fingerprint";},bootstrap:bootstrap as never,runSelection:async(_invocation,_checkout,_route,_environment,execution,preparation)=>{children++;executionBudget=execution;preparationBudget=preparation;clock+=3000;process.stderr.write("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n");}});
 expect(fingerprints).toBe(2);expect(capacityCalls).toBe(1);expect(children).toBe(1);expect(preparationBudget).toBe(policy.native.cargo.maximumFundedMs);expect(executionBudget).toBeGreaterThanOrEqual(policy.native.budgetMs);expect(result.files[0]).toMatchObject({status:"passed",schedulerWaitedMs:500000,waitedMs:2000,runningMs:3000,budgetMs:preparationBudget*CARGO_PREPARATION_CEILING_FACTOR_V1+executionBudget,pass:1});expect(check(result)).toBe(true);
 const sharedSchedule=(async()=>{clock+=4000;return{exit:"ok",shared:true};}) as never,sharedResult=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables,notice:nothing,ensureWarden:nothing,now:()=>clock,capacity,schedule:sharedSchedule,cargoFingerprint:()=>"fixture-fingerprint",bootstrap:bootstrap as never,runSelection:async()=>{children++;}});expect(capacityCalls).toBe(1);expect(children).toBe(1);expect(sharedResult.files[0]).toMatchObject({status:"passed",shared:true,schedulerWaitedMs:4000,runningMs:0});expect(sharedResult.files[0]!.pass).toBeUndefined();expect(check(sharedResult)).toBe(true);const failure=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables,notice:nothing,ensureWarden:nothing,now:()=>clock,capacity,schedule:(async()=>({exit:"failed",shared:true})) as never,cargoFingerprint:()=>"fixture-fingerprint"});expect(failure.files[0]).toMatchObject({status:"failed",shared:true});expect(failure.files[0]!.pass).toBeUndefined();expect(capacityCalls).toBe(1);await expect(runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables,notice:nothing,ensureWarden:nothing,capacity,schedule:(async()=>({exit:"cancelled",shared:false})) as never,cargoFingerprint:()=>"fixture-fingerprint"})).rejects.toThrow();expect(capacityCalls).toBe(1);
},15000);


test("a real scheduler holds Cargo test-file outside capacity until a competing job releases",async()=>{
 const {createFileSchedulerStoreV1}=await import("../../../🗓️scheduler/💾️store/🟦️.ts"),{runScheduledV1}=await import("../../../🗓️scheduler/🎟️ticket/🟦️.ts"),{SCHEDULER_POLICY_V1}=await import("../../../🗓️scheduler/🟦️.ts"),{runScheduledInvocationV1}=await import("../../../🧭️invocation/🗓️schedule/🟦️.ts"),{createNativeBuildCallerCapabilitiesV1}=await import("../../../📥️caller/🟦️.ts"),{runRepositoryCommand}=await import("../../../../🏃️process/🎛️owned-execution/🟦️.ts"),parent=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!parent)throw Error("Ticket test artifact directory required");mkdirSync(parent,{recursive:true});const directory=mkdtempSync(join(parent,"scheduler-law-")),policy={...SCHEDULER_POLICY_V1,pollMs:5,maxConcurrent:1,maxPerAgent:1,heartbeatTimeoutMs:60000},store=createFileSchedulerStoreV1(directory,policy,{host:()=>({budgetMegabytes:100000})});let release!:()=>void,started!:()=>void,queued!:()=>void,capacityCalls=0,childCalls=0,job="";const held=new Promise<void>(r=>release=r),ready=new Promise<void>(r=>started=r),waiting=new Promise<void>(r=>queued=r),block=runScheduledV1(store,{id:"blocker",agent:"other",workspace:root,class:"compile",priority:"agent",depth:0,key:"held-job",weight:1,estimate:{class:"fixture",floorMegabytes:1,limitMegabytes:1}},async()=>{started();await held;return{exit:"ok"};});
 const route={...routeTestFilesV1(root,[passing],tables)[0]!,mode:"cargo" as const,runner:"cargo-test",selection:{program:"repo" as const,manifest:"Cargo.toml",crate:"fixture",kind:"lib" as const,target:null,arguments:["cargo","--","test","-p","fixture","--lib"]}},capacity:TestFileCapacityV1=async(_suite,environment,body)=>{capacityCalls++;job=environment.SEMIO_SCHEDULED_JOB!;return body(grant);},bootstrap=async(root:string,args:readonly string[],environment:NodeJS.ProcessEnv)=>createNativeBuildCallerCapabilitiesV1(root,args,"nx",environment),schedule=(options:any)=>runScheduledInvocationV1({...options,store,write:(line:string)=>{if(/Queued in the scheduler|Warteschlange des Planers/.test(line))queued();}});
 try{await ready;const run=runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables,notice:nothing,ensureWarden:nothing,capacity,schedule,cargoFingerprint:()=>"fixture-fingerprint",bootstrap:bootstrap as never,runSelection:async(invocation,checkout,_route,environment)=>{childCalls++;await runRepositoryCommand(invocation,process.execPath,["-e",`console.log("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out")`],checkout,"fixture-cargo",{version:1,maximumElapsedMilliseconds:5000,output:{maximumBytes:10000,maximumLines:100}},{stdout:"stderr",env:environment});}});await waiting;expect(capacityCalls).toBe(0);expect(childCalls).toBe(0);expect((await store.snapshot()).queued.length).toBe(1);release();const result=await run;await block;expect(capacityCalls).toBe(1);expect(childCalls).toBe(1);expect(job).not.toBe("");expect(result.files[0]).toMatchObject({status:"passed",pass:1});expect((await store.snapshot()).running.length).toBe(0);
 let release2!:()=>void,started2!:()=>void,queued2!:()=>void;const held2=new Promise<void>(r=>release2=r),ready2=new Promise<void>(r=>started2=r),waiting2=new Promise<void>(r=>queued2=r),block2=runScheduledV1(store,{id:"blocker-two",agent:"other",workspace:root,class:"compile",priority:"agent",depth:0,key:"held-two",weight:1,estimate:{class:"fixture",floorMegabytes:1,limitMegabytes:1}},async()=>{started2();await held2;return{exit:"ok"};});
 try{await ready2;const cancelled=runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables,notice:nothing,ensureWarden:nothing,capacity,schedule:((options:any)=>runScheduledInvocationV1({...options,store,write:(line:string)=>{if(/Queued in the scheduler|Warteschlange des Planers/.test(line))queued2();}})),cargoFingerprint:()=>"fixture-fingerprint"});const outcome=cancelled.then(()=>"resolved",(error:unknown)=>error);await waiting2;await store.transact((state,at)=>{const entry=Object.values(state.jobs).find(row=>row.key.startsWith("test-file"));if(!entry)throw Error("queued ticket missing");const ticket=Object.keys(entry.tickets)[0]!;return{events:[{type:"cancelled" as const,at,ticket}],result:undefined};});expect(await outcome).toMatchObject({code:"cancelled",key:"test-file.run.cancelled"});expect(capacityCalls).toBe(1);expect(childCalls).toBe(1);expect((await store.snapshot()).queued.length).toBe(0);}finally{release2();await block2;}
 }finally{release();await block.catch(()=>undefined);rmSync(directory,{recursive:true,force:true});}
},15000);


test("cargo preparation output cannot count as a test verdict",async()=>{
 const route={...routeTestFilesV1(root,[passing],tables)[0]!,mode:"cargo" as const,runner:"cargo-test",selection:{program:"repo" as const,manifest:"Cargo.toml",crate:"missing-fixture",kind:"lib" as const,target:null,arguments:["cargo","--","test","-p","missing-fixture","--lib"]}};
 const {createNativeBuildCallerCapabilitiesV1}=await import("../../../📥️caller/🟦️.ts"),bootstrap=async(root:string,args:readonly string[],environment:NodeJS.ProcessEnv)=>createNativeBuildCallerCapabilitiesV1(root,args,"nx",environment);
 const schedule=(async(options:any)=>{await options.work({jobId:"fixture",signal:new AbortController().signal,progress:()=>{}});return{exit:"ok",shared:false};}) as never;
 const result=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables,notice:nothing,ensureWarden:nothing,schedule,cargoFingerprint:()=>"fixture",bootstrap:bootstrap as never,runSelection:async(_invocation,_checkout,_route,_environment,_execution,_preparation,onTestStart)=>{process.stderr.write("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n");onTestStart();}});
 expect(result.files[0]?.status).toBe("failed");expect(result.files[0]?.pass).toBeUndefined();
});


test("a real suite child receives preparation time in addition to its execution budget",async()=>{
 const owner=policy.tables.find(row=>row.id==="build")!,module=passing.slice(owner.root.length+1),suite={id:"phase-budget-law",budgetMs:1000,preparationMs:2000,typecheck:"none" as const,files:[module]},localTables=new Map([["build",{version:1 as const,suites:[suite],codeSuites:[],helpers:[]}]]),route={file:passing,mode:"suite" as const,runner:"bun-test" as const,environment:"node" as const,table:"build",suite:suite.id,owner:"build",typecheck:"none" as const,budgetMs:suite.budgetMs,python:false,launcher:null,runsOnHost:true};
 const result=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables:localTables,notice:nothing,ensureWarden:nothing,capacity:async(_suite,_environment,body)=>body(grant)});expect(result.files[0]).toMatchObject({status:"passed"});expect(check(result)).toBe(true);
 const bare=new Map([["build",{version:1 as const,suites:[{...suite,preparationMs:0}],codeSuites:[],helpers:[]}]]),without=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{tables:bare,notice:nothing,ensureWarden:nothing,capacity:async(_suite,_environment,body)=>body(grant)});
 expect(without.files[0]).toMatchObject({status:"passed"});expect((result.files[0]!.budgetMs??0)-(without.files[0]!.budgetMs??0),"the preparation time is added whole, whatever the speed factor of a busy host does to the execution budget").toBe(2000);expect(without.files[0]!.budgetMs??0).toBeGreaterThanOrEqual(1000);
},15000);

test("the files of one gate keep one place in the capacity line: the runner hands the queue time of its caller to the wait, the gate books it on the request, and a cancelled wait is a file not run, never a failure",async()=>{
 const seen:(number|undefined)[]=[];
 const capacity:TestFileCapacityV1=async(_suite,_environment,body,_cargo,wait)=>{seen.push(wait?.queuedSinceMs);return body(grant);};
 const routes=routeTestFilesV1(root,[passing],tables);
 await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{tables,notice:nothing,capacity,capacityQueuedSinceMs:4242});
 await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{tables,notice:nothing,capacity});
 expect(seen).toEqual([4242,undefined]);
 const directory=mkdtempSync(join(tmpdir(),"semio-test-file-since-"));
 try{
  const booked:(number|undefined)[]=[],hold=(async(options:{request:{queuedSinceMs?:number}},body:(handle:unknown)=>Promise<unknown>)=>{booked.push(options.request.queuedSinceMs);return body({environment:{},plan:{memoryMegabytes:1}});}) as never,gate=createTestFileCapacityV1({directory,hold,write:()=>{}});
  await gate("suite",{},async()=>1,undefined,{milliseconds:1000,queuedSinceMs:4242});await gate("suite",{},async()=>1,undefined,{milliseconds:1000});
  expect(booked).toEqual([4242,undefined]);
 }finally{rmSync(directory,{recursive:true,force:true});}
 const stop=new AbortController();stop.abort(Error("fleet took the file"));
 const cancelled:TestFileCapacityV1=async(_suite,_environment,_body,_cargo,wait)=>{throw wait?.signal?.reason??Error("no signal");};
 const result=await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{tables,notice:nothing,capacity:cancelled,capacitySignal:stop.signal});
 expect(result.files[0]).toMatchObject({status:"not-run",notRun:"capacity",seconds:0});
 expect(result.status).toBe("incomplete");expect(check(result)).toBe(true);
},120000);
