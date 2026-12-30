import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import type {offloadCheckoutTestV1} from "../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import {testFileArgumentsV1,renderTestFileResultV1,validateTestFileDocumentV1,type TestFilePolicyV1,type TestFileResultV1,type TestFileRouteV1} from "../../🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";
import {runTestFileRoutesV1} from "../../🏃️run/🟦️.ts";
import {createTestFileRemoteV1,type TestFileRemoteV1} from "../../🌐️remote/🟦️.ts";

const root=(()=>{for(const start of [dirname(fileURLToPath(import.meta.url)),process.cwd()]){let directory=start;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);if(existsSync(join(directory,"MODULE.bazel")))return directory;}throw Error("checkout root not found");})();
type Offload=typeof offloadCheckoutTestV1;
const sharedMemo=mkdtempSync(join(tmpdir(),"semio-h44-"));
afterAll(()=>{rmSync(sharedMemo,{recursive:true,force:true});});
let memos=0;
const freshMemo=():string=>join(sharedMemo,"fresh-"+memos++);

const passed=(file:string,suite="plain"):TestFileResultV1=>({version:1,status:"passed",seconds:0.2,bail:false,counts:{passed:1,failed:0,skipped:0,notRun:0},files:[{file,mode:"plain",table:null,suite,status:"passed",seconds:0.2,pass:3,fail:0}]});
const failed=(file:string):TestFileResultV1=>({version:1,status:"failed",seconds:0.2,bail:false,counts:{passed:0,failed:1,skipped:0,notRun:0},files:[{file,mode:"plain",table:null,suite:"plain",status:"failed",seconds:0.2,pass:1,fail:2,error:"boom",tail:"1 fail"}]});
const route=(file:string,suite="plain",extra:Partial<TestFileRouteV1>={}):TestFileRouteV1=>({file,mode:"plain",runner:"bun-test",environment:"node",table:null,suite,owner:"test-file",typecheck:"none",budgetMs:60000,python:false,launcher:null,runsOnHost:true,...extra});
const input=(notices:string[]=[])=>({language:"en" as const,notice:(line:string)=>{notices.push(line);}});

test("the remote port does not exist while the mode keeps every file here",async()=>{
 expect(await createTestFileRemoteV1(root,{SEMIO_TEST_FILE_OFFLOAD:"never"})).toBeUndefined();
 expect(await createTestFileRemoteV1(root,{})).toBeTypeOf("function");
 expect(await createTestFileRemoteV1(root,{SEMIO_TEST_FILE_OFFLOAD:"always"})).toBeTypeOf("function");
});

test("a file leaves only when the host verdict is wait and a machine is idle; a calm host and an empty fleet keep it here and nothing is attempted",async()=>{
 const calls:string[]=[],offload=(async()=>{calls.push("offload");return{kind:"local",reason:"no-idle-machine",detail:"x"};}) as unknown as Offload;
 const remote=(await createTestFileRemoteV1(root,{},{memoRoot:freshMemo(),host:async()=>"admit",idle:async()=>5,offload}))!;
 expect(await remote("a.ts",1000,input())).toEqual({kind:"local",reason:"local-slot",detail:"",attempted:false});
 const crowded=(await createTestFileRemoteV1(root,{},{memoRoot:freshMemo(),host:async()=>"wait",idle:async()=>0,offload}))!;
 expect(await crowded("a.ts",1000,input())).toEqual({kind:"local",reason:"no-idle-machine",detail:"",attempted:false});
 expect(calls).toEqual([]);
});

test("a file the ban list keeps from workers is never offered, not even when offering is forced or its run is supervised; a file beside it is",async()=>{
 const kept="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts",offered:string[]=[];
 const offload=(async(request:{file:string})=>{offered.push(request.file);return{kind:"local",reason:"no-idle-machine",detail:""};}) as unknown as Offload;
 for(const extra of [{},{SEMIO_TEST_FILE_SUPERVISED:kept+": watched"}]){
  const remote=(await createTestFileRemoteV1(root,{SEMIO_TEST_FILE_OFFLOAD:"always",...extra},{memoRoot:freshMemo(),host:async()=>"wait",idle:async()=>5,offload}))!;
  expect(await remote(kept,1000,input())).toEqual({kind:"local",reason:"banned-on-workers",detail:"",attempted:false});
  expect(await remote("a.ts",1000,input())).toMatchObject({kind:"local",reason:"no-idle-machine",attempted:true});
 }
 expect(offered.filter(file=>file===kept)).toEqual([]);expect(offered.length).toBeGreaterThanOrEqual(2);
});

test("the host is asked once for a run of files, not once per file",async()=>{
 let asked=0;
 const remote=(await createTestFileRemoteV1(root,{},{memoRoot:freshMemo(),host:async()=>{asked++;return "admit";},idle:async()=>3}))!;
 for(const file of ["a.ts","b.ts","c.ts"])await remote(file,1000,input());
 expect(asked).toBe(1);
});

test("an offered file is handed over with its budget, mode and language, the result is attributed, and every fault returns the file with a reason",async()=>{
 const seen:Record<string,unknown>[]=[],notices:string[]=[];
 const answer=(outcome:unknown,stages:readonly string[]=[]):Offload=>(async(call:Parameters<Offload>[0])=>{seen.push({file:call.file,budgetSeconds:call.budgetSeconds,language:call.language,workspace:call.environment.SEMIO_WORKSPACE_ROOT});for(const stage of stages)call.onStage?.(stage as never);return outcome;}) as Offload;
 const port=async(offload:Offload,environment:Record<string,string>={})=>(await createTestFileRemoteV1(root,environment,{memoRoot:sharedMemo,host:async()=>"wait",idle:async()=>2,offload}))!;
 const ran=await (await port(answer({kind:"done",origin:"g1-m06",result:passed("a.ts"),exitCode:0,stderr:"worker output\n",seconds:1.5},["QUEUED","EXECUTING","UNKNOWN"])))("a.ts",90500,input(notices));
 expect(ran).toMatchObject({kind:"ran",origin:"g1-m06",seconds:1.5,output:"worker output\n"});
 expect(seen[0]).toEqual({file:"a.ts",budgetSeconds:91,language:"en",workspace:root});
 expect(notices).toHaveLength(2);
 expect(notices[0]).toContain("a.ts");
 const always=await (await port(answer({kind:"done",origin:"g1-m07",result:passed("a.ts"),exitCode:0,stderr:"",seconds:1}),{SEMIO_TEST_FILE_OFFLOAD:"always"}))("a.ts",1,input());
 expect(always.kind).toBe("ran");
 expect(seen[1]).toMatchObject({budgetSeconds:1});
 expect(await (await port(answer({kind:"local",reason:"cancelled",detail:""})))("a.ts",1000,input())).toEqual({kind:"cancelled"});
 expect(await (await port(answer({kind:"local",reason:"queue-timeout",detail:"waited"})))("a.ts",1000,input())).toEqual({kind:"local",reason:"queue-timeout",detail:"waited",attempted:true});
 expect(await (await port(answer({kind:"done",origin:"g1-m06",result:{status:"passed"},exitCode:0,stderr:"",seconds:1})))("a.ts",1000,input())).toMatchObject({kind:"local",reason:"remote-failed-local-redo",attempted:true});
 expect(await (await port(answer({kind:"done",origin:"g1-m06",result:passed("other.ts"),exitCode:0,stderr:"",seconds:1})))("a.ts",1000,input())).toMatchObject({kind:"local",reason:"remote-failed-local-redo",detail:expect.stringContaining("does not name")});
});

test("a run keeps the rows of the machine that ran the file, marks them with its origin, runs a file once however many suites own it, stops after the first failing file with bail, and ends when cancelled",async()=>{
 const asked:string[]=[],remote:TestFileRemoteV1=async file=>{asked.push(file);return file==="c.ts"?{kind:"cancelled"}:{kind:"ran",origin:"g1-m06",seconds:2.5,result:file==="b.ts"?failed(file):passed(file),output:"output of "+file+"\n"};};
 const notices:string[]=[],routes=[route("a.ts","one"),route("a.ts","two"),route("b.ts"),route("c.ts")],options={bail:true,json:false,language:"en" as const};
 await expect(runTestFileRoutesV1(root,routes,{...options,bail:false},{remote,notice:line=>{notices.push(line);},tables:new Map()})).rejects.toMatchObject({key:expect.stringContaining("run.cancelled")});
 expect(asked).toEqual(["a.ts","b.ts","c.ts"]);
 asked.length=0;
 const printed:string[]=[],write=process.stderr.write;
 process.stderr.write=((chunk:unknown)=>{printed.push(String(chunk));return true;}) as typeof process.stderr.write;
 let result;
 try{result=await runTestFileRoutesV1(root,[route("a.ts","one"),route("a.ts","two"),route("b.ts"),route("d.ts")],options,{remote,notice:line=>{notices.push(line);},tables:new Map()});}finally{process.stderr.write=write;}
 expect(printed.join("")).toBe("output of a.ts\noutput of b.ts\n");
 expect(asked).toEqual(["a.ts","b.ts"]);
 expect(result.files.map(row=>[row.file,row.status,row.ranOn])).toEqual([["a.ts","passed","g1-m06"],["b.ts","failed","g1-m06"],["d.ts","not-run",undefined]]);
 expect(result.status).toBe("failed");
 expect(validateTestFileDocumentV1("Result",result)).toEqual([]);
 expect(notices.some(line=>line.includes("a.ts ran on g1-m06 (2.5 s)"))).toBe(true);
 const text=renderTestFileResultV1(result,"en"),german=renderTestFileResultV1(result,"de");
 expect(text).toContain("passed  a.ts (plain, 0.2 s, 3 pass, 0 fail, ran on g1-m06)");
 expect(text).toContain("FAILED  b.ts");
 expect(german).toContain("lief auf g1-m06");
 expect(text).not.toContain("d.ts (plain, 0 s, ran on");
});

test("the command line wires the port in: a file the other machine ran is printed and counted without a local run, and the mode never leaves the old behaviour",async()=>{
 const own="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts";
 const lines:string[]=[],remote:TestFileRemoteV1=async file=>({kind:"ran",origin:"g1-m11",seconds:3,output:"",result:{...passed(file,"build-test-file"),files:[{...passed(file).files[0]!,mode:"suite",table:"build",suite:"build-test-file"}]}});
 const code=await runTestFileCliV1(root,["--json",own],{...process.env,SEMIO_LANGUAGE:"en"},line=>{lines.push(line);},{notice:()=>{},run:{remote}});
 expect(code).toBe(0);
 const document=JSON.parse(lines.join("\n")) as TestFileResultV1;
 expect(document.files).toHaveLength(1);
 expect(document.files[0]).toMatchObject({file:own,status:"passed",ranOn:"g1-m11"});
 expect(validateTestFileDocumentV1("Result",document)).toEqual([]);
 const plan:string[]=[];
 expect(await runTestFileCliV1(root,["--dry-run","--json",own],{...process.env,SEMIO_TEST_FILE_OFFLOAD:"never"},line=>{plan.push(line);},{notice:()=>{}})).toBe(0);
 expect(JSON.parse(plan.join("\n")).files[0].file).toBe(own);
 const failing:TestFileRemoteV1=async file=>({kind:"ran",origin:"g1-m11",seconds:1,output:"",result:failed(file)});
 const bad:string[]=[];
 expect(await runTestFileCliV1(root,[own],{...process.env,SEMIO_LANGUAGE:"de"},line=>{bad.push(line);},{notice:()=>{},run:{remote:failing}})).toBe(1);
 expect(bad.join("\n")).toContain("FEHLGESCHLAGEN");
 expect(bad.join("\n")).toContain("lief auf g1-m11");
});

test("H44: a saturated host offers the file even while its memory verdict is admit, a host that is neither saturated nor under pressure keeps it, and the measured durations are recorded for the next verdict",async()=>{
 const memoRoot=mkdtempSync(join(tmpdir(),"semio-h44-")),calls:string[]=[],offload=(async()=>{calls.push("offload");return{kind:"done",origin:"g1-m06",result:passed("a.ts"),exitCode:0,stderr:"",streamed:false,seconds:4.2};}) as unknown as Offload;
 try{
  const calm=(await createTestFileRemoteV1(root,{},{memoRoot,host:async()=>"admit",load:async()=>"keep",idle:async()=>3,offload}))!;
  expect(await calm("a.ts",1000,input())).toEqual({kind:"local",reason:"local-slot",detail:"",attempted:false});
  const saturated=(await createTestFileRemoteV1(root,{},{memoRoot,host:async()=>"admit",load:async file=>file==="a.ts"?"offload":"keep",idle:async()=>3,offload}))!;
  expect(await saturated("a.ts",1000,input())).toMatchObject({kind:"ran",origin:"g1-m06"});
  expect(await saturated("b.ts",1000,input())).toMatchObject({kind:"local",reason:"local-slot"});
  expect(calls).toEqual(["offload"]);
  const {readCheckoutTestMeasuresV1}=await import("../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🚦️gate/🟦️.ts");
  expect(readCheckoutTestMeasuresV1(memoRoot).files["a.ts"]?.remote?.seconds).toBe(4.2);
  await saturated.measure!("a.ts",31.4);
  expect(readCheckoutTestMeasuresV1(memoRoot).files["a.ts"]).toMatchObject({local:{seconds:31.4},remote:{seconds:4.2}});
  expect(saturated.parallel).toBeGreaterThan(1);
 }finally{rmSync(memoRoot,{recursive:true,force:true});}
});

test("H44: the live output of a remote file is prefixed with its position and machine, complete lines at a time, and the rest of the output is prefixed the same way",async()=>{
 const memoRoot=mkdtempSync(join(tmpdir(),"semio-h44-")),lines:string[]=[];
 const offload=(async(call:Parameters<Offload>[0])=>{call.onOutput?.("first\nsec","g1-m06");call.onOutput?.("ond\nthi","g1-m06");return{kind:"done",origin:"g1-m06",result:passed("a.ts"),exitCode:0,stderr:"rd\nfourth",streamed:true,seconds:1};}) as unknown as Offload;
 try{
  const remote=(await createTestFileRemoteV1(root,{},{memoRoot,host:async()=>"wait",idle:async()=>1,offload}))!;
  const outcome=await remote("a.ts",1000,{...input(),output:text=>{lines.push(text);},tag:"2/3 "});
  expect(lines).toEqual(["[2/3 g1-m06] first\n","[2/3 g1-m06] second\n"]);
  expect(outcome).toMatchObject({kind:"ran",output:"[2/3 g1-m06] third\n[2/3 g1-m06] fourth\n"});
  const quiet=(await createTestFileRemoteV1(root,{},{memoRoot,host:async()=>"wait",idle:async()=>1,offload:(async()=>({kind:"done",origin:"g1-m06",result:passed("a.ts"),exitCode:0,stderr:"whole output\n",streamed:false,seconds:1})) as unknown as Offload}))!;
  expect(await quiet("a.ts",1000,input())).toMatchObject({kind:"ran",output:"whole output\n"});
 }finally{rmSync(memoRoot,{recursive:true,force:true});}
});

test("H44: several files of one run go out in parallel up to the width of the port, rows come back in the order of the routes, a width of one or bail keeps them one after the other, and live output reaches stderr as it arrives",async()=>{
 const run=async(parallel:number|undefined,bail=false)=>{
  let active=0,peak=0;
  const asked:string[]=[],finished:string[]=[],remote:TestFileRemoteV1=Object.assign(async(file:string,_budget:number,call:Parameters<TestFileRemoteV1>[2])=>{
   asked.push(file);active++;peak=Math.max(peak,active);
   call.output?.(`[${call.tag}g1-m0${file.charCodeAt(0)-96}] live ${file}\n`);
   await new Promise<void>(done=>setImmediate(done));
   if(file==="a.ts")await new Promise<void>(done=>setImmediate(done));
   active--;finished.push(file);
   return{kind:"ran",origin:"g1-m0"+(file.charCodeAt(0)-96),seconds:0.1,result:passed(file),output:"tail of "+file+"\n"} as const;
  },parallel===undefined?{}:{parallel});
  const printed:string[]=[],write=process.stderr.write;
  process.stderr.write=((chunk:unknown)=>{printed.push(String(chunk));return true;}) as typeof process.stderr.write;
  let result;
  try{result=await runTestFileRoutesV1(root,[route("a.ts"),route("b.ts"),route("c.ts")],{bail,json:false,language:"en"},{remote,notice:()=>{},tables:new Map()});}finally{process.stderr.write=write;}
  return{result,peak,printed:printed.join(""),asked,finished};
 };
 const wide=await run(3);
 expect(wide.peak).toBe(3);
 expect(wide.result.files.map(row=>[row.file,row.status,row.ranOn])).toEqual([["a.ts","passed","g1-m01"],["b.ts","passed","g1-m02"],["c.ts","passed","g1-m03"]]);
 expect(wide.printed).toContain("[1/3 g1-m01] live a.ts\n");
 expect(wide.printed).toContain("[3/3 g1-m03] live c.ts\n");
 expect(wide.printed.endsWith("tail of c.ts\n")).toBe(true);
 expect(wide.printed.indexOf("tail of a.ts")).toBeLessThan(wide.printed.indexOf("tail of b.ts"));
 expect(wide.finished).toEqual(["b.ts","c.ts","a.ts"]);
 const narrow=await run(2);
 expect(narrow.peak).toBe(2);
 expect(narrow.result.files.map(row=>row.file)).toEqual(["a.ts","b.ts","c.ts"]);
 for(const [name,outcome] of [["no width",await run(undefined)],["width one",await run(1)],["bail",await run(3,true)]] as const){
  expect(outcome.peak,name).toBe(1);
  expect(outcome.asked,name).toEqual(["a.ts","b.ts","c.ts"]);
  expect(outcome.result.files.map(row=>row.file),name).toEqual(["a.ts","b.ts","c.ts"]);
 }
 const same=await run(3),again=await run(2);
 expect(JSON.stringify(same.result.files.map(row=>[row.file,row.status,row.pass,row.fail,row.ranOn])),"the aggregate is deterministic whatever the width").toBe(JSON.stringify(again.result.files.map(row=>[row.file,row.status,row.pass,row.fail,row.ranOn])));
});

test("H44: a file that runs on no host here is never offered in a parallel run",async()=>{
 const asked:string[]=[],remote:TestFileRemoteV1=Object.assign(async(file:string)=>{asked.push(file);return{kind:"ran",origin:"g1-m06",seconds:0.1,result:passed(file),output:""} as const;},{parallel:3}),notices:string[]=[];
 const result=await runTestFileRoutesV1(root,[route("a.ts"),route("b.ts",undefined,{runsOnHost:false}),route("c.ts")],{bail:false,json:false,language:"en"},{remote,notice:line=>{notices.push(line);},tables:new Map()});
 expect(result.files.map(row=>[row.file,row.status])).toEqual([["a.ts","passed"],["b.ts","skipped"],["c.ts","passed"]]);
 expect([...asked].sort()).toEqual(["a.ts","c.ts"]);
 expect(notices.filter(line=>line.includes("a.ts ran on")||line.includes("c.ts ran on"))).toHaveLength(2);
});

test("H44: a remote row that failed on an envelope deadline refusal is no verdict: the file runs here, a real failure stays a verdict",async()=>{
 const refusing:TestFileResultV1={...failed("a.ts"),files:[{...failed("a.ts").files[0]!,error:"Original Script deadline refused"}]};
 const port=async(result:TestFileResultV1)=>(await createTestFileRemoteV1(root,{},{memoRoot:sharedMemo,host:async()=>"wait",idle:async()=>1,offload:(async()=>({kind:"done",origin:"g1-m13",result,exitCode:1,stderr:"",streamed:false,seconds:1})) as unknown as Offload}))!;
 expect(await (await port(refusing))("a.ts",1000,input())).toMatchObject({kind:"local",reason:"remote-failed-local-redo",detail:expect.stringContaining("deadline refused")});
 expect(await (await port(failed("a.ts")))("a.ts",1000,input())).toMatchObject({kind:"ran",origin:"g1-m13"});
});

test("H159: a file with declared needs sends them with its request, a fleet without them is the typed reason no-capable-worker (attempted), and a file without needs sends none",async()=>{
 const declared=policy.needs.files.find(row=>row.managed?.length===1&&row.managed[0]==="cargo-nextest")!,seen:unknown[]=[],offload=(async(call:Parameters<Offload>[0])=>{seen.push(call.needs);return call.file===declared.file?{kind:"unmet",origin:"g1-m06",unmet:[{kind:"managed",id:"cargo-nextest"}],detail:"nobody has it"}:{kind:"local",reason:"no-idle-machine",detail:""};}) as unknown as Offload;
 const remote=(await createTestFileRemoteV1(root,{},{host:async()=>"wait",idle:async()=>3,offload,memoRoot:sharedMemo}))!;
 expect(await remote(declared.file,1000,input())).toEqual({kind:"local",reason:"no-capable-worker",detail:"nobody has it",attempted:true});
 expect(await remote("plain.ts",1000,input())).toMatchObject({kind:"local",reason:"no-idle-machine"});
 expect(seen).toEqual([{managed:["cargo-nextest"]},undefined]);
});

test("H159: a file whose declared needs no machine meets is not verified: nothing runs, the row is skipped with the typed unmet needs, and the notice and the error name them in the language asked for",async()=>{
 const rules={...policy,needs:{...policy.needs,files:[{file:"n.ts",managed:["cargo-nextest"],system:["sw_vers"]}]}} as unknown as TestFilePolicyV1,notices:string[]=[],provisions:string[]=[];
 const remote:TestFileRemoteV1=async()=>({kind:"local",reason:"no-capable-worker",detail:"nobody has it",attempted:true});
 const needs={platform:"darwin" as const,present:async()=>[],provision:async(ids:readonly string[])=>{provisions.push(ids.join(","));},system:async()=>false,condition:async()=>false};
 const result=await runTestFileRoutesV1(root,[route("n.ts")],{bail:false,json:false,language:"de"},{policy:rules,remote,needs,notice:line=>{notices.push(line);},tables:new Map()});
 expect(result.files).toEqual([{file:"n.ts",mode:"plain",table:null,suite:"plain",status:"skipped",seconds:0,error:"Systemwerkzeug sw_vers, verwaltetes Werkzeug cargo-nextest",unverified:[{kind:"system",id:"sw_vers"},{kind:"managed",id:"cargo-nextest"}]}]);
 expect(notices.some(line=>line.includes("n.ts ist nicht verifiziert: keine Maschine hat Systemwerkzeug sw_vers")),notices.join("\n")).toBe(true);
 expect(provisions,"the managed tool was provisioned once before it was declared unmet; the system tool never").toEqual(["cargo-nextest"]);
 expect(validateTestFileDocumentV1("Result",result)).toEqual([]);
 expect(renderTestFileResultV1(result,"en")).toContain("NOT VERIFIED (no capable worker)  n.ts (plain): system tool sw_vers, managed tool cargo-nextest");
 const again=await runTestFileRoutesV1(root,[route("n.ts","one"),route("n.ts","two")],{bail:false,json:false,language:"en"},{policy:rules,remote,needs,notice:()=>{},tables:new Map()});
 expect(again.files.map(row=>row.status)).toEqual(["skipped","skipped"]);
 expect(provisions,"one check per file per run").toEqual(["cargo-nextest","cargo-nextest"]);
});

test("cargo test-file funding extends the compiler route and keeps other test ceilings",async()=>{
 const {fundTestFileRouteV1}=await import("../../🏃️run/🟦️.ts");
 const {default:corpus}=await import("./🔣️native-budgets.json",{with:{type:"json"}});
 const {Database}=await import("bun:sqlite");
 const oracle=new Database(":memory:");
 try{
  for(const row of corpus){
   const expected=oracle.query("SELECT min(? * ?, ?) AS funded, ? * ? AS needed").get(row.budgetMs,row.stretch,row.ceilingMs,row.budgetMs,row.stretch) as {funded:number;needed:number};
   expect(expected.funded).toBe(row.fundedMs);
   expect(fundTestFileRouteV1(row.mode as TestFileRouteV1["mode"],row.budgetMs,policy,row.stretch)).toEqual({milliseconds:expected.funded,neededMilliseconds:expected.needed,clamped:expected.needed>expected.funded});
  }
 }finally{oracle.close();}
});

test("cargo test-file funding offers preparation, test execution and running slack",async()=>{
 const cargo=route("native.rs","cargo:fixture",{mode:"cargo",runner:"cargo-test",environment:"native",budgetMs:3_600_000});
 const rules={...policy,native:{...policy.native,cargo:{...policy.native.cargo,maximumFundedMs:cargo.budgetMs}}};
 const calls:number[]=[];
 const remote:TestFileRemoteV1=async(file,budget)=>{calls.push(budget);return{kind:"ran",origin:"g1-test",seconds:1,result:passed(file,cargo.suite),output:""};};
 const result=await runTestFileRoutesV1(root,[cargo],{bail:false,json:true,language:"en"},{remote,policy:rules,notice:()=>{},tables:new Map()});
 expect(calls).toEqual([rules.native.cargo.maximumFundedMs+cargo.budgetMs+rules.elapsedSlackMs]);
 expect(result.status).toBe("passed");
});

import Ajv from "ajv";
import {Database} from "bun:sqlite";
import remoteOnlyCases from "./📡️remote-only.json" with {type:"json"};
test("remote-only never enters local execution on no worker, capacity or lost response",async()=>{expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:1}},additionalProperties:false},remoteOnlyCases)).toBe(true);const db=new Database(":memory:");try{db.exec("create table cases(id text,failed integer)");for(const item of remoteOnlyCases.cases){db.query("insert into cases values(?,?)").run(item.id,Number(item.failed));let local=0;const remote:TestFileRemoteV1=async file=>{if(item.kind==="throw")throw Error(item.reason);if(item.kind==="ran"){const base=passed(file,"one");return{kind:"ran",origin:"worker",seconds:1,result:{...base,counts:{...base.counts,passed:2},files:[base.files[0]!,{...base.files[0]!,suite:"two"}]},output:""};}return{kind:"local",reason:item.reason,detail:"",attempted:item.attempted};};const result=await runTestFileRoutesV1(root,[route("a.ts","one"),route("a.ts","two")],{bail:false,json:true,language:"en",remoteOnly:true},{remote,notice:()=>{},tables:new Map(),ensureWarden:()=>{local++;},capacity:async()=>{local++;throw Error("local capacity must not run");}});expect(local,item.id).toBe(0);expect(result.status,item.id).toBe((db.query("select failed from cases where id=?").get(item.id) as {failed:number}).failed?"failed":"passed");expect(validateTestFileDocumentV1("Result",result),item.id).toEqual([]);if(item.failed)expect(result.files[0]?.error).toContain(item.kind==="throw"?"lost response":item.reason);}}finally{db.close();}});

test("remote-only requires every selected remote receipt to be verified",async()=>{
 const fixture=await import("./📋️remote-receipts.json",{with:{type:"json"}}),db=new Database(":memory:");
 try{db.exec("create table cases(id text primary key, expected text)");for(const item of fixture.default.cases){db.query("insert into cases values (?, ?)").run(item.id,item.expected);const base=passed("a.ts","one"),first={...base.files[0]!,status:item.status as "passed"|"skipped"|"not-run",...(item.status==="not-run"?{notRun:"capacity" as const}:{}),...(item.unverified?{unverified:[{kind:"managed" as const,id:"rust"}],error:"unverified managed rust"}:{})},second={...base.files[0]!,suite:"two"};const result:TestFileResultV1={...base,files:item.missing?[first]:[first,second]};const remote:TestFileRemoteV1=async()=>({kind:"ran",origin:"worker",seconds:1,result,output:""});let local=0;const actual=await runTestFileRoutesV1(root,[route("a.ts","one"),route("a.ts","two")],{bail:false,json:true,language:"en",remoteOnly:item.remoteOnly},{remote,notice:()=>{},tables:new Map(),ensureWarden:()=>{local++}});expect(local,item.id).toBe(0);expect<string>(actual.status,item.id).toBe((db.query<{expected:string},[string]>("select expected from cases where id=?").get(item.id))!.expected);expect(validateTestFileDocumentV1("Result",actual),item.id).toEqual([]);}}finally{db.close();}
});

test("remote-only is an explicit closed test-file option",()=>{expect(testFileArgumentsV1(["--remote-only","--","a.rs"]).remoteOnly).toBe(true);expect(testFileArgumentsV1(["a.rs"]).remoteOnly).toBeUndefined();expect(()=>testFileArgumentsV1(["--remote-only=maybe","a.rs"])).toThrow();});

test("remote-only CLI returns a structured refusal without local capacity",async()=>{const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts",lines:string[]=[];let local=0;const remote:TestFileRemoteV1=async()=>({kind:"local",reason:"no-idle-machine",detail:"",attempted:false});const code=await runTestFileCliV1(root,["--remote-only","--json",file],{...process.env,SEMIO_LANGUAGE:"en"},line=>lines.push(line),{notice:()=>{},run:{remote,ensureWarden:()=>{local++;},capacity:async()=>{local++;throw Error("local capacity must not run");}}});expect(code).toBe(1);expect(local).toBe(0);const result=JSON.parse(lines.join("\n")) as TestFileResultV1;expect(validateTestFileDocumentV1("Result",result)).toEqual([]);expect(result.files[0]?.status).toBe("failed");expect(result.files[0]?.error).toContain("no-idle-machine");});

test("remote-only CLI exits failed for a skipped remote worker receipt",async()=>{
 const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts",lines:string[]=[];
 const remote:TestFileRemoteV1=async name=>{const base=passed(name);return{kind:"ran",origin:"worker",seconds:1,result:{...base,counts:{passed:0,failed:0,skipped:1,notRun:0},files:[{...base.files[0]!,status:"skipped",error:"unverified managed rust",unverified:[{kind:"managed",id:"rust"}]}]},output:""}};
 const code=await runTestFileCliV1(root,["--remote-only","--json",file],{...process.env,SEMIO_LANGUAGE:"en"},line=>lines.push(line),{notice:()=>{},run:{remote}});const result=JSON.parse(lines.join("\n")) as TestFileResultV1;
 expect(code).toBe(1);expect(result.status).toBe("failed");expect(result.files.some(row=>row.status==="failed"&&row.ranOn==="worker"&&row.error?.includes("unverified managed rust"))).toBe(true);expect(validateTestFileDocumentV1("Result",result)).toEqual([]);
});

test("remote-only fails closed without a remote port or eligible route",async()=>{let local=0;for(const selected of [route("a.ts"),route("b.ts",undefined,{runsOnHost:false})]){const result=await runTestFileRoutesV1(root,[selected],{bail:false,json:true,language:"en",remoteOnly:true},{notice:()=>{},tables:new Map(),ensureWarden:()=>{local++;}});expect(result.status).toBe("failed");expect(result.files[0]?.error).toContain(selected.runsOnHost?"remote-port-unavailable":"route-not-runnable");expect(validateTestFileDocumentV1("Result",result)).toEqual([]);}expect(local).toBe(0);});

test("remote-only parallel offers never fall through on lost or refused workers",async()=>{let local=0;const remote:TestFileRemoteV1=Object.assign(async(file:string)=>{if(file==="b.ts")throw Error("transport lost");return {kind:"local",reason:"no-idle-machine",detail:"",attempted:false} as const;},{parallel:3});const result=await runTestFileRoutesV1(root,[route("a.ts"),route("b.ts"),route("c.ts")],{bail:false,json:true,language:"en",remoteOnly:true},{remote,notice:()=>{},tables:new Map(),ensureWarden:()=>{local++;},capacity:async()=>{local++;throw Error("local capacity must not run");}});expect(local).toBe(0);expect(result.status).toBe("failed");expect(result.files.map(row=>row.status)).toEqual(["failed","failed","failed"]);expect(result.files.find(row=>row.file==="b.ts")?.error).toContain("transport lost");expect(validateTestFileDocumentV1("Result",result)).toEqual([]);});

test("forced remote offer is attempted even when the local host admits work",async()=>{let calls=0;const offload=(async()=>{calls++;return{kind:"local",reason:"no-idle-machine",detail:""};}) as unknown as Offload;const remote=(await createTestFileRemoteV1(root,{SEMIO_TEST_FILE_OFFLOAD:"always"},{memoRoot:freshMemo(),host:async()=>"admit",idle:async()=>1,offload}))!;expect(await remote("a.ts",1000,input())).toMatchObject({kind:"local",attempted:true});expect(calls).toBe(1);});

test("remote-only never provisions local declared tools after worker refusal",async()=>{const rules={...policy,needs:{...policy.needs,files:[{file:"n.ts",managed:["cargo-nextest"],system:["sw_vers"]}]}} as unknown as TestFilePolicyV1;let calls=0;const needs={platform:"darwin" as const,present:async()=>{calls++;return[];},provision:async()=>{calls++;},system:async()=>{calls++;return false;},condition:async()=>{calls++;return false;}};const remote:TestFileRemoteV1=async()=>({kind:"local",reason:"no-capable-worker",detail:"",attempted:true});const result=await runTestFileRoutesV1(root,[route("n.ts")],{bail:false,json:true,language:"en",remoteOnly:true},{policy:rules,remote,needs,notice:()=>{},tables:new Map()});expect(result.status).toBe("failed");expect(calls).toBe(0);});


test("a file never waits for fleet placement longer than the declared bound: progress lines name the typed reason, then it runs here with queue-timeout",async()=>{
 const notices:string[]=[];let aborted=false;
 const offload=((request:{signal:AbortSignal})=>new Promise(resolve=>{request.signal.addEventListener("abort",()=>{aborted=true;resolve({kind:"local",reason:"cancelled",detail:""});});})) as unknown as Offload;
 const remote=(await createTestFileRemoteV1(root,{SEMIO_TEST_FILE_OFFLOAD:"always"},{host:async()=>"wait",idle:async()=>2,offload,memoRoot:mkdtempSync(join(tmpdir(),"semio-place-")),placementMilliseconds:300,reportMilliseconds:100}))!;
 const began=Date.now(),outcome=await remote("a.ts",1000,input(notices));
 expect(Date.now()-began).toBeLessThan(5000);
 expect(aborted).toBe(true);
 expect(outcome).toEqual({kind:"local",reason:"queue-timeout",detail:"",attempted:true});
 expect(notices.some(line=>line.includes("fleet-placement"))).toBe(true);
 expect(notices.some(line=>line.includes("queue-timeout"))).toBe(true);
});

test("a file that reached a machine is not cut off by the placement bound",async()=>{
 const notices:string[]=[];
 const offload=(async(request:{onStage?:(stage:string)=>void})=>{request.onStage?.("EXECUTING");await new Promise(done=>setTimeout(done,500));return{kind:"local",reason:"no-idle-machine",detail:"x"};}) as unknown as Offload;
 const remote=(await createTestFileRemoteV1(root,{SEMIO_TEST_FILE_OFFLOAD:"always"},{host:async()=>"wait",idle:async()=>2,offload,memoRoot:mkdtempSync(join(tmpdir(),"semio-place-")),placementMilliseconds:200,reportMilliseconds:100}))!;
 const outcome=await remote("a.ts",1000,input(notices));
 expect(outcome).toMatchObject({kind:"local",reason:"no-idle-machine"});
 expect(notices.some(line=>line.includes("queue-timeout"))).toBe(false);
});
