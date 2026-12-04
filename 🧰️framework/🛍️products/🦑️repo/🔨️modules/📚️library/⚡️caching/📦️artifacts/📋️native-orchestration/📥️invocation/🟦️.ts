import{createRequire}from"node:module";

/** 📖️ The refusal texts load when a native caller is refused, never at startup: every entry that reads a caller stays inside its module budget. */
const refuseCachingV1=(...input:Parameters<typeof import("../../../📖️texts/🟦️.ts").refuseCachingV1>):ReturnType<typeof import("../../../📖️texts/🟦️.ts").refuseCachingV1>=>(createRequire(import.meta.url)("../../../📖️texts/🟦️.ts") as typeof import("../../../📖️texts/🟦️.ts")).refuseCachingV1(...input);
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import workspaceSchema from "./🧬️schema/📥️workspace.json" with { type: "json" };
import cargoExecutionSchemaV1 from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️execution/🧬️schema/🔣️json/🟦️.ts";
import type {CargoExecutionBackendV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️execution/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import serviceSchema from "../../../🕸️graph/🏁️startup/🧬️lifetime/🧬️schema/🔣️.json" with { type: "json" };
import callerSchema from "../../../🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/📥️native-caller.json" with { type: "json" };
import buildCallerSchema from "../../../../🏗️build/🧬️schema/📥️caller.json" with { type: "json" };
import {resolve} from "node:path";
import {sameCheckoutRootsV1} from "./🧊️frozen-origin/🟦️.ts";
import {checkScriptInvocation,advanceScriptInvocation,scriptResourceProcessEnvironmentV1,requireIssuedResourceControlInvocationV1,createRenewableIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {progressDeadlinePolicyV1,type ProgressDeadlinePolicyV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {OwnedCommandOptions} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";

/** 📥️ Declares the actual native caller's selected command and finite child authority. */
export interface NativeOwnerCapabilities {
  readonly version: 1;
  readonly buildMode:"prototype"|"release";
  readonly repositoryRoot: string;
  readonly codeRoot: string;
  readonly sourceRoot?: string;
  readonly originalRoot?: string;
  readonly artifactDirectory: string;
  readonly command: Readonly<{ kind: "native-owner-command"; manifest: string; workingDirectory: string; program: string; arguments: readonly string[] }>;
  readonly transport: Readonly<{ maximumBytes: number; maximumLines: number }>;
  readonly child: Readonly<{ maximumElapsedMilliseconds: number; idleMilliseconds?: number }>;
  readonly network: Readonly<{ offline: boolean }>;
  readonly cargoExecutionBackend?:CargoExecutionBackendV1;
}

/** 🔐️ Refuses missing caller grants before native input or child acquisition. */
export function readNativeOwnerCapabilities(value: unknown): NativeOwnerCapabilities {
  if (validateJsonSchemaSubset(schema, value,schema,[cargoExecutionSchemaV1]).length) throw Error("Original native caller capabilities required");
  return value as NativeOwnerCapabilities;
}

/** 🧭️ Receives the existing closed build orchestration caller without issuing replacement authority. */
export interface NativeOrchestrationCallerV1 {
 readonly tool?:"nx"|"bazel";
 readonly workspaceRoot:string;
 readonly codeRoot:string;
 readonly sourceRoot?:string;
 readonly originalRoot?:string;
 readonly artifacts?:string;
 readonly buildMode:"prototype"|"release";
 readonly arguments:readonly string[];
 readonly selection:readonly string[];
 readonly launches?:readonly (readonly string[])[];
 readonly native:Readonly<{artifactDirectory:string;transport:NativeOwnerCapabilities["transport"];child:NativeOwnerCapabilities["child"];network:NativeOwnerCapabilities["network"]}>;
}
/** 🧲️ Projects either current native role while retaining its exact declared capabilities. */
export function readNativeCallerAuthorityV1(value:unknown):Readonly<{role:"native-owner-command"|"build-orchestration";repositoryRoot:string;originalRoot:string;codeRoot:string;sourceRoot:string;artifactDirectory:string;transport:NativeOwnerCapabilities["transport"];child:NativeOwnerCapabilities["child"];network:NativeOwnerCapabilities["network"];original:NativeOwnerCapabilities|NativeOrchestrationCallerV1}>{
 if(value&&typeof value==="object"&&"native" in value){
  const refusals=validateJsonSchemaSubset(value&&typeof value==="object"&&"tool" in value?buildCallerSchema:callerSchema,value);if(refusals.length)throw Error("Original native caller capabilities required: "+refusals.slice(0,4).join("; "));
  const caller=value as NativeOrchestrationCallerV1;return{role:"build-orchestration",repositoryRoot:caller.workspaceRoot,originalRoot:declaredOriginalRootV1(caller.workspaceRoot,caller.originalRoot),codeRoot:caller.codeRoot,sourceRoot:caller.sourceRoot??caller.workspaceRoot,...caller.native,original:caller};
 }
 const caller=readNativeOwnerCapabilities(value);return{role:"native-owner-command",repositoryRoot:caller.repositoryRoot,originalRoot:declaredOriginalRootV1(caller.repositoryRoot,caller.originalRoot),codeRoot:caller.codeRoot,sourceRoot:caller.sourceRoot??caller.repositoryRoot,artifactDirectory:caller.artifactDirectory,transport:caller.transport,child:caller.child,network:caller.network,original:caller};
}
/** 🏠️ Reads the repository root of any admitted caller principal: a workspace command, a native owner command, the build orchestration, or the finite Nx daemon service that names its repository itself and holds no native grants. */
export function callerRepositoryRootV1(value:unknown):string{
 if(!validateJsonSchemaSubset(workspaceSchema,value).length){
  const root=(value as{workspaceRoot:string}).workspaceRoot;if(resolve(root)!==root)throw Error("Original workspace root required");return root;
 }
 if(value&&typeof value==="object"&&(value as{kind?:unknown}).kind==="nx-daemon-service"){
  const refusals=validateJsonSchemaSubset(serviceSchema.$defs.ServiceCapabilities,value);if(refusals.length)throw Error("Original Nx daemon service capabilities required: "+refusals.slice(0,4).join("; "));
  return (value as{repositoryRoot:string}).repositoryRoot;
 }
 return readNativeCallerAuthorityV1(value).repositoryRoot;
}
/** 🧊️ Reads the original checkout the caller's repository root is a frozen command snapshot of: the issuer names it from the verified snapshot receipt of its own environment, and it is the repository root itself when the caller runs live. Every check that must not depend on the environment of the process it runs in (a resident service, a slice worker) takes the identity from here. */
export function callerOriginalRootV1(value:unknown):string{
 return declaredOriginalRootV1(callerRepositoryRootV1(value),value&&typeof value==="object"?(value as{originalRoot?:unknown}).originalRoot:undefined);
}
/** 🧊️ The issued original checkout of a caller whose repository root is `root`: `root` itself when none is declared, else the declared absolute path. */
function declaredOriginalRootV1(root:string,declared:unknown):string{
 if(declared===undefined)return root;
 if(typeof declared!=="string"||resolve(declared)!==declared)throw Error("Original workspace root required");
 return declared;
}
/** 🪞️ Whether `path` is the checkout of the caller: its issued repository root (command snapshot or live checkout) or the original checkout that snapshot copies, read from the issued capabilities and never from the environment. The single law behind every "this workspace belongs to the caller" check; foreign checkouts, parents and paths below the root are refused. */
export function sameCallerCheckoutV1(value:unknown,path:string):boolean{return sameCheckoutRootsV1({root:callerRepositoryRootV1(value),original:callerOriginalRootV1(value)},path);}
/** 🚧️ Refuses a workspace that is neither the repository root of the issued native caller nor the original checkout it names, and says all three paths in the language of the reader. */
export function requireNativeCallerCheckoutV1(authority:ReturnType<typeof readNativeCallerAuthorityV1>,workspace:string,key:"orchestration.caller-repository-root-refused"|"orchestration.cargo-network-workspace-refused"|"orchestration.native-transpile-workspace-refused"):void{
 if(sameCallerCheckoutV1(authority.original,workspace))return;
 const values={workspace,repositoryRoot:authority.repositoryRoot,originalRoot:authority.originalRoot};
 throw {
  "orchestration.caller-repository-root-refused":()=>refuseCachingV1("refused","orchestration.caller-repository-root-refused",values),
  "orchestration.cargo-network-workspace-refused":()=>refuseCachingV1("refused","orchestration.cargo-network-workspace-refused",values),
  "orchestration.native-transpile-workspace-refused":()=>refuseCachingV1("refused","orchestration.native-transpile-workspace-refused",values)
 }[key]();
}
/** ⏳️ Turns the declared native child grant into its idle window and nonrenewable maximum: the child is stopped after the idle window without observable progress, never later than the grant. */
export function nativeChildDeadlinePolicyV1(child:NativeOwnerCapabilities["child"],environment:Readonly<Record<string,string|undefined>>=process.env):ProgressDeadlinePolicyV1{return progressDeadlinePolicyV1("native-child",0,environment,{maximumMilliseconds:child.maximumElapsedMilliseconds,...(child.idleMilliseconds===undefined?{}:{idleMilliseconds:child.idleMilliseconds})});}
/** 🎛️ Carries the sole original native operation through bounded children and awaited queued custody. */
export interface NativeCallerPhaseV1 {
 readonly authority:ReturnType<typeof readNativeCallerAuthorityV1>;
 readonly leaseControl:ResourceLeaseControl;
 budget():number;
 advance(command:string):Promise<void>;
 options(environment:Readonly<Record<string,string|undefined>>):OwnedCommandOptions;
}
/** 💻️ Intersects the explicitly declared finite native child grant with the unchanged original caller. */
export function nativeCallerPhaseV1(invocation:ScriptInvocation,root:string,parent:ResourceLeaseControl):NativeCallerPhaseV1{
 requireIssuedResourceControlInvocationV1(parent,invocation);checkScriptInvocation(invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities);
 requireNativeCallerCheckoutV1(authority,root,"orchestration.caller-repository-root-refused");
 const leaseControl=createRenewableIssuedResourceControlV1(parent,nativeChildDeadlinePolicyV1(authority.child),0),budget=():number=>{requireIssuedResourceControlInvocationV1(leaseControl,invocation);const remaining=leaseControl.remainingMilliseconds();if(remaining===null||remaining<=0)throw refuseCachingV1("cancelled","orchestration.child-deadline-exhausted");return Math.ceil(remaining);};
 const advance=async(command:string):Promise<void>=>{budget();await advanceScriptInvocation(invocation,command,"running");budget();};
 return Object.freeze({authority,leaseControl,budget,advance,options:(environment:Readonly<Record<string,string|undefined>>)=>{budget();return{signal:leaseControl.signal,output:authority.transport,env:scriptResourceProcessEnvironmentV1(leaseControl,{...environment,CARGO_NET_OFFLINE:String(authority.network.offline),CARGO_TARGET_DIR:authority.artifactDirectory}),onProgress:advance};}});
}
