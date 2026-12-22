import {requireRetainedPlaygroundPreparationOverlayV1,recheckRetainedPlaygroundPreparationOverlayV1,type PlaygroundSourceCutV1,type PlaygroundSourceOverlayV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {componentSnapshotPlanV1,componentSnapshotFactoryRostersV1,type ComponentFactoryRosterV1} from "../🟦️.ts";
import {verifyFactoryShardManifestsV1} from "../../../../📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts";
import {componentStageTargetV1} from "../../../../🖨️describe/🧩️component-stage/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {join,resolve} from "node:path";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

declare const retainedBrowserSourceBrand:unique symbol;
export type RetainedBrowserSourceV1=Readonly<{readonly [retainedBrowserSourceBrand]:true}>;
type Scope=Readonly<{workspace:string;invocation:ScriptInvocation;cut:PlaygroundSourceCutV1;overlay:PlaygroundSourceOverlayV1;selected:ReadonlySet<string>}>;
const scopes=new WeakMap<object,Scope>();

/** 🔐️ Checks the live retained cut and issued original without granting component-build authority. */
export function requireRetainedBrowserSourceV1(value:RetainedBrowserSourceV1,invocation:ScriptInvocation,control:ResourceLeaseControl){
 const scope=scopes.get(value);if(!scope||scope.invocation!==invocation)throw Error("Live retained browser source required");
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),facts=requireRetainedPlaygroundPreparationOverlayV1(invocation,scope.cut,scope.overlay,control);
 if(authority.original.buildMode!=="prototype"||!sameCallerCheckoutV1(authority.original,scope.workspace)||facts.workspace!==scope.workspace||facts.sourceRoot!==scope.cut.sourceRoot||facts.sourceDigest!==scope.cut.sourceDigest)throw Error("Exact retained prototype browser source required");
 return facts;
}

/** 🗺️ Reads only a selected singleton declaration from the already-held source without Cargo. */
export function requireRetainedBrowserSourcePlanV1(value:RetainedBrowserSourceV1,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:ReadonlySet<string>){
 const facts=requireRetainedBrowserSourceV1(value,invocation,control),scope=scopes.get(value)!;
 if(pluginIds.size!==1||[...pluginIds].some(id=>!scope.selected.has(id)))throw Error("Selected retained browser component required");
 return componentSnapshotPlanV1(scope.workspace,facts.sourceRoot,pluginIds,"prototype");
}

/** 🏭️ Verifies selected factory declarations against the live held browser source and its exact plan. */
export async function requireRetainedBrowserFactoryRostersV1(value:RetainedBrowserSourceV1,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:ReadonlySet<string>):Promise<readonly ComponentFactoryRosterV1[]>{
 const selected=new Set(pluginIds);if(!selected.size)throw Error("Selected retained browser components required");
 const plans=new Map([...selected].map(id=>[id,requireRetainedBrowserSourcePlanV1(value,invocation,control,new Set([id]))])),scope=scopes.get(value)!,facts=requireRetainedBrowserSourceV1(value,invocation,control);
 await recheckRetainedPlaygroundPreparationOverlayV1(invocation,scope.cut,scope.overlay,control);
 const rosters=componentSnapshotFactoryRostersV1(facts.sourceRoot,selected);
 for(const row of rosters){
  const plan=plans.get(row.plugin);if(!plan)throw Error("Selected retained factory required");
  await verifyFactoryShardManifestsV1(facts.sourceRoot,row.shards,runtimeParseTomlV1);
  const root=componentStageTargetV1(facts.sourceRoot,join(facts.sourceRoot,...row.owner.manifest.split("/")));
  if(root.pluginId!==row.plugin||root.packageName!==row.owner.name||plan.passes.length!==1||plan.passes[0]!.packages.length!==row.shards.length)throw Error("Exact retained factory catalog and plan required");
  for(const shard of row.shards){
   if(!plan.passes[0]!.packages.some(member=>member.name===shard.package&&resolve(member.manifest)===resolve(scope.workspace,shard.manifest)))throw Error("Exact retained factory plan member required");
   const target=componentStageTargetV1(facts.sourceRoot,join(facts.sourceRoot,...shard.manifest.split("/")));
   if(target.packageName!==shard.package||target.pluginId!==root.pluginId||target.packageId!==root.packageId||target.role!==root.role)throw Error("Exact retained factory source identity required");
  }
 }
 await recheckRetainedPlaygroundPreparationOverlayV1(invocation,scope.cut,scope.overlay,control);requireRetainedBrowserSourceV1(value,invocation,control);
 if(JSON.stringify(rosters)!==JSON.stringify(componentSnapshotFactoryRostersV1(facts.sourceRoot,selected)))throw Error("Retained factory declaration changed");
 return rosters;
}

/** 🪪️ Borrows a read-only browser source capability only while its exact cut and overlay are held. */
export async function withRetainedBrowserSourceV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,ids:readonly string[],body:(value:RetainedBrowserSourceV1)=>Promise<T>):Promise<T>{
 if(!ids.length||new Set(ids).size!==ids.length||typeof body!=="function")throw Error("Distinct retained browser components required");
 const token=Object.freeze({}) as RetainedBrowserSourceV1,scope:Scope={workspace,invocation,cut,overlay,selected:new Set(ids)};scopes.set(token,scope);
 try{requireRetainedBrowserSourceV1(token,invocation,control);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);const result=await body(token);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);requireRetainedBrowserSourceV1(token,invocation,control);return result;}finally{scopes.delete(token);}
}
