import assert from "node:assert/strict";
import { realpath } from "node:fs/promises";
import { isAbsolute,relative,resolve,sep } from "node:path";
import { verifyCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { inspectMaterializationSourcesV1,materializeDependencySourcesV1,selectMaterializationSourcesV1,verifyMaterializationReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/📦️materialize/🟦️.ts";
import { extractBimPlannedBindingsV1 } from "./bim-private-workspace.ts";

type Report=Parameters<typeof extractBimPlannedBindingsV1>[1];
type Owner=Readonly<{generation:string;verify:()=>Promise<Readonly<{entries:number;files:number;sha256:string}>>}>;
type Providers=Parameters<typeof selectMaterializationSourcesV1>[3];
type Scope=Readonly<{workspace:string;source:string;digest:string;output:string;signal:AbortSignal;bindings:ReadonlyMap<string,string>;generations:ReadonlyMap<string,Owner>;providers:Providers;planned:Report;recheckPlanned:()=>Promise<Report>}>;
type Issuer=<T>(body:(scope:Scope)=>Promise<T>)=>Promise<T>;

/** 🧬 Checks a supplied custody scope; the caller must issue and fund it before production use. */
export async function withBimMaterializedRuntimeV1<T>(issuer:Issuer,body:(runtime:Readonly<{relocations:ReadonlyMap<string,string>;receipt:Readonly<{version:1;generations:Awaited<ReturnType<typeof materializeDependencySourcesV1>>["generations"]}>}>)=>Promise<T>):Promise<T>{
 return issuer(async scope=>{
  const workspace=await realpath(scope.workspace),source=await realpath(scope.source),store=await realpath(scope.providers.root),output=resolve(scope.output),signal=scope.signal;
  const inside=(root:string,path:string)=>{const part=relative(root,path);return part===""||part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part);};
  assert.ok(workspace===scope.workspace&&source===scope.source&&isAbsolute(scope.output)&&!inside(workspace,output)&&!inside(source,output)&&!inside(store,output),"Distinct physical candidate and materialization destination required");
  assert.match(scope.digest,/^[a-f0-9]{64}$/u,"Exact candidate source digest required");
  const checkpoint=()=>signal.throwIfAborted(),initial=JSON.stringify(scope.planned),bindingRows=JSON.stringify([...scope.bindings]);
  const checkSource=async()=>{checkpoint();const result=await verifyCheckoutSnapshotV1(source,{signal,strictLinks:true,immutableFiles:true});assert.ok(result.ok&&result.digest===scope.digest&&!result.extra.length,"Candidate source differs from its receipt");};
  const checkPlan=async()=>{checkpoint();assert.equal(JSON.stringify(await scope.recheckPlanned()),initial,"Candidate planned bindings changed");assert.equal(JSON.stringify([...scope.bindings]),bindingRows,"Candidate captured bindings changed");extractBimPlannedBindingsV1(workspace,scope.planned,scope.bindings,scope.generations);};
  await checkSource();await checkPlan();
  const selected=await selectMaterializationSourcesV1(scope.bindings,workspace,source,scope.providers,checkpoint);
  const sources=await inspectMaterializationSourcesV1(selected,checkpoint);
  assert.ok(sources.length,"Nonempty candidate provider closure required");
  const built=await materializeDependencySourcesV1(sources,workspace,source,output,checkpoint,"full");
  const receipt={version:1 as const,generations:built.generations};
  const verify=async()=>{await checkSource();await checkPlan();const current=await inspectMaterializationSourcesV1(selected,checkpoint);assert.deepEqual(current.map(({root,generation,digest,entries,bytes,files})=>({root,generation,digest,entries,bytes,files})),sources.map(({root,generation,digest,entries,bytes,files})=>({root,generation,digest,entries,bytes,files})),"Candidate provider content changed");await verifyMaterializationReceiptV1(receipt,output,checkpoint);};
  await verify();const value=await body({relocations:built.relocations,receipt});await verify();return value;
 });
}
