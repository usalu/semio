/** 🧵️ Contract of the pool of `repo test-file`: files run concurrently under a bounded width, results stream in completion order and are returned in file order, a file past its deadline is reported with the test it was running and only its own process tree ends, and cancellation ends the running files and leaves the rest not run. Fake runners cover the scheduler; a real child process covers the tree end.
 * @see ../../🧵️pool/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import verification from "./verification.json" with {type:"json"};
import {dirname} from "node:path";
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import progress from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🟨️bun/🧵️progress/🔣️.json" with {type:"json"};
import {installTestProgressV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🟨️bun/🧵️progress/🟦️.ts";
import {testFileResultV1,validateTestFileDocumentV1,type TestFilePolicyV1,type TestFileRowV1} from "../../🟦️.ts";
import {runTestFilePoolV1,testFilePoolRowsV1,testFilePoolWidthV1,testFileRunningTestV1,type TestFilePoolJobV1,type TestFilePoolPortsV1,type TestFilePoolVerdictV1} from "../../🧵️pool/🟦️.ts";
import {createTestFileChildRunnerV1} from "../../🧵️pool/🚀️child/🟦️.ts";

const rules=policy as TestFilePolicyV1,pause=(ms:number)=>new Promise<void>(resolve=>setTimeout(resolve,ms));
const jobs=(count:number,budgetMs=10_000):readonly TestFilePoolJobV1[]=>Array.from({length:count},(_,index)=>({file:`f${index}.ts`,index,budgetMs}));
const passed=(file:string):TestFilePoolVerdictV1=>({rows:[{file,mode:"plain",table:null,suite:"plain",status:"passed",seconds:0}],output:file+" ok\n",exit:0});
const timings={queueMs:60_000,graceMs:30,tickMs:5};

test("the width is the policy default, overridden by a whole number of the environment, bounded by the ceiling and the number of files",()=>{
 const variable=rules.pool.variables.jobs;
 expect(testFilePoolWidthV1(rules,{},114)).toBe(rules.pool.concurrency);
 expect(testFilePoolWidthV1(rules,{[variable]:"2"},114)).toBe(2);
 expect(testFilePoolWidthV1(rules,{[variable]:"1"},114)).toBe(1);
 expect(testFilePoolWidthV1(rules,{[variable]:"9999"},114)).toBe(rules.pool.maximumConcurrency);
 expect(testFilePoolWidthV1(rules,{[variable]:"8"},3)).toBe(3);
 for(const bad of ["0x4","-1","two",""])expect(testFilePoolWidthV1(rules,{[variable]:bad},114),bad).toBe(rules.pool.concurrency);
 expect(testFilePoolWidthV1(rules,{[variable]:"0"},5)).toBe(1);
});

test("files run concurrently up to the width, announce in completion order and return in file order",async()=>{
 let live=0,peak=0;
 const delays=[60,10,40,10,30],announced:string[]=[];
 const outcomes=await runTestFilePoolV1(jobs(5),2,{...timings,run:async job=>{live++;peak=Math.max(peak,live);await pause(delays[job.index]!);live--;return passed(job.file);},settled:(outcome,done,total)=>{announced.push(outcome.job.file+":"+done+"/"+total);}});
 expect(peak).toBe(2);
 expect(outcomes.map(outcome=>outcome.job.file)).toEqual(["f0.ts","f1.ts","f2.ts","f3.ts","f4.ts"]);
 expect(outcomes.every(outcome=>outcome.kind==="ran")).toBe(true);
 expect(announced[0]).toBe("f1.ts:1/5");
 expect(announced.at(-1)!.endsWith(":5/5")).toBe(true);
 expect(announced.indexOf("f1.ts:1/5")).toBeLessThan(announced.findIndex(line=>line.startsWith("f0.ts")));
});

test("width one runs the files one after the other",async()=>{
 let live=0,peak=0;
 await runTestFilePoolV1(jobs(4),1,{...timings,run:async job=>{live++;peak=Math.max(peak,live);await pause(5);live--;return passed(job.file);}});
 expect(peak).toBe(1);
});

test("a file past its deadline is reported with its running test and only its own run is aborted",async()=>{
 const aborted:string[]=[],signals=new Map<string,AbortSignal>();
 const ports:TestFilePoolPortsV1={...timings,
  run:(job,signal)=>{
   signals.set(job.file,signal);
   if(job.index!==1)return pause(30).then(()=>passed(job.file));
   return new Promise((_,reject)=>{signal.addEventListener("abort",()=>{aborted.push(job.file);reject(Error("ended"));});});
  },
  admitted:()=>true,
  currentTest:job=>job.index===1?"stalls > the hung test":undefined,
  partialOutput:job=>"partial "+job.file,
 };
 const outcomes=await runTestFilePoolV1(jobs(3).map(job=>({...job,budgetMs:job.index===1?40:10_000})),3,ports);
 expect(outcomes.map(outcome=>outcome.kind)).toEqual(["ran","timeout","ran"]);
 const stalled=outcomes[1]!;
 expect(stalled.kind==="timeout"&&stalled.test).toBe("stalls > the hung test");
 expect(stalled.kind==="timeout"&&stalled.output).toBe("partial f1.ts");
 expect(aborted).toEqual(["f1.ts"]);
 expect(signals.get("f0.ts")!.aborted).toBe(false);
 expect(signals.get("f2.ts")!.aborted).toBe(false);
});

test("a run that is not admitted yet is given the queue allowance on top of its budget, and times out without a running test when it never reports one",async()=>{
 let aborted=0;
 const hang=(job:TestFilePoolJobV1,signal:AbortSignal)=>new Promise<TestFilePoolVerdictV1>((_,reject)=>{signal.addEventListener("abort",()=>{aborted++;reject(Error("ended"));});void job;});
 const stop=new AbortController(),waiting=runTestFilePoolV1(jobs(1,20),1,{...timings,queueMs:10_000,run:hang,admitted:()=>false},stop.signal),patient=await Promise.race([waiting,pause(120).then(()=>"still waiting" as const)]);
 expect(patient).toBe("still waiting");
 expect(aborted).toBe(0);
 stop.abort();
 expect((await waiting)[0]!.kind).toBe("cancelled");
 aborted=0;
 const impatient=await runTestFilePoolV1(jobs(1,20),1,{...timings,queueMs:0,run:hang,admitted:()=>false});
 expect(impatient[0]).toMatchObject({kind:"timeout",test:undefined});
 expect(aborted).toBe(1);
});

test("a timed-out run that ignores its signal does not hold the pool beyond one more grace",async()=>{
 const started=performance.now();
 const outcomes=await runTestFilePoolV1(jobs(2,10),1,{...timings,run:job=>job.index===0?new Promise<TestFilePoolVerdictV1>(()=>{}):Promise.resolve(passed(job.file)),admitted:()=>true});
 expect(outcomes.map(outcome=>outcome.kind)).toEqual(["timeout","ran"]);
 expect(performance.now()-started).toBeLessThan(2000);
});

test("cancelling ends the running files and leaves the unstarted ones not run",async()=>{
 const control=new AbortController(),seen:string[]=[];
 const outcomes=await runTestFilePoolV1(jobs(5),2,{...timings,run:(job,signal)=>{seen.push(job.file);if(job.index===0)setTimeout(()=>{control.abort();},20);return new Promise((_,reject)=>{signal.addEventListener("abort",()=>{reject(Error("ended"));});});}},control.signal);
 expect(seen).toEqual(["f0.ts","f1.ts"]);
 expect(outcomes.map(outcome=>outcome.kind)).toEqual(["cancelled","cancelled","not-run","not-run","not-run"]);
});

test("a failing run is a failed outcome, not an exception of the pool",async()=>{
 const outcomes=await runTestFilePoolV1(jobs(2),2,{...timings,run:job=>job.index===0?Promise.reject(Error("spawn refused")):Promise.resolve(passed(job.file))});
 expect(outcomes[0]).toMatchObject({kind:"failed",error:"spawn refused"});
 expect(outcomes[1]!.kind).toBe("ran");
});

test("the rows of a timeout name the deadline and the running test in both languages; a child without a verdict is a typed fault, never a failed row",()=>{
 const identity={file:"a.ts",mode:"plain" as const,table:null,suite:"plain"},job={file:"a.ts",index:0,budgetMs:301_000};
 const timeout=(language:"en"|"de")=>testFilePoolRowsV1({kind:"timeout",job,test:"clash > diverges",seconds:300,output:"x"},identity,language,400,output=>output)[0]!;
 expect(timeout("en")).toMatchObject({status:"failed",error:"a.ts exceeded its deadline of 301 s; its process tree was ended; running test: clash > diverges",tail:"x"});
 expect(timeout("de").error).toContain("laufender Test: clash > diverges");
 const unknown=testFilePoolRowsV1({kind:"timeout",job,test:undefined,seconds:1,output:""},identity,"en",400,output=>output)[0]!;
 expect(unknown.error).toContain("unknown");
 const empty=testFilePoolRowsV1({kind:"ran",job,verdict:{rows:[],output:"boom",exit:3},seconds:1},identity,"en",400,output=>output)[0]!;
 expect(empty).toMatchObject({status:"not-run",notRun:"fault",fault:{exitCode:3,signal:null},tail:"boom"});
 expect(empty.error).toContain("exit code 3");
 expect(testFilePoolRowsV1({kind:"not-run",job},identity,"en",400,output=>output)[0]!.status).toBe("not-run");
});

test("the progress reporter creates its file, names the test from its start to its end, and installs nothing without a file",()=>{
 const directory=mkdtempSync(join(tmpdir(),"progress-")),file=join(directory,"p");
 try{
  const hooks:{before:(()=>void)[];after:(()=>void)[]}={before:[],after:[]};let name:string|undefined="suite > case";
  expect(installTestProgressV1(undefined,{beforeEach:()=>{},afterEach:()=>{},current:()=>name})).toBe(false);
  expect(installTestProgressV1(file,{beforeEach:hook=>hooks.before.push(hook),afterEach:hook=>hooks.after.push(hook),current:()=>name})).toBe(true);
  expect(existsSync(file)&&testFileRunningTestV1(file)).toBe(undefined);
  hooks.before[0]!();expect(testFileRunningTestV1(file)).toBe("suite > case");
  hooks.after[0]!();expect(testFileRunningTestV1(file)).toBeUndefined();
  name=undefined;hooks.before[0]!();expect(testFileRunningTestV1(file)).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the progress variable of the policy is the one the test preload reads",()=>{
 expect(rules.pool.variables.progress).toBe(progress.variable);
 expect(validateTestFileDocumentV1("Policy",policy)).toEqual([]);
 expect(rules.pool.concurrency).toBeLessThanOrEqual(rules.pool.maximumConcurrency);
});

const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};

test("real child processes: a hung file is ended with its whole tree and named by its running test while the others pass",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"pool-real-")),pidFile=join(directory,"grandchild.pid");
 const variables=rules.pool.variables,verdict=JSON.stringify(testFileResultV1([{file:"ok.ts",mode:"plain",table:null,suite:"plain",status:"passed",seconds:0}],0,false));
 const script=(hang:boolean)=>hang
  ?`const {spawn}=require("node:child_process"),{writeFileSync}=require("node:fs");const g=spawn(process.execPath,["-e","setInterval(()=>{},1000)"],{stdio:"ignore"});writeFileSync(${JSON.stringify(pidFile)},String(g.pid));writeFileSync(process.env.${variables.progress},"hangs > forever");setInterval(()=>{},1000);`
  :`const {writeFileSync}=require("node:fs");writeFileSync(process.env.${variables.progress},"");setTimeout(()=>{writeFileSync(process.env.${rules.result.variable},${JSON.stringify(verdict)});},50);`;
 const runner=createTestFileChildRunnerV1({program:process.execPath,cwd:directory,environment:{...process.env},rules,language:"en",scratch:join(directory,"scratch"),arguments:file=>["-e",script(file==="hang.ts")]});
 try{
  const outcomes=await runTestFilePoolV1([{file:"ok.ts",index:0,budgetMs:20_000},{file:"hang.ts",index:1,budgetMs:600},{file:"ok2.ts",index:2,budgetMs:20_000}],3,{...runner.ports,queueMs:20_000,graceMs:200,tickMs:20});
  expect(outcomes.map(outcome=>outcome.kind)).toEqual(["ran","timeout","ran"]);
  expect(outcomes[1]).toMatchObject({kind:"timeout",test:"hangs > forever"});
  expect(outcomes[0]!.kind==="ran"&&outcomes[0]!.verdict.rows[0]!.status).toBe("passed");
  const grandchild=Number(readFileSync(pidFile,"utf8"));
  for(let waited=0;alive(grandchild)&&waited<5000;waited+=50)await pause(50);
  expect(alive(grandchild)).toBe(false);
 }finally{runner.dispose();rmSync(directory,{recursive:true,force:true});}
},30_000);

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();

test("the command fans several files out to the pool, streams a line per finished file and writes one result in file order; a file whose child gives no verdict stays alone without a result",async()=>{
 const here=join(import.meta.dir,"..").slice(checkout.length+1).split("\\").join("/"),first=here+"/🧵️pool/🟦️.ts",second=here+"/cargo-phases.test.ts";
 const lines:string[]=[],notices:string[]=[],emitted:string[]=[],started:string[]=[];
 const child=()=>({
  ports:{
   run:async(job:TestFilePoolJobV1)=>{started.push(job.file);await pause(job.file===first?60:5);return job.file===first?{rows:[],output:"",exit:null}:{...passed(job.file),output:"second output\n"};},
   admitted:()=>true,
   currentTest:(job:TestFilePoolJobV1)=>job.file===first?"suite > the hung one":undefined,
  } as never,
  dispose:()=>{},
 });
 const environment={...process.env,SEMIO_LANGUAGE:"en",[rules.pool.variables.jobs]:"2"};
 const code=await runTestFileCliV1(checkout,["--json",first,second],environment,line=>{lines.push(line);},{notice:line=>{notices.push(line);},pool:{program:"unused",child,emit:text=>{emitted.push(text);}}});
 const result=JSON.parse(lines.join("\n")) as {status:string;files:TestFileRowV1[]};
 expect(started.sort()).toEqual([first,second].sort());
 expect(result.files.map(row=>row.file)).toEqual([first,second]);
 expect(result.files[0]).toMatchObject({status:"not-run",notRun:"fault"});
 expect(result.files[1]!.status).toBe("passed");
 expect(result.status).toBe("incomplete");
 expect(code).toBe(3);
 expect(emitted).toEqual(["second output\n"]);
 expect(notices.some(line=>line.includes("running 2 files with up to 2 at a time"))).toBe(true);
 expect(notices.filter(line=>line.includes("/2 ")&&line.includes("s)")).length).toBe(2);
 expect(notices.findIndex(line=>line.includes(second)&&line.includes("passed"))).toBeLessThan(notices.findIndex(line=>line.includes(first)&&line.includes("incomplete")));
});

test("the command runs one after the other when the width is one, so no child run is made",async()=>{
 const made:string[]=[],lines:string[]=[];
 const code=await runTestFileCliV1(checkout,["--dry-run","--json",import.meta.path.slice(checkout.length+1)],{...process.env,SEMIO_LANGUAGE:"en",[rules.pool.variables.jobs]:"1"},line=>{lines.push(line);},{notice:()=>{},pool:{program:"unused",child:()=>{made.push("child");throw Error("no pool");}}});
 expect(code).toBe(0);
 expect(made).toEqual([]);
});

test("a child that ends without a verdict before it ran any test is a setup fault: the pool ends and gives the files back to the caller, while a verdict-less child that was admitted stays a file without a result",async()=>{
 const here=join(import.meta.dir,"..").slice(checkout.length+1).split("\\").join("/"),first=here+"/🧵️pool/🟦️.ts",second=here+"/cargo-phases.test.ts";
 const notices:string[]=[],lines:string[]=[],emitted:string[]=[],started:string[]=[];
 const child=(admitted:boolean)=>()=>({
  ports:{run:async(job:TestFilePoolJobV1)=>{started.push(job.file);await pause(job.file===first?5:60);return {rows:[],output:"File is outside the checkout: "+job.file+"\n",exit:2};},admitted:()=>admitted} as never,
  dispose:()=>{},
 });
 const environment={...process.env,SEMIO_LANGUAGE:"en",[rules.pool.variables.jobs]:"2"};
 const options=(admitted:boolean)=>({notice:(line:string)=>{notices.push(line);},pool:{program:"unused",child:child(admitted),emit:(text:string)=>{emitted.push(text);}}});
 const dry=await runTestFileCliV1(checkout,["--dry-run","--json",first,second],environment,line=>{lines.push(line);},options(false));
 expect(dry).toBe(0);
 const {runTestFilePooledV1}=await import("../../🧵️pool/🏃️run/🟦️.ts"),route=(file:string)=>({file,mode:"plain" as const,runner:"bun" as never,environment:"host" as never,table:null,suite:"plain",owner:"x",typecheck:"none" as const,budgetMs:60_000,python:false,launcher:null,runsOnHost:true});
 const run=(admitted:boolean)=>runTestFilePooledV1([route(first),route(second)],{language:"en"},{environment,rules,tables:new Map(),notice:line=>{notices.push(line);},emit:text=>{emitted.push(text);},program:"unused",child:child(admitted),timings:{queueMs:60_000,graceMs:30,tickMs:5}});
 expect(await run(false),"no test reported: the caller runs the files itself").toBeUndefined();
 expect(notices.some(line=>line.includes("ended before it ran any test")&&line.includes(first))).toBe(true);
 const admittedRun=await run(true);
 expect(admittedRun?.files.map(row=>row.status)).toEqual(["not-run","not-run"]);
});

test("real children of the installed repo: two files of the live checkout both run and pass through the pool, in the working directory of this very run",async()=>{
 const {readyRepoBinaryV1}=await import("../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts"),{homedir}=await import("node:os");
 const program=readyRepoBinaryV1(homedir(),process.env);
 if(program===undefined)return;
 const here=join(import.meta.dir,"..").slice(checkout.length+1).split("\\").join("/"),files=[here+"/📍️roots/🟦️.ts",here+"/⏱️running-budget/🟦️.ts"],lines:string[]=[],notices:string[]=[];
 const environment={...process.env,SEMIO_LANGUAGE:"en",[rules.pool.variables.jobs]:"2"};
 const code=await runTestFileCliV1(checkout,["--json",...files],environment,line=>{lines.push(line);},{notice:line=>{notices.push(line);},pool:{program,emit:()=>{}}});
 const result=JSON.parse(lines.join("\n")) as {status:string;files:TestFileRowV1[]};
 expect(notices.some(line=>line.includes("running 2 files with up to 2 at a time")),"the pool ran, it did not fall back").toBe(true);
 expect(result.files.map(row=>[row.file,row.status])).toEqual(files.map(file=>[file,"passed"]));
 expect(code).toBe(0);
},180_000);

test("the child runs stand where this process stands: its working directory and the snapshot its receipt names win over the localized environment of the command, which names the live checkout while the process stands in its snapshot lane",async()=>{
 const {runTestFilePooledV1}=await import("../../🧵️pool/🏃️run/🟦️.ts"),seen:{cwd:string;environment:NodeJS.ProcessEnv}[]=[],base=mkdtempSync(join(tmpdir(),"semio-pool-lane-")),lane=join(base,"repo"),live=join(base,"live"),receipt=join(base,"repo.receipt.json");
 mkdirSync(lane);mkdirSync(live);
 writeFileSync(receipt,JSON.stringify({version:1,digest:"sha256:"+"0".repeat(64),liveRoot:live,snapshotRoot:lane,mode:"root"}));
 try{
  const route=(file:string)=>({file,mode:"plain" as const,runner:"bun" as never,environment:"host" as never,table:null,suite:"plain",owner:"x",typecheck:"none" as const,budgetMs:60_000,python:false,launcher:null,runsOnHost:true});
  const child=(input:{cwd:string;environment:NodeJS.ProcessEnv})=>{seen.push({cwd:input.cwd,environment:input.environment});return {ports:{run:async(job:TestFilePoolJobV1)=>passed(job.file),admitted:()=>true} as never,dispose:()=>{}};};
  const run=(own:NodeJS.ProcessEnv)=>runTestFilePooledV1([route("a.ts"),route("b.ts")],{language:"en"},{environment:{SEMIO_WORKSPACE_ROOT:live,REPO_ROOT:live,KEEP:"1",[rules.pool.variables.jobs]:"2"},own,cwd:lane,rules,tables:new Map(),notice:()=>{},emit:()=>{},program:"unused",child:child as never});
  expect((await run({SEMIO_WORKSPACE_ROOT:live,REPO_ROOT:lane,SEMIO_SOURCE_SNAPSHOT_RECEIPT:receipt}))?.files.map(row=>row.status)).toEqual(["passed","passed"]);
  expect(seen[0]).toMatchObject({cwd:lane,environment:{SEMIO_WORKSPACE_ROOT:lane,REPO_ROOT:lane,KEEP:"1"}});
  await run({SEMIO_WORKSPACE_ROOT:live,REPO_ROOT:live});
  expect(seen[1]).toMatchObject({environment:{SEMIO_WORKSPACE_ROOT:live,REPO_ROOT:live}});
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the outer command preserves an unverified managed-tool result and exits incomplete",async()=>{
 const here=join(import.meta.dir,"..").slice(checkout.length+1).split("\\").join("/");
 const files=verification.rows.map(row=>here+"/"+row.file),lines:string[]=[],notices:string[]=[];
 const child=()=>({ports:{run:async(job:TestFilePoolJobV1)=>{
  const row=verification.rows[job.index]!;
  const verdict:TestFileRowV1={file:job.file,mode:"plain",table:null,suite:"plain",status:row.status as TestFileRowV1["status"],seconds:0,...row.tool?{error:`managed tool ${row.tool}`,unverified:[{kind:"managed",id:row.tool}]}:{}};
  return {rows:[verdict],output:"",exit:row.tool?3:0};
 },admitted:()=>true},dispose:()=>{}});
 const environment={...process.env,SEMIO_LANGUAGE:"en",[rules.pool.variables.jobs]:"2"};
 const code=await runTestFileCliV1(checkout,["--json",...files],environment,line=>{lines.push(line);},{notice:line=>{notices.push(line);},pool:{program:"unused",child,emit:()=>{}}});
 const result=JSON.parse(lines.join("\n"));
 using sql=new Database(":memory:");
 const oracle=sql.query("select case when sum(value ->> 'status' = 'failed') > 0 then 'failed' when sum(json_type(value,'$.tool')='text') > 0 then 'incomplete' else 'passed' end status from json_each(?1)").get(JSON.stringify(verification.rows));
 expect(oracle).toEqual({status:verification.status});
 expect(result.status).toBe(verification.status);
 expect(result.files[0]).toMatchObject({status:"skipped",unverified:[{kind:"managed",id:"rust"}]});
 expect(code).toBe(verification.exit);
 expect(notices.find(line=>line.includes(files[0]!)&&line.includes("/2 "))).toContain(": incomplete (");
 expect(notices.find(line=>line.includes(files[1]!)&&line.includes("/2 "))).toContain(": passed (");
});
