import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {isAbsolute,resolve,sep,join} from "node:path";
import {mkdtempSync,rmSync,symlinkSync} from "node:fs";
import corpus from "./🔣️.json" with {type:"json"};
import * as wasm from "../../🟦️.ts";
import {retryOnImageFullV1} from "../../../🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,withIssuedResourceOperationV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";

test("only an exact compiler disk-full write inside the owned lane is classified",()=>{
 const classify=Reflect.get(wasm,"wasmLaneFullDiagnosticV1"),db=new Database(":memory:");expect(typeof classify).toBe("function");
 try{for(const row of corpus.cases){
  const lane=resolve(row.lane),line=row.line.replace("/cache/lane/build",lane),found=/^error: failed to write to `([^`]+)`: No space left on device \(os error 28\)$/u.exec(line),canonical=found?.[1]&&isAbsolute(found[1])?resolve(found[1]):"";
  const oracle=db.query("select ?1 = 1 and substr(?2,1,length(?3)) = ?3 as valid").get(Number(!!canonical),canonical,lane+sep) as {valid:number};
  expect(Boolean(oracle.valid)).toBe(row.full);expect(classify(line,lane)!==undefined).toBe(row.full);
 }}finally{db.close();}
});

test("a lexical lane path through an outside symlink cannot authorize recovery",async()=>{
 if(process.platform==="win32")return;
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"wasm-full-link-")),lane=join(root,"lane"),outside=join(root,"outside");
 const {mkdirSync}=await import("node:fs");mkdirSync(lane);mkdirSync(outside);symlinkSync(outside,join(lane,"link"));
 const line=`error: failed to write to \`${join(lane,"link","full.rmeta")}\`: No space left on device (os error 28)`;
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:wasm-full-link",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:wasm-full-link",0);let failure:unknown;
  try{await wasm.runWasmBuildCommandV1(process.execPath,["-e",`process.stderr.write(${JSON.stringify(line+"\n")});process.exitCode=1;`],{cwd:process.cwd(),environment:process.env,label:"wasm-full-link",signal:control.signal,control,compilerBuildDirectory:lane});}catch(error){failure=error;}
  expect(failure).toBeDefined();expect(wasm.isWasmCompilerLaneFullV1(failure)).toBe(false);
 });}finally{rmSync(root,{recursive:true,force:true});}
});

test("the owned compiler reports lane exhaustion without closing its reusable parent",async()=>{
 const lane=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"wasm-full-scope-")),line=`error: failed to write to \`${lane}${sep}full.rmeta\`: No space left on device (os error 28)`;
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:wasm-full-scope",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:wasm-full-scope",0),options={cwd:process.cwd(),environment:process.env,label:"wasm-full-scope",signal:control.signal,control,compilerBuildDirectory:lane};
  const full=await wasm.runWasmCargoCommandV1(wasm.runWasmBuildCommandV1,process.execPath,["-e",`process.stderr.write(${JSON.stringify(line+"\n")});process.exitCode=1;`],options,{inputs:[],startedMs:Date.now()} as never);
  expect(wasm.isWasmCompilerLaneFullV1(full)).toBe(true);
  expect(await withIssuedResourceOperationV1(control,async()=>"still live")).toBe("still live");
 });}finally{rmSync(lane,{recursive:true,force:true});}
});

test("only a failed owned compiler child can issue a lane full failure",async()=>{
 const lane=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"wasm-full-")),line=`error: failed to write to \`${lane}${sep}full.rmeta\`: No space left on device (os error 28)`;
 try{for(const row of [{status:1,monitor:true,full:true},{status:0,monitor:true,full:false},{status:1,monitor:false,full:false}]){
  let failure:unknown;
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:wasm-full",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"test:wasm-full",0);
   try{await wasm.runWasmBuildCommandV1(process.execPath,["-e",`process.stderr.write(${JSON.stringify(line+"\n")});process.exitCode=${row.status};`],{cwd:process.cwd(),environment:process.env,label:"wasm-full-fixture",signal:control.signal,control,...row.monitor?{compilerBuildDirectory:lane}:{}});}catch(error){failure=error;}
  });
  expect(wasm.isWasmCompilerLaneFullV1(failure)).toBe(row.full);if(row.status)expect(failure).toBeDefined();else expect(failure).toBeUndefined();
 }}finally{rmSync(lane,{recursive:true,force:true});}
});

test("lane recovery rejects other full failures and checks cancellation before recovery",async()=>{
 const foreign=Object.assign(new Error("ENOSPC elsewhere"),{code:"ENOSPC"}),owned=Object.assign(new Error("ENOSPC lane"),{code:"ENOSPC"});
 let runs=0,reclaims=0;const stopped=new Error("cancelled");
 const ports={image:"/lane",facts:()=>undefined,reclaim:async()=>{reclaims++;return 0;},sleep:async()=>{},retryable:(error:unknown)=>error===owned,check:()=>{throw stopped;}};
 await expect(retryOnImageFullV1(async()=>{runs++;throw foreign;},ports)).rejects.toBe(foreign);expect(runs).toBe(1);expect(reclaims).toBe(0);
 await expect(retryOnImageFullV1(async()=>{runs++;throw owned;},ports)).rejects.toBe(stopped);expect(reclaims).toBe(0);
});
