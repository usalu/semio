import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,withIssuedResourceOperationV1} from "@semio-tech/process/routing";

test("an aborted attempt is not retried inside its dead scope; a fresh invocation carries the explicit minimum",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("component.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text==="withRepositoryComponentLaneV1")!;
 const code=ts.transpileModule(node.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const events:number[]=[],attempt=async(options:{minimumFreeBytes?:number;control:{signal:AbortSignal}},body:()=>Promise<string>)=>{events.push(options.minimumFreeBytes??0);options.control.signal.throwIfAborted();return body();};
 const bindings={unitCacheRootV1:()=>"cache",unitCacheCapacityBytesV1:()=>100,readNativeStorageReservationPolicyV1:()=>({}),componentHeadroomClassesV1:()=>[],componentOriginIdentityV1:()=>({digest:"origin"}),withAgentLaneV1:attempt};
 const run=Function(...Object.keys(bindings),code+";return withRepositoryComponentLaneV1;")(...Object.values(bindings));
 const original=new AbortController(),first=new AbortController(),failure=Error("first scope stopped"),base={storage:{},root:"root",sharedBuild:"shared",workspace:"workspace",environment:{},control:{signal:first.signal}};
 await expect(run(base,async()=>{first.abort(failure);throw failure;})).rejects.toBe(failure);
 expect(events).toEqual([0]);expect(original.signal.aborted).toBe(false);
 const second=new AbortController(),result=await run({...base,control:{signal:second.signal},minimumFreeBytes:20},async()=>"built");
 expect(result).toBe("built");expect(events).toEqual([0,20]);expect(original.signal.aborted).toBe(false);
});

test("an aborted accepted child does not prevent a new owned process from admitting work",async()=>{
 const stop=new AbortController(),failure=Error("child stopped"),envelope=createScriptProcessEnvelope({version:1,owner:"fixture:lane",maximumElapsedMilliseconds:0},{fixture:"lane"},Date.now());
 await withScriptProcessEnvelope(envelope,async original=>{
  const first=createIssuedResourceControlV1(original,"fixture:first",0,stop.signal);
  await expect(withIssuedResourceOperationV1(first,async()=>{stop.abort(failure);throw failure;})).rejects.toBe(failure);
  expect(original.control.signal.aborted).toBe(false);
 });
 await withScriptProcessEnvelope(envelope,async original=>{
  const second=createIssuedResourceControlV1(original,"fixture:second",0);
  expect(await withIssuedResourceOperationV1(second,async()=>"built")).toBe("built");
 });
});
