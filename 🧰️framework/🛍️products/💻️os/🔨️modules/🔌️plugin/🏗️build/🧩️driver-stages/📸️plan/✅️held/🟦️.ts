import {isAbsolute,join,relative,sep} from "node:path";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {isRetainedPlaygroundSourceCutV1,requireOwnedPlaygroundSourceCutV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {requireHeldCargoPreparationV1,requirePendingCargoPreparationBatchV1,requireCompletedCargoPreparationBatchV1,type HeldCargoPreparationV1,type CargoPreparationBatchV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts";
import {cargoPreparationInputV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts";
import {assertCargoPreparationCutBytesV1,assertCargoPreparationCutInputsV1,assertCargoPreparationCutObservationsV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️cut/🟦️.ts";
import {componentSnapshotPlanV1,independentComponentSelectionsV1} from "../🟦️.ts";
import {concurrentEditV1,ConcurrentEditErrorV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";

declare const preparedCutBrand:unique symbol;
export type PreparedComponentCutV1=Readonly<{readonly [preparedCutBrand]:true}>;
type Scope=Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;cut:unknown;held:readonly HeldCargoPreparationV1[];batch?:CargoPreparationBatchV1;sealed?:true;rows?:readonly ReturnType<typeof requireHeldCargoPreparationV1>[];expected:readonly string[];declarations:readonly string[];plugins:readonly string[];workspace:string}>;
const scopes=new WeakMap<object,Scope>();
const key=(manifest:string,packages:readonly string[])=>JSON.stringify([manifest,[...packages].sort()]);
function check(scope:Scope,invocation:ScriptInvocation,control:ResourceLeaseControl){
 if(scope.invocation!==invocation)throw Error("Exact prepared component Original required");requireIssuedResourceControlRefinementV1(scope.control,control);const cut=requireOwnedPlaygroundSourceCutV1(invocation,scope.cut),rows=scope.sealed?scope.rows!:scope.batch?(requireCompletedCargoPreparationBatchV1(scope.batch,control),scope.rows!):scope.held.map(value=>requireHeldCargoPreparationV1(value,control));if(rows.some(row=>row.root!==scope.workspace)||JSON.stringify(rows.map(row=>key(row.manifest,row.packages)).sort())!==JSON.stringify(scope.expected))throw Error("Complete held component preparation set required");try{for(const row of rows){const local=relative(scope.workspace,row.lock.path);if(isAbsolute(local)||local===".."||local.startsWith(".."+sep)||!row.lock.sha256)throw Error("Actual prepared lock required");if(cargoPreparationInputV1(cut.sourceRoot,join(cut.sourceRoot,local),"file").sha256!==row.lock.sha256)throw concurrentEditV1("bytes",row.lock.path,"Prepared lock differs from captured cut","build");assertCargoPreparationCutInputsV1(scope.workspace,cut.sourceRoot,row.inputs);assertCargoPreparationCutObservationsV1(scope.workspace,cut.sourceRoot,row.observations);assertCargoPreparationCutBytesV1(scope.workspace,cut.sourceRoot,row.recipes);}}catch(error){if(error instanceof ConcurrentEditErrorV1&&isRetainedPlaygroundSourceCutV1(invocation,cut))throw Error(`Retained playground source differs from held preparation: ${error.message}`);throw error;}return cut;
}
/** 🪪️ Requires the exact live component preparation and source-cut scopes. */
export function requirePreparedComponentCutV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl){if(!value||typeof value!=="object")throw Error("Live prepared component cut required");const scope=scopes.get(value);if(!scope)throw Error("Live prepared component cut required");return check(scope,invocation,control);}
/** 🎯️ Requires an exact declared component package of the prepared source plan. */
export function requirePreparedComponentCutDeclarationV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,manifest:string,packageName:string):void{requirePreparedComponentCutV1(value,invocation,control);const scope=scopes.get(value as object)!;if(!scope.declarations.includes(JSON.stringify([manifest,packageName])))throw Error("Prepared component declaration required");}
/** 🧭️ Projects a selected subset and verifies its prepared declarations. */
function projectPreparedComponentCutPlanV1(scope:Scope,cut:ReturnType<typeof requirePreparedComponentCutV1>,invocation:ScriptInvocation,pluginIds:ReadonlySet<string>){
 const selection=new Set(pluginIds);
 if(!selection.size||[...selection].some(id=>!scope.plugins.includes(id)))throw Error("Selected prepared components required");
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),plan=componentSnapshotPlanV1(scope.workspace,cut.sourceRoot,selection,authority.original.buildMode);
 for(const pass of plan.passes)for(const row of pass.packages)if(!scope.declarations.includes(JSON.stringify([row.manifest,row.name])))throw Error("Prepared component declaration required");
 return plan;
}
/** 🗺️ Reconstructs a nonempty selected subset of the component plan authorized by the prepared cut. */
export function requirePreparedComponentCutPlanV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:ReadonlySet<string>){
 const cut=requirePreparedComponentCutV1(value,invocation,control);
 return projectPreparedComponentCutPlanV1(scopes.get(value as object)!,cut,invocation,pluginIds);
}
/** 🧩️ Checks the held cut once and synchronously projects its independent selections in pass order. */
export function requirePreparedIndependentComponentSelectionsV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:ReadonlySet<string>):readonly ReadonlySet<string>[] {
 const cut=requirePreparedComponentCutV1(value,invocation,control),scope=scopes.get(value as object)!;
 return independentComponentSelectionsV1(pluginIds,ids=>projectPreparedComponentCutPlanV1(scope,cut,invocation,ids));
}
/** 🔏️ Binds the complete selected cut plan to its actual held owner preparations. */
export async function withPreparedComponentCutV1<T>(invocation:ScriptInvocation,cut:unknown,control:ResourceLeaseControl,held:readonly HeldCargoPreparationV1[],pluginIds:ReadonlySet<string>,body:(proof:PreparedComponentCutV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities),source=requireOwnedPlaygroundSourceCutV1(invocation,cut);if(!pluginIds.size||typeof body!=="function")throw Error("Selected component cut required");const plan=componentSnapshotPlanV1(authority.repositoryRoot,source.sourceRoot,pluginIds,authority.original.buildMode),expected=plan.passes.map(pass=>key(relative(authority.repositoryRoot,pass.manifest).split(sep).join("/"),pass.packages.map(row=>row.name))).sort();const declarations=plan.passes.flatMap(pass=>pass.packages.map(row=>JSON.stringify([row.manifest,row.name])));const scope:Scope={invocation,control,cut,held:[...held],expected,declarations,plugins:Object.freeze([...pluginIds].sort()),workspace:authority.repositoryRoot};check(scope,invocation,control);const proof=Object.freeze({}) as PreparedComponentCutV1;scopes.set(proof,scope);try{const result=await body(proof);check(scope,invocation,control);return result;}finally{scopes.delete(proof);}
}

declare const pendingBrand:unique symbol;
export type PendingPreparedComponentCutV1=Readonly<{readonly [pendingBrand]:true}>;
const pending=new WeakMap<object,Scope>();
/** ⏳️ Captures a non-authorizing pending proof inside the exact held batch. */
export async function prepareComponentCutSealV1(invocation:ScriptInvocation,cut:unknown,control:ResourceLeaseControl,held:readonly HeldCargoPreparationV1[],batch:CargoPreparationBatchV1,pluginIds:ReadonlySet<string>):Promise<PendingPreparedComponentCutV1>{
 requirePendingCargoPreparationBatchV1(batch,held,control);let result:PendingPreparedComponentCutV1|undefined;await withPreparedComponentCutV1(invocation,cut,control,held,pluginIds,async proof=>{const scope=scopes.get(proof)!,rows=held.map(item=>requireHeldCargoPreparationV1(item,control));result=Object.freeze({}) as PendingPreparedComponentCutV1;pending.set(result,{...scope,held:[],batch,rows});});return result!;
}
/** 🔐️ Activates pending proof only after its complete batch has released its lease. */
export function sealPreparedComponentCutV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl,retainedControl:ResourceLeaseControl=control):PreparedComponentCutV1{if(!value||typeof value!=="object")throw Error("Pending component cut required");const scope=pending.get(value);if(!scope)throw Error("Pending component cut required");requireIssuedResourceControlInvocationV1(retainedControl,invocation);requireIssuedResourceControlRefinementV1(retainedControl,control);check(scope,invocation,control);pending.delete(value);const proof=Object.freeze({}) as PreparedComponentCutV1;scopes.set(proof,{...scope,control:retainedControl,sealed:true});return proof;}
