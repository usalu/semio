import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {resolve,dirname,join} from "node:path";
import {existsSync,mkdtempSync,readFileSync,rmSync,mkdirSync} from "node:fs";
import {fileURLToPath} from "node:url";
import cases from "./managed-needs-deadline.json" with {type:"json"};
import schema from "./managed-needs-deadline.schema.json" with {type:"json"};
const base=resolve(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file");
test("managed needs outcomes satisfy the independent schema and SQLite classification",()=>{
 expect(new Ajv({strict:false}).compile(schema)(cases)).toBe(true);
 const db=new Database(":memory:");
 try{
  const query=db.query("SELECT CASE ? WHEN 'present' THEN 'verified' WHEN 'missing' THEN 'provision' WHEN 'cancelled' THEN 'cancelled' ELSE 'unverified' END AS outcome, CASE ? WHEN 'missing' THEN 1 ELSE 0 END AS provision");
  for(const row of cases.cases){const actual=query.get(row.verification,row.verification) as {outcome:string;provision:number};expect(actual.outcome).toBe(row.expected);expect(Boolean(actual.provision)).toBe(row.provision);}
 }finally{db.close();}
});
test("the managed preparation deadline bounds a stuck verifier",async()=>{
 const {runTestFileRoutesV1}=await import(resolve(base,"🏃️run/🟦️.ts"));
 const policy=structuredClone((await import(resolve(base,"🔣️.json"))).default);
 policy.managedPreparationMs=cases.syntheticRouteBudgetMs;
 const file=policy.needs.files[0].file;policy.needs.files=[{file,managed:["go"]}];
 const controller=new AbortController();let started!:()=>void,provisioned=false;
 const ready=new Promise<void>(resolve=>{started=resolve;});
 const needs={platform:process.platform,present:async(_ids:readonly string[],signal:AbortSignal)=>new Promise<readonly string[]>((_resolve,reject)=>{started();signal.addEventListener("abort",()=>reject(signal.reason),{once:true});}),provision:async()=>{provisioned=true;},system:async()=>true,condition:async()=>true};
 const route={file,mode:"go",table:null,suite:"go-test",runsOnHost:true,budgetMs:cases.syntheticRouteBudgetMs,runner:"go-test"};
 const run=runTestFileRoutesV1(process.cwd(),[route] as never,{bail:false,json:true,language:"en"},{policy:policy as never,tables:new Map(),needs:needs as never,capacitySignal:controller.signal,notice:()=>{}});
 try{
  await Promise.race([ready,Bun.sleep(2000).then(()=>{throw Error("verification did not start");})]);
  const observed=await Promise.race([run.then(result=>result,()=>"rejected"),Bun.sleep(cases.observeMs).then(()=>"still waiting")]);
  expect(provisioned).toBe(false);expect(observed).not.toBe("still waiting");expect(observed).toMatchObject({status:"incomplete",files:[{status:"skipped",unverified:[{kind:"managed",id:"go"}]}]});
 }finally{controller.abort(Error("fixture cleanup"));await run.catch(()=>{});}
});


test.skipIf(process.platform==="win32")("the real owned verifier distinguishes exits, provisions a missing tool, and stops a hanging child",async()=>{
 const {ensureTestFileNeedsV1,machineTestFileNeedsPortsV1}=await import(resolve(base,"🧰️needs/🟦️.ts"));
 const policy=(await import(resolve(base,"🔣️.json"))).default;
 const ticket=dirname(fileURLToPath(import.meta.url)),generated=join(ticket,"🗑️generated");mkdirSync(generated,{recursive:true});
 const directory=mkdtempSync(join(generated,"managed-needs-")),tool=join(ticket,"managed-needs-tool.mjs");
 try{
  for(const mode of ["present","missing","unusable","stall"]){
   const trace=join(directory,mode),events:any[]=[],rules={...policy,managedPreparationMs:mode==="stall"?1000:5000};
   const machine=machineTestFileNeedsPortsV1({root:directory,repo:tool,environment:{...process.env,MANAGED_FIXTURE_MODE:mode,MANAGED_FIXTURE_TRACE:trace}});
   const result=await ensureTestFileNeedsV1({file:"fixture",managed:["rust"]},{...machine,room:()=>undefined},new AbortController().signal,rules as never,{report:event=>events.push(event)});
   const lines=readFileSync(trace,"utf8").trim().split("\n");
   if(mode==="present")expect(result).toEqual({met:true,provisioned:[]});
   if(mode==="missing"){expect(result).toEqual({met:true,provisioned:["rust"]});expect(lines).toEqual(["tools verify rust","tools setup toolchains rust","tools verify rust"]);}
   if(mode==="unusable"||mode==="stall"){expect(result).toEqual({met:false,unmet:[{kind:"managed",id:"rust"}],provisioned:[]});expect(lines).toEqual(["tools verify rust"]);expect(events.some(event=>(event.state==="unusable"||event.state==="expired")&&event.tools.includes("rust"))).toBe(true);}
   if(mode==="stall"){
    expect(existsSync(trace+".child")).toBe(true);
    const pid=Number(readFileSync(trace+".child","utf8"));let running=true;
    for(let i=0;i<60&&running;i++){try{process.kill(pid,0);await Bun.sleep(50);}catch{running=false;}}
    expect(running).toBe(false);
   }
  }
 }finally{rmSync(directory,{recursive:true,force:true});try{rmSync(generated);}catch{}}
},15000);


test.skipIf(process.platform==="win32")("outer cancellation interrupts the actual verifier and takes precedence over preparation expiry",async()=>{
 const {ensureTestFileNeedsV1,machineTestFileNeedsPortsV1}=await import(resolve(base,"🧰️needs/🟦️.ts"));
 const policy=(await import(resolve(base,"🔣️.json"))).default;
 const ticket=dirname(fileURLToPath(import.meta.url)),generated=join(ticket,"🗑️generated");mkdirSync(generated,{recursive:true});
 const directory=mkdtempSync(join(generated,"managed-cancel-")),trace=join(directory,"trace"),controller=new AbortController(),events:any[]=[];
 const machine=machineTestFileNeedsPortsV1({root:directory,repo:join(ticket,"managed-needs-tool.mjs"),environment:{...process.env,MANAGED_FIXTURE_MODE:"stall",MANAGED_FIXTURE_TRACE:trace}});
 const running=ensureTestFileNeedsV1({file:"fixture",managed:["rust"]},{...machine,room:()=>undefined},controller.signal,{...policy,managedPreparationMs:5000} as never,{report:event=>events.push(event)});
 try{
  for(let i=0;i<100&&!existsSync(trace+".child");i++)await Bun.sleep(20);
  expect(existsSync(trace+".child")).toBe(true);
  const pid=Number(readFileSync(trace+".child","utf8"));controller.abort(Error("outer authority expired"));
  await expect(running).rejects.toThrow("outer authority expired");
  expect(readFileSync(trace,"utf8").trim()).toBe("tools verify rust");
  expect(events.some(event=>event.state==="expired")).toBe(false);
  let alive=true;for(let i=0;i<60&&alive;i++){try{process.kill(pid,0);await Bun.sleep(50);}catch{alive=false;}}expect(alive).toBe(false);
 }finally{controller.abort();await running.catch(()=>{});rmSync(directory,{recursive:true,force:true});try{rmSync(generated);}catch{}}
},10000);


test("active tool progress remains visible and deadline text is localized",async()=>{
 const {ensureTestFileNeedsV1}=await import(resolve(base,"🧰️needs/🟦️.ts"));
 const {testFileTextV1}=await import(resolve(base,"📖️texts/🟦️.ts"));
 const policy=(await import(resolve(base,"🔣️.json"))).default,events:any[]=[];
 const ports={platform:process.platform,present:async(ids:readonly string[],_signal:AbortSignal,active:(id:string)=>void)=>{active(ids[1]!);await Bun.sleep(100);return ids;},provision:async()=>{},system:async()=>true,condition:async()=>true};
 expect(await ensureTestFileNeedsV1({file:"fixture",managed:["go","rust"]},ports as never,new AbortController().signal,policy as never,{intervalMilliseconds:5,report:event=>events.push(event)})).toEqual({met:true,provisioned:[]});
 const waits=events.filter(event=>event.state==="waiting");expect(waits.length).toBeGreaterThan(9);expect(waits.every(event=>event.tools.join() === "rust")).toBe(true);
 for(const phase of ["verify","provision"] as const){
  const key=phase==="verify"?"run.needs-verify-expired":"run.needs-provision-expired";
  expect(testFileTextV1("en",key,{file:"sample",tools:"rust",detail:"40"})).toContain("exceeded the preparation limit");
  expect(testFileTextV1("de",key,{file:"sample",tools:"rust",detail:"40"})).toContain("Bereitstellungslimit überschritten");
 }
});


test("portable extracted machine owner classifies and interrupts real owned commands",async()=>{
 const processRoot=resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process");
 const {loadProductFunctionsV1}=await import(resolve(processRoot,"🧪️testing/🧩️extracted-function/🟦️.ts"));
 const {captureOwnedCommandV1}=await import(resolve(processRoot,"🎛️owned-execution/🟦️.ts"));
 const {ensureTestFileNeedsV1}=await import(resolve(base,"🧰️needs/🟦️.ts"));
 const policy=(await import(resolve(base,"🔣️.json"))).default;
 const ticket=dirname(fileURLToPath(import.meta.url)),generated=join(ticket,"🗑️generated");mkdirSync(generated,{recursive:true});
 const directory=mkdtempSync(join(generated,"managed-portable-")),fixture=join(ticket,"managed-needs-tool.mjs");
 const {machineTestFileNeedsPortsV1}=await loadProductFunctionsV1(resolve(base,"🧰️needs/🟦️.ts"),["machineTestFileNeedsPortsV1"],{
  captureOwnedCommandV1:(program:string,args:readonly string[],cwd:string,options:object)=>captureOwnedCommandV1(program,[fixture,...args],cwd,options),
 });
 try{
  for(const mode of ["present","missing","unusable","stall","cancel"]){
   const trace=join(directory,mode),controller=new AbortController(),events:any[]=[];
   const ports=machineTestFileNeedsPortsV1({root:directory,repo:process.execPath,environment:{...process.env,MANAGED_FIXTURE_MODE:mode,MANAGED_FIXTURE_TRACE:trace,MANAGED_FIXTURE_DIRECT_ONLY:"1"}});
   const promise=ensureTestFileNeedsV1({file:"fixture",managed:["rust"]},{...ports,room:()=>undefined},controller.signal,{...policy,managedPreparationMs:mode==="stall"?1500:10000} as never,{report:event=>events.push(event)});
   try{
    if(mode==="cancel"){
     for(let i=0;i<150&&!existsSync(trace+".child");i++)await Bun.sleep(20);
     expect(existsSync(trace+".child")).toBe(true);controller.abort(Error("outer stopped"));
     await expect(promise).rejects.toThrow("outer stopped");expect(events.some(event=>event.state==="expired")).toBe(false);
    }else{
     const result=await promise;
     if(mode==="present")expect(result).toEqual({met:true,provisioned:[]});
     else if(mode==="missing")expect(result).toEqual({met:true,provisioned:["rust"]});
     else expect(result).toEqual({met:false,unmet:[{kind:"managed",id:"rust"}],provisioned:[]});
     if(mode==="stall")expect(events.some(event=>event.state==="expired"&&event.tools.includes("rust"))).toBe(true);
    }
    if(mode==="stall"||mode==="cancel"){
     expect(existsSync(trace+".child")).toBe(true);const pid=Number(readFileSync(trace+".child","utf8"));let alive=true;
     for(let i=0;i<60&&alive;i++){try{process.kill(pid,0);await Bun.sleep(50);}catch{alive=false;}}expect(alive).toBe(false);
    }
    const calls=readFileSync(trace,"utf8").trim().split("\n");
    expect(calls).toEqual(mode==="missing"?["tools verify rust","tools setup toolchains rust","tools verify rust"]:["tools verify rust"]);
   }finally{controller.abort();await promise.catch(()=>{});}
  }
 }finally{rmSync(directory,{recursive:true,force:true});try{rmSync(generated);}catch{}}
},20000);
