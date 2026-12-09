import {expect, test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {unitSpecsV1,unitTargetNameV1} from "../../../🏗️emit/🟦️.ts";
import {planUnitsV1,readUnitGraphV1,readUnitsPolicyV1} from "../../../🕸️graph/🟦️.ts";
import {planPythonUnitsV1} from "../../🟦️.ts";
import {runUnitsCommandV1,type UnitsCommandPortsV1} from "../../../⌨️command/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import runFixture from "./🔁️run.json" with {type:"json"};

const candidate=process.env.SEMIO_UNITS_TEST_REPO,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
const root=(()=>{
 let directory=import.meta.dir;
 while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);
 return realpathSync(directory);
})();
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
const write=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
function python(){
 const response=Bun.spawnSync([candidate!,"tools","exec","--light","python","--","-c","import sys; print(sys.executable)"],{
   cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:10000,
 });
 expect(response.exitCode,response.stderr.toString()).toBe(0);
 const executable=response.stdout.toString().trim();
 const version=Bun.spawnSync([executable,"--version"],{stdout:"pipe",stderr:"pipe"});
 expect(version.exitCode,version.stderr.toString()).toBe(0);
 return {executable,version:version.stdout.toString().trim()};
}
function ports(executable:string):UnitsCommandPortsV1{return {
 write:()=>{},progress:async()=>{},check:()=>{},signal:new AbortController().signal,language:language=>language??"en",
 files:async()=>{throw Error("Python exec does not inventory Git");},
 run:async(argv,options)=>{
   const response=Bun.spawnSync([executable,...argv.slice(1)],{
     cwd:options.cwd,env:{...process.env,...options.env},stdout:"pipe",stderr:"pipe",timeout:10000,
   });
   return {code:response.exitCode,output:response.stdout.toString()+response.stderr.toString()};
 },
};}
function specs(area:string,source:string,files:string[],toolchain:string){
 const graph=readUnitGraphV1(planPythonUnitsV1({files,read:path=>readFileSync(join(source,path),"utf8")},
  {policy:readUnitsPolicyV1(policy),roots:[""],pins:{},toolchain}).graph);
 const base=join(area,"spec");
 for(const [path,text] of Object.entries(unitSpecsV1(planUnitsV1(graph),base)))write(path,text);
 return (id:string)=>join(base,unitTargetNameV1(id)+".json");
}
function invoke(args:string[],status=0){
 const response=Bun.spawnSync([candidate!,"units","exec",...args],{cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:10000});
 expect(response.exitCode,response.stderr.toString()+"\n"+response.stdout.toString()).toBe(status);
 expect(response.stderr.toString()).toContain("units.native-python-exec.served");
 expect(response.stderr.toString()).not.toContain("door.load");
 return response.stdout.toString();
}
function compare(native:string,retained:string,files:string[]){
 for(const file of files)expect(readFileSync(join(native,file),"utf8")).toBe(readFileSync(join(retained,file),"utf8"));
}

test.skipIf(!candidate||!artifacts)("public native Python action preserves dependent receipts for both output forms",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "python-exec-")),source=join(area,"s");
 try{
  const {executable,version}=python(),retainedPorts=ports(executable);
  for(const [path,text] of Object.entries(fixture.files))write(join(source,path),text);
  const spec=specs(area,source,Object.keys(fixture.files),version);
  const native=join(area,"n"),retained=join(area,"r");
  for(const id of fixture.units){
   const common=["--root",source,"--spec",spec(id), "--language=de"];
   expect(invoke([...common,"--out-root",native])).toContain(id+": gebaut");
   await runUnitsCommandV1(root,["exec",...common,"--out-root",retained],retainedPorts);
   const name=unitTargetNameV1(id);
   compare(join(native,name),join(retained,name),["out.json","iface.json"]);
  }
  const [producer,consumer]=fixture.units as [string,string];
  const dependency=join(native,unitTargetNameV1(producer),"iface.json");
  const artifact=JSON.parse(JSON.parse(readFileSync(dependency,"utf8")).artifact);
  expect(artifact).toEqual(fixture.artifact);
  const ast=Bun.spawnSync([executable,"-P","-c","import ast,sys; print(','.join(sorted(x.name for x in ast.walk(ast.parse(open(sys.argv[1]).read())) if isinstance(x,ast.FunctionDef))))",join(source,"lab/model.pyi")],{stdout:"pipe",stderr:"pipe"});
  expect(ast.exitCode,ast.stderr.toString()).toBe(0);
  expect(artifact.modules["lab.model"].names).toContain(ast.stdout.toString().trim());
  const common=["--root",source,"--spec",spec(consumer),"--iface-dep",dependency];
  const explicit=(dir:string)=>["--out",join(dir,"out.json"),"--iface",join(dir,"iface.json")];
  const explicitNative=join(area,"ne"),explicitRetained=join(area,"re");
  invoke([...common,...explicit(explicitNative)]);
  await runUnitsCommandV1(root,["exec",...common,...explicit(explicitRetained)],retainedPorts);
  compare(explicitNative,explicitRetained,["out.json","iface.json"]);
  write(join(source,"lab/use.py"),fixture.failure);
  expect(invoke([...common,...explicit(explicitNative)],1)).toContain(fixture.diagnostic);
  await expect(runUnitsCommandV1(root,["exec",...common,...explicit(explicitRetained)],retainedPorts)).rejects.toThrow();
  compare(explicitNative,explicitRetained,["out.json","iface.json"]);
  write(join(source,"lab/use.py"),fixture.syntax);
  const invalidNative=join(area,"nf"),invalidRetained=join(area,"rf");
  expect(invoke([...common,...explicit(invalidNative)],1)).toContain("SyntaxError");
  await expect(runUnitsCommandV1(root,["exec",...common,...explicit(invalidRetained)],retainedPorts)).rejects.toThrow();
  compare(invalidNative,invalidRetained,["out.json"]);
  expect(existsSync(join(invalidNative,"iface.json"))).toBe(false);
 }finally{rmSync(area,{force:true,recursive:true});}
},45000);

test.skipIf(!candidate||!artifacts)("public Python action matches retained receipts for a tracked source",async()=>{
 const source=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🗣️languages/🧪️tests/🧫️fixtures");
 const area=mkdtempSync(join(realpathSync(artifacts!), "python-tracked-"));
 try{
  const {executable,version}=python(),retainedPorts=ports(executable);
  const spec=specs(area,source,["🐍️sample.py"],version);
  const id="python:file:🐍️sample.py";
  const native=join(area,"n"),retained=join(area,"r");
  const common=["--root",source,"--spec",spec(id)];
  invoke([...common,"--out-root",native]);
  await runUnitsCommandV1(root,["exec",...common,"--out-root",retained],retainedPorts);
  const target=unitTargetNameV1(id);
  compare(join(native,target),join(retained,target),["out.json","iface.json"]);
 }finally{rmSync(area,{force:true,recursive:true});}
},30000);

test.skipIf(!candidate||!artifacts||process.platform==="win32")("SIGTERM during the owned Python compiler preserves the predecessor receipts",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "python-cancel-")),source=join(area,"s");
 try{
  const {version}=python(),name="module.py";
  write(join(source,name),"VALUE = 1\n");
  const spec=specs(area,source,[name],version)("python:module");
  write(join(source,name),"VALUE = b'"+ "x".repeat(7*1024*1024)+"'\n");
  const out=join(area,"out.json"),iface=join(area,"iface.json");
  write(out,"prior output");write(iface,"prior interface");
  const child=Bun.spawn([candidate!,"units","exec","--root",source,"--spec",spec,"--out",out,"--iface",iface],{
   cwd:root,env,stdout:"pipe",stderr:"pipe",
  });
  const reader=child.stderr.getReader(),decoder=new TextDecoder();
  let diagnostics="";
  while(!diagnostics.includes("units.native-python-exec.compiler-running")){
   const row=await reader.read();
   if(row.done)break;
   diagnostics+=decoder.decode(row.value,{stream:true});
  }
  expect(diagnostics).toContain("units.native-python-exec.compiler-running");
  child.kill("SIGTERM");
  expect(await child.exited).toBe(130);
  expect(readFileSync(out,"utf8")).toBe("prior output");
  expect(readFileSync(iface,"utf8")).toBe("prior interface");
 }finally{rmSync(area,{force:true,recursive:true});}
},15000);

const stable=(result:any)=>({...result,units:result.units.map((unit:any)=>({...unit,milliseconds:0}))});

function publicRun(args:string[],status=0){
 const response=Bun.spawnSync([candidate!,"units","run","--for=python",...args],{cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:20000});
 const stderr=response.stderr.toString();
 expect(response.exitCode,stderr+"\n"+response.stdout.toString()).toBe(status);
 expect(stderr).toContain("units.native-python-run.served");
 expect(stderr).not.toContain("door.load");
 return {value:JSON.parse(response.stdout.toString()),stderr};
}

async function referenceRun(executable:string,names:string[],args:string[],status=0){
 const lines:string[]=[];
 const commandPorts={...ports(executable),files:async()=>names,write:(line:string)=>{lines.push(line);}};
 let code=0;
 try{await runUnitsCommandV1(root,["run","--for=python",...args],commandPorts);}
 catch(error){code=1;if(status===0)throw error;}
 expect(code).toBe(status);
 return JSON.parse(lines.at(-1)!);
}

test.skipIf(!candidate||!artifacts)("public native Python run retains dependency closure, mutable cache semantics, and worker bounds",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "python-run-")),source=join(area,"s");
 try{
  const {executable}=python(), names=Object.keys(runFixture.files);
  for(const [name,text] of Object.entries(runFixture.files))write(join(source,name),text);
  const a=join(area,"native"),b=join(area,"retained"),report=join(area,"report.json");
  const common=["--root",source,"--json","--concurrency=2",...runFixture.only.map(id=>"--only="+id)];
  const expectRound=(result:any,phase:keyof typeof runFixture.rounds)=>{
   expect(result.units.map((row:any)=>row.id)).toEqual(runFixture.ids);
   expect(result.units.map((row:any)=>row.status)).toEqual(runFixture.rounds[phase].statuses);
   expect(result.units.map((row:any)=>row.cutoff)).toEqual(runFixture.rounds[phase].cutoffs);
  };
  const n=()=>[...common,"--receipts",a],r=()=>[...common,"--receipts",b];
  const initial=publicRun([...n(),"--file",report]);
  expectRound(initial.value,"initial");
  const firstWave=initial.stderr.split("units.native-python-exec.compiled")[0]!;
  expect(firstWave.match(/units.native-python-exec\.compiler-running/g)?.length).toBe(2);
  expect(JSON.parse(readFileSync(report,"utf8"))).toEqual(initial.value);
  const oracle=await referenceRun(executable,names,r());
  expect(stable(initial.value)).toEqual(stable(oracle));
  const serial=publicRun(common.map(option=>option==="--concurrency=2"?"--concurrency=1":option));
  expect(serial.stderr.split("units.native-python-exec.compiled")[0]!.match(/units.native-python-exec\.compiler-running/g)?.length).toBe(1);
  expect(stable(serial.value)).toEqual(stable(initial.value));

  const warm=publicRun(r());
  expectRound(warm.value,"hits");
  expect(warm.stderr).not.toContain("compiler-running");
  expect(stable(warm.value)).toEqual(stable(await referenceRun(executable,names,n())));
  write(join(source,"pkg/model.py"),runFixture.body);
  const body=publicRun(n()).value;
  expectRound(body,"body");
  expect(stable(body)).toEqual(stable(await referenceRun(executable,names,r())));
  write(join(source,"pkg/model.pyi"),runFixture.stub);
  const changed=publicRun(n(),1).value;
  expectRound(changed,"interface");
  expect(stable(changed)).toEqual(stable(await referenceRun(executable,names,r(),1)));
  expect(changed.units.at(-1).diagnostics).toContain("cannot import name 'get'");
  write(join(source,"pkg/model.py"),runFixture.invalid);
  const failed=publicRun(n(),1).value;
  expectRound(failed,"blocked");
  expect(stable(failed)).toEqual(stable(await referenceRun(executable,names,r(),1)));
  expect(failed.units.at(-1).key).toBeNull();
  const failureHit=publicRun(n(),1);
  expectRound(failureHit.value,"blocked");
  expect(failureHit.stderr).not.toContain("compiler-running");
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

test.skipIf(!candidate||!artifacts)("public native Python run on a tracked physical scope uses the compiler and then hits its receipt",async()=>{
 const site="🧰️framework/🛍️products/🦑️repo/🔨️modules/🗣️languages/🧪️tests/🧫️fixtures";
 const area=mkdtempSync(join(realpathSync(artifacts!), "python-run-tracked-"));
 try{
  const {executable}=python(),source=join(root,site);
  const common=["--root",source,"--json","--only=python:file:🐍️sample.py"];
  const native=join(area,"native"),retained=join(area,"retained");
  const first=publicRun([...common,"--receipts",native]);
  expect(first.value.ran).toBe(1);
  expect(first.stderr).toContain("compiler-running");
  expect(stable(first.value)).toEqual(stable(await referenceRun(executable,["🐍️sample.py"],[...common,"--receipts",retained])));
  const warm=publicRun([...common,"--receipts",native]);
  expect(warm.value.hit).toBe(1);
  expect(warm.stderr).not.toContain("compiler-running");
 }finally{rmSync(area,{force:true,recursive:true});}
},30000);

test.skipIf(!candidate||!artifacts||process.platform==="win32")("SIGTERM cancels both active native Python run workers",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "python-run-cancel-")),source=join(area,"s");
 try{
  mkdirSync(source,{recursive:true});
  for(const name of ["first.py","second.py"])write(join(source,name),"VALUE = b'"+"x".repeat(7*1024*1024)+"'\n");
  const report=join(area,"report.json"),receipts=join(area,"receipts");
  write(report,"previous report");
  const child=Bun.spawn([candidate!,"units","run","--for=python","--root",source,"--concurrency=2","--file",report,"--receipts",receipts],{
   cwd:root,env,stdout:"pipe",stderr:"pipe",
  });
  const reader=child.stderr.getReader(),decoder=new TextDecoder();
  let diagnostics="";
  while((diagnostics.match(/units.native-python-exec\.compiler-running/g)?.length??0)<2){
   const row=await reader.read();
   if(row.done)break;
   diagnostics+=decoder.decode(row.value,{stream:true});
  }
  expect(diagnostics.match(/units.native-python-exec\.compiler-running/g)?.length,diagnostics).toBe(2);
  const requested=performance.now();
  child.kill("SIGTERM");
  expect(await child.exited).toBe(130);
  expect(performance.now()-requested).toBeLessThan(2000);
  expect(readFileSync(report,"utf8")).toBe("previous report");
  expect(existsSync(receipts)).toBe(false);
 }finally{rmSync(area,{force:true,recursive:true});}
},25000);
