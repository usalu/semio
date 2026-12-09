import executionPolicy from "../🔣️policy.json" with { type: "json" };
import nativeSchema from "../📥️invocation/🧬️schema/🔣️.json" with { type: "json" };
import type {NativeOwnerCapabilities} from "../📥️invocation/🟦️.ts";
import callerSchema from "../../../🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/📥️native-caller.json" with { type: "json" };
import {canonicalArchitectureEnvironment} from "../../../🦀️cargo/🌿️environment/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readScriptProcessEnvelope,scriptProcessEnvironment,type ScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {resolve} from "node:path";
import {frozenOriginOfV1,machineRootOfV1,sameWorkspaceCheckoutV1} from "../📥️invocation/🧊️frozen-origin/🟨️.mjs";

/** 📥️ Issues resources for the actual selected Nx child while retaining the original request and deadline. */
export function nativeNxChildEnvironmentV1(root:string,envelope:ScriptProcessEnvelope,selected:readonly string[],environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 const original=readScriptProcessEnvelope(envelope,Date.now()),requested=original.capabilities as {workspaceRoot?:unknown;arguments?:unknown;native?:unknown;selection?:unknown;buildMode?:unknown};
 if(requested.native===undefined){const result=scriptProcessEnvironment(original,environment);delete result.SEMIO_SCRIPT_CAPABILITIES;return result;}
 if(typeof requested.workspaceRoot!=="string"||!sameWorkspaceCheckoutV1(requested as {workspaceRoot:string;originalRoot?:string},root)||!Array.isArray(requested.arguments)||requested.arguments[0]!=="nx"||requested.arguments.some(argument=>typeof argument!=="string"))throw Error("Original Nx caller request required");
 if(validateJsonSchemaSubset(callerSchema,requested).length||JSON.stringify(requested.selection)!==JSON.stringify(["nx",...selected]))throw Error("Original selected Nx native caller required");
 if(environment.SEMIO_BUILD_MODE!==undefined&&environment.SEMIO_BUILD_MODE!==requested.buildMode)throw Error("Original Nx build mode changed");
 const canonical=canonicalArchitectureEnvironment(machineRootOfV1(requested as {workspaceRoot:string;originalRoot?:string}),{...environment,SEMIO_BUILD_MODE:String(requested.buildMode)}),offline=canonical.CARGO_NET_OFFLINE??"false";
 if(offline!=="true"&&offline!=="false")throw Error("Original Cargo network selection refused");
 const resources=requested.native;
 if(validateJsonSchemaSubset(callerSchema.properties.native,resources).length)throw Error("Original Nx native resources refused");
 const native=resources as {artifactDirectory:string;transport:object;child:object;network:{offline:boolean}};
 if(resolve(machineRootOfV1(requested as {workspaceRoot:string;originalRoot?:string}),native.artifactDirectory)!==canonical.CARGO_TARGET_DIR||String(native.network.offline)!==offline)throw Error("Original Nx artifact or network selection changed: artifacts "+resolve(machineRootOfV1(requested as {workspaceRoot:string;originalRoot?:string}),native.artifactDirectory)+" against "+canonical.CARGO_TARGET_DIR+" under "+root+", offline "+String(native.network.offline)+" against "+offline);
 const capabilities=requested;
 if(validateJsonSchemaSubset(callerSchema,capabilities).length)throw Error("Selected Nx native caller refused");
 const result=scriptProcessEnvironment({...original,capabilities},{...canonical,CARGO_NET_OFFLINE:offline});
 delete result.SEMIO_SCRIPT_CAPABILITIES;
 return result;
}

/** 🏛️ Declares production resources and the original bootstrap's finite child command set before launch. */
export interface NativeNxCallerCapabilitiesV1 {
 readonly workspaceRoot:string;
 readonly codeRoot:string;
 readonly originalRoot?:string;
 readonly arguments:readonly string[];
 readonly selection:readonly string[];
 readonly buildMode:"prototype"|"release";
 readonly native:Readonly<{artifactDirectory:string;transport:NativeOwnerCapabilities["transport"];child:NativeOwnerCapabilities["child"];network:NativeOwnerCapabilities["network"]}>;
 readonly launches?:readonly (readonly string[])[];
}

/** 🏗️ Issues genuine configured resources only for a newly owned outer Nx invocation. */
export function createNativeNxCallerCapabilitiesV1(root:string,arguments_:readonly string[],selected:readonly string[],environment:Readonly<Record<string,string|undefined>>,launches:readonly (readonly string[])[]=[selected]):NativeNxCallerCapabilitiesV1{
 if(validateJsonSchemaSubset(nativeSchema.$defs.NativeOwnerExecutionPolicyV1,executionPolicy).length)throw Error("Production native execution policy refused");
 const original=frozenOriginOfV1(root,environment),canonical=canonicalArchitectureEnvironment(original??root,environment),offline=canonical.CARGO_NET_OFFLINE??"false";
 if(offline!=="true"&&offline!=="false")throw Error("Original Cargo network selection refused");
 const buildMode=environment.SEMIO_BUILD_MODE??"prototype";
 const capabilities={workspaceRoot:resolve(root),codeRoot:resolve(root),...original===undefined||original===resolve(root)?{}:{originalRoot:original},arguments:[...arguments_],selection:["nx",...selected],buildMode:buildMode as "prototype"|"release",native:{artifactDirectory:canonical.CARGO_TARGET_DIR!,transport:executionPolicy.transport,child:executionPolicy.child,network:{offline:offline==="true"}},launches:launches.map(args=>["nx",...args])};
 if(arguments_[0]!=="nx"||validateJsonSchemaSubset(callerSchema,capabilities).length||!capabilities.launches.some(args=>JSON.stringify(args)===JSON.stringify(capabilities.selection)))throw Error("Original bootstrap launch declaration refused");
 return capabilities;
}

/** 🔑️ Selects only an already declared child while retaining original resources, request and deadline. */
export function issueSelectedNxCallerEnvelopeV1(root:string,envelope:ScriptProcessEnvelope,selected:readonly string[]):ScriptProcessEnvelope{
 const original=readScriptProcessEnvelope(envelope,Date.now()),capabilities=original.capabilities as unknown as NativeNxCallerCapabilitiesV1;
 if(capabilities.native===undefined)return original;
 if(validateJsonSchemaSubset(callerSchema,capabilities).length||!sameWorkspaceCheckoutV1(capabilities,root)||capabilities.arguments[0]!=="nx")throw Error("Original Nx launch authority refused");
 const selection=["nx",...selected];
 if(JSON.stringify(capabilities.selection)===JSON.stringify(selection))return original;
 if(!capabilities.launches?.some(args=>JSON.stringify(args)===JSON.stringify(selection)))throw Error("Undeclared Nx child selection refused");
 return {...original,capabilities:{...original.capabilities,selection}};
}
