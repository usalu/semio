import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {loadProductFunctionsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
const repo=resolve(import.meta.dir,"../../../../../../..");
const file=resolve(repo,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");

test("ordinary release collection is bounded by the authenticated products store and best effort",async()=>{
 const events:string[]=[],invocation={},control={signal:new AbortController().signal},phase={},store={root:"/products",recheck:async()=>{events.push("recheck");}};
 let fail=false,cancel=false,cancelOnFailure=false;
 const api=await loadProductFunctionsV1(file,["collectOrdinaryDescriptorHandoffsV1"],{
  machinePathV1:(root:string,path:string)=>{expect(root).toBe("/repo");expect(path).toBe(".cache/b/l/m/data");return "/leases";},
  withRepositoryCacheStoreV1:async(root:string,partition:string,owner:unknown,actual:unknown,body:(store:unknown,phase:unknown)=>Promise<void>)=>{
   expect([root,partition,owner,actual]).toEqual(["/repo","products",invocation,control]);events.push("open");await body(store,phase);events.push("close");
  },
  collectDescriptorEmitterReleaseHandoffsV1:async(root:string,leases:string,actual:unknown)=>{expect([root,leases,actual]).toEqual(["/products","/leases",phase]);events.push("collect");if(fail){if(cancelOnFailure)cancel=true;throw Error("unavailable");}},
  checkResourceLeaseControl:()=>{if(cancel)throw Error("cancelled");},
 });
 await api.collectOrdinaryDescriptorHandoffsV1("/repo",invocation,control,(line:string)=>events.push(line));
 expect(events).toEqual(["open","recheck","collect","recheck","close"]);
 events.length=0;fail=true;
 await api.collectOrdinaryDescriptorHandoffsV1("/repo",invocation,control,(line:string)=>events.push(line));
 expect(events.some(x=>x.includes("unavailable"))).toBe(true);
 cancelOnFailure=true;await expect(api.collectOrdinaryDescriptorHandoffsV1("/repo",invocation,control,()=>{})).rejects.toThrow("cancelled");
});

test("ordinary release runs collection before emitter and compiler, without duplicating a selected handoff",()=>{
 const tree=ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.ESNext,true,ts.ScriptKind.TS);
 const source=tree.getText();
 const start=source.indexOf("async function runRepositoryComponentDriverRootedV1");
 const end=source.indexOf("export async function buildReleasePipelineV1",start);
 const body=source.slice(start,end),call=body.indexOf("await collectOrdinaryDescriptorHandoffsV1");
 expect(body).toContain('if(mode==="release"&&!options.releaseEmitter)');
 expect(call).toBeGreaterThan(0);
 expect(call).toBeLessThan(body.indexOf("let selectedEmitterPin"));
 expect(call).toBeLessThan(body.indexOf("withRepositoryCompilerStoreV1"));
});
