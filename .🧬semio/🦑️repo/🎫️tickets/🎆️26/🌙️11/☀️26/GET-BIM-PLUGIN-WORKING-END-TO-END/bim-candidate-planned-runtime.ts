import type { ResourceLeaseControl } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import assert from "node:assert/strict";
import { realpath } from "node:fs/promises";
import { verifyCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { createIssuedResourceControlV1,createScriptProcessEnvelope,readScriptPolicy,withScriptInvocationCapacityV1,withScriptInvocationSignalV1,withScriptProcessEnvelope } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { createNativeBuildCallerCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import { parseBuildInvocationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🟦️.ts";
import { rootCommandRegistryV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🟦️.ts";
import { ensureRootDependenciesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🥾️provision/🟦️.ts";
import { deriveBimFirstPartyLinksV1,extractBimPlannedBindingsV1 } from "./bim-private-workspace.ts";
import { verifyBimDependencyInputPlanV1 } from "./bim-dependency-inputs.ts";

type Options=Readonly<{workspace:string;source:string;digest:string;argv:readonly string[];commandId:string;environment:NodeJS.ProcessEnv;capacityEnvironment:Readonly<Record<string,string>>;signal:AbortSignal}>;
type Current=Parameters<typeof extractBimPlannedBindingsV1>[1];
type Inputs=Readonly<{sourceSha256:string;recipeSha256:string;plans:readonly Readonly<{scope:string;plan:Readonly<{generation:string;sources:Parameters<typeof verifyBimDependencyInputPlanV1>[2]["plans"][number]["plan"]["sources"]}>}>[]}>;
type Captured=Readonly<{current:Current;inputs:Inputs}>;
type Control=ResourceLeaseControl;
type Ownership=Parameters<typeof deriveBimFirstPartyLinksV1>[1];
type Owner=Readonly<{generation:string;verify:()=>Promise<Readonly<{entries:number;files:number;sha256:string}>>}>;
type Providers=Readonly<{root:string;maximum:number;acquire:(prefix:string)=>Promise<Readonly<{root:string}&Owner>>}>;
type Capture=Readonly<{bindings:ReadonlyMap<string,string>;generations:ReadonlyMap<string,Owner>;providers:Providers;control:Control;ownership:Ownership;planned:()=>Promise<Captured>}>;
type Ports=Readonly<{prepare:()=>Promise<void>;ensure:(request:Options)=>Promise<void>;capture:<T>(request:Options,body:(captured:Capture)=>Promise<T>)=>Promise<T>}>;
export type BimIssuedPlanV1=Readonly<{workspace:string;source:string;digest:string;signal:AbortSignal;control:Control;bindings:Capture["bindings"];generations:Capture["generations"];providers:Providers;ownership:Ownership;planned:Current;recheckPlanned:()=>Promise<Current>}>;

const native:Ports={
 async prepare(){
  const storage=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts");
  assert.equal(storage.JAVASCRIPT_DEPENDENCY_CAPTURE_PLANNED_V1,true,"Candidate planned capture support required before provisioning");
 },
 async ensure(request){await ensureRootDependenciesV1(request.workspace,rootCommandRegistryV1(),request.commandId,request.signal,request.environment);},
 async capture(request,body){
  const storage=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts");
  const {tool}=parseBuildInvocationV1([],request.environment),capabilities=createNativeBuildCallerCapabilitiesV1(request.workspace,request.argv,tool,request.environment);
  const policy=readScriptPolicy({version:1,owner:"bim:candidate:dependency-capture",maximumElapsedMilliseconds:0});
  return withScriptProcessEnvelope(createScriptProcessEnvelope(policy,capabilities,Date.now()),invocation=>
   withScriptInvocationCapacityV1(invocation,request.capacityEnvironment,()=>
    withScriptInvocationSignalV1(invocation,request.signal,issued=>
     storage.withJavascriptDependencyCaptureBindingsV1(request.workspace,issued,createIssuedResourceControlV1(issued,policy.owner,0),
      async(bindings,control,generations,providers,planned,ownership)=>body({bindings,control,generations,providers,planned,ownership}))
    )));
 }
};

/** 🧭 Ensures candidate dependencies, then holds native planned binding custody through the callback. */
export async function withBimCandidatePlannedRuntimeV1<T>(request:Options,body:(issued:BimIssuedPlanV1)=>Promise<T>,ports:Ports=native):Promise<T>{
 const {workspace,source,digest,signal}=request;
 assert.ok(await realpath(workspace)===workspace&&await realpath(source)===source&&workspace!==source&&/^[a-f0-9]{64}$/u.test(digest)&&request.argv.length>0&&request.commandId,"Exact private candidate and invocation required");
 const verifySource=async()=>{signal.throwIfAborted();const result=await verifyCheckoutSnapshotV1(source,{signal,strictLinks:true,immutableFiles:true});assert.ok(result.ok&&result.digest===digest&&!result.extra.length,"Candidate source differs from its receipt");};
 await verifySource();await ports.prepare();signal.throwIfAborted();await ports.ensure(request);await verifySource();
 return ports.capture(request,async captured=>{
  let identity:string|undefined;
  const recheckPlanned=async()=>{
   signal.throwIfAborted();captured.control.signal.throwIfAborted();const plan=await captured.planned();
   extractBimPlannedBindingsV1(workspace,plan.current,captured.bindings,captured.generations);
   const identities=new Map(plan.inputs.plans.map(row=>[row.scope,row.plan.generation]));
   assert.equal(identities.size,plan.inputs.plans.length,"Distinct planned input owners required");
   assert.equal(identities.size,plan.current.scopes.length,"Complete planned input owners required");
   for(const row of plan.current.scopes)assert.equal(identities.get(row.scope),row.generation,"Planned input generation differs from ready binding");
   assert.match(plan.inputs.sourceSha256,/^[a-f0-9]{64}$/u);assert.match(plan.inputs.recipeSha256,/^[a-f0-9]{64}$/u);
   await verifyBimDependencyInputPlanV1(workspace,source,plan.inputs,signal);
   const next=JSON.stringify([plan.current.sha256,plan.inputs.sourceSha256,plan.inputs.recipeSha256]);
   if(identity===undefined)identity=next;else assert.equal(next,identity,"Candidate dependency plan changed");
   return plan.current;
  };
  const planned=await recheckPlanned();
  const result=await body({workspace,source,digest,signal:captured.control.signal,control:captured.control,bindings:captured.bindings,generations:captured.generations,providers:captured.providers,ownership:captured.ownership,planned,recheckPlanned});
  await recheckPlanned();await verifySource();return result;
 });
}
