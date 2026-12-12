import {requireRetainedPlaygroundPreparationOverlayV1,recheckRetainedPlaygroundPreparationOverlayV1,type PlaygroundSourceCutV1,type PlaygroundSourceOverlayV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {componentSnapshotPlanV1} from "../🟦️.ts";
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

/** 🪪️ Borrows a read-only browser source capability only while its exact cut and overlay are held. */
export async function withRetainedBrowserSourceV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,ids:readonly string[],body:(value:RetainedBrowserSourceV1)=>Promise<T>):Promise<T>{
 if(!ids.length||new Set(ids).size!==ids.length||typeof body!=="function")throw Error("Distinct retained browser components required");
 const token=Object.freeze({}) as RetainedBrowserSourceV1,scope:Scope={workspace,invocation,cut,overlay,selected:new Set(ids)};scopes.set(token,scope);
 try{requireRetainedBrowserSourceV1(token,invocation,control);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);const result=await body(token);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);requireRetainedBrowserSourceV1(token,invocation,control);return result;}finally{scopes.delete(token);}
}
