import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import {RetainedCargoCheckFailureV1} from "../../../../🏃️process/🦀️cargo/📸️retained-check/🟦️.ts";
import fixture from "./retained-check.json" with {type:"json"};

test("release uses the direct retained Cargo check owner",()=>{
 const source=readFileSync(new URL("../../../../../💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain('import {runRepositoryRetainedCargoCheckV1}');expect(source.match(/await runRepositoryRetainedCargoCheckV1\(/gu)?.length).toBe(2);
});

test("retained Cargo dispatch preserves its owner, status and diagnostic",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:3}}},fixture)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const events:string[]=[],control={signal:new AbortController().signal},invocation={},request={},selection={cwd:"/held",manifest:"/held/Cargo.toml",arguments:["check","--locked"]},run=()=>Promise.resolve(0);let capacityStatus:number|undefined;
  const bindings={
   repositoryCargoNetworkV1:(actual:unknown,workspace:string)=>{expect(actual).toBe(invocation);expect(workspace).toBe("/repo");events.push("network");},
   withRetainedCargoCheckV1:async(workspace:string,actual:unknown,issued:unknown,original:unknown,body:Function)=>{expect([workspace,actual,issued,original]).toEqual(["/repo",request,invocation,control]);events.push("owner");return body(selection,run);},
   repositoryCargoSnapshotEnvironmentV1:async()=>({}),scriptInvocationEnvironment:(_issued:unknown,env:unknown)=>env,readBuildMode:()=>"release",
   withBuildCapacityV1:async(_admission:unknown,_env:unknown,body:Function,options:any)=>{events.push("capacity");try{return await body({});}finally{capacityStatus=options.exitCode();}},
   requireRanHereV1:(value:unknown)=>value,scriptInvocationBudget:()=>1000,
   runCargoRelayV1:async(input:any,actual:unknown)=>{expect(actual).toBe(run);expect(input.sourceRoot).toBe(selection.cwd);expect(input.manifest).toBe(selection.manifest);events.push("relay");if(row.mode==="diagnostic")throw new RetainedCargoCheckFailureV1(101,"error[E0063]: missing field");return row.status;},
   RetainedCargoCheckFailureV1,process,AbortSignal,createRequestedIssuedResourceControlV1:()=>control
  };
  const api=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["runRepositoryRetainedCargoCheckV1"],bindings);
  const expectedStatus=(db.query("select case when ? = 'success' then 0 else 101 end").values(row.mode)[0] as number[])[0];expect(expectedStatus).toBe(row.status);
  if(row.message===null)expect(await api.runRepositoryRetainedCargoCheckV1("/repo",request,invocation,control)).toBe(0);
  else await expect(api.runRepositoryRetainedCargoCheckV1("/repo",request,invocation,control)).rejects.toThrow(row.message);
  expect(capacityStatus,row.id).toBe(row.status);expect(events,row.id).toEqual(["network","owner","capacity","relay"]);
 }}finally{db.close();}
});

test("retained relay observes the first compiler error after checking the held source",async()=>{
 const {retainedCargoDiagnosticV1}=await import("../../../../🏃️process/🦀️cargo/📸️retained-check/🟦️.ts"),{join}=await import("node:path"),control={signal:new AbortController().signal},invocation={},selection={cwd:"/held",manifest:"/held/Cargo.toml",arguments:["check"]},messages=[{reason:"compiler-message",message:{level:"warning",message:"ignored"}},{reason:"compiler-message",message:{level:"error",code:{code:"E0063"},message:"first error"}},{reason:"compiler-message",message:{level:"error",message:"second error"}}];let changed=false,status=101;
 const bindings={requireIssuedResourceControlInvocationV1:()=>{},readRetainedCargoCheckRequestV1:()=>({root:"/held",manifest:"Cargo.toml"}),withExistingCheckoutSnapshotV1:async(_workspace:unknown,_root:unknown,_signal:unknown,body:Function)=>body({root:"/held",digest:"one"}),retainedCargoCheckSelectionV1:()=>selection,realpathSync:(path:string)=>path,join,requireIssuedResourceControlRefinementV1:()=>{},requireRetainedCargoCheckInvocationV1:()=>{},cargoInvocationManifestV1:()=>selection.manifest,
 cargoStreamingStatusOwnedV1:async(_args:unknown,_cwd:unknown,_env:unknown,_operation:unknown,options:any)=>{for(const message of messages)options.observeMessage(message);return status;},verifyCheckoutSnapshotV1:async()=>({ok:!changed,extra:[],digest:"one"}),performance,retainedCargoDiagnosticV1,RetainedCargoCheckFailureV1};
 const api=await loadProductFunctionsV1(new URL("../../../../🏃️process/🟦️.ts",import.meta.url),["withRetainedCargoCheckV1"],bindings),operation={invocation,control,policy:{compilerConfiguration:"/held/.cargo/config.toml"}};
 const invoke=()=>api.withRetainedCargoCheckV1("/repo",{},invocation,control,(_selection:any,run:Function)=>run(["check"],{},operation));
 await expect(invoke()).rejects.toThrow("Held Cargo check failed with exit 101: error[E0063]: first error");
 changed=true;await expect(invoke()).rejects.toThrow("Retained Cargo check source changed");
 changed=false;status=0;expect(await invoke()).toBe(0);
});
