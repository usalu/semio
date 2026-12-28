import type { NativeBuildCallerCapabilitiesV1 } from "../📋️contract/🟦️.ts";
import {declaredCapabilitiesV1} from "../🛰️service/🟦️.ts";
import schema from "../../🧬️schema/📥️caller.json" with { type: "json" };
import nativeSchema from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json" with { type: "json" };
import { canonicalArchitectureEnvironment } from "../../../⚡️caching/🦀️cargo/🌿️environment/🟦️.ts";
import {readNativeOwnerCapabilities } from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import type { NativeOwnerCapabilities } from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { readIssuedScriptProcessEnvelopeV1, scriptProcessEnvironment, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { BuildExecutionV1 } from "../../🕸️graph/📋️model/🟦️.ts";
import { resolve } from "node:path";
import {createRequire} from "node:module";
import {machineRootOfV1,sameWorkspaceCheckoutV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟨️.mjs";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🪶️ Loads the Cargo execution contract only when a native owner command asks for it, so no other command pays for the Cargo test harness, its sandbox and the native build storage. */
const issueCargoExecutionBackendV1=(...call:Parameters<typeof import("../../../🏃️process/🦀️cargo/🏃️execution/🟦️.ts").issueRepositoryCargoExecutionBackendV1>)=>(createRequire(import.meta.url)("../../../🏃️process/🦀️cargo/🏃️execution/🟦️.ts") as typeof import("../../../🏃️process/🦀️cargo/🏃️execution/🟦️.ts")).issueRepositoryCargoExecutionBackendV1(...call);

/** 📤️ Combines declared literal defaults with this caller's original task arguments. */
export function buildExecutionArgumentsV1(execution:BuildExecutionV1,args:readonly string[]):string[] {
  if(execution.forwardAllArgs===false)return [];
  const defaults=execution.args??[];
  if(!Array.isArray(defaults)||defaults.some(argument=>typeof argument!=="string"))throw refuseBuildV1("invalid","caller.build-execution-arguments-must-be-literal-strings");
  return [...defaults,...args];
}

/** 🔑️ Issues one inferred native command from the selected graph's original orchestration resources. */
export function issueBuildTaskEnvironmentV1(root:string,invocation:ScriptInvocation,execution:BuildExecutionV1,args:readonly string[],environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv {
 return buildTaskEnvironmentV1(root,invocation,execution,args,environment);
}

export function buildTaskEnvironmentV1(root:string,invocation:ScriptInvocation,execution:BuildExecutionV1,args:readonly string[],environment:NodeJS.ProcessEnv,orchestration?:object):NodeJS.ProcessEnv {
  readIssuedScriptProcessEnvelopeV1(invocation);
  const capabilities=declaredCapabilitiesV1(invocation.capabilities as NativeBuildCallerCapabilitiesV1);
  if(validateJsonSchemaSubset(schema,capabilities).length||!sameWorkspaceCheckoutV1(capabilities,root))throw refuseBuildV1("invalid","caller.original-build-caller-authority-required");
  const canonical=canonicalArchitectureEnvironment(machineRootOfV1(capabilities),{...environment,SEMIO_BUILD_MODE:capabilities.buildMode,CARGO_NET_OFFLINE:String(capabilities.native.network.offline)});
  if(resolve(capabilities.native.artifactDirectory)!==canonical.CARGO_TARGET_DIR)throw refuseBuildV1("failed","caller.build-native-artifact-authority-changed");
  const request=execution.nativeOwnerCommand,effective=buildExecutionArgumentsV1(execution,args);
  const {siteSourceGrant:_,flowSourceGrant:__,flowTask:___,flowPrerequisite:____,graphReadProof:_____,producerSourceGrant:______,producerTask:_______,staticPrerequisites:________,...unscoped}=capabilities;
  let selected:object=unscoped;
  if(orchestration!==undefined){if(request!==undefined)throw refuseBuildV1("invalid","caller.native-commands-cannot-receive-orchestration-authority");selected=orchestration;}
  if(request!==undefined){
    if(validateJsonSchemaSubset(nativeSchema.properties.command,request).length)throw refuseBuildV1("invalid","caller.discovered-native-build-command-required");
    const declared=request as NativeOwnerCapabilities["command"],command={...declared,arguments:[...declared.arguments,...effective]},cargoExecutionBackend=issueCargoExecutionBackendV1(root,command,capabilities.native.transport);
    selected=readNativeOwnerCapabilities({version:1,buildMode:capabilities.buildMode,repositoryRoot:root,...capabilities.originalRoot===undefined||capabilities.originalRoot===root?{}:{originalRoot:capabilities.originalRoot},codeRoot:capabilities.codeRoot,artifactDirectory:capabilities.native.artifactDirectory,command,transport:capabilities.native.transport,child:capabilities.native.child,network:capabilities.native.network,...(cargoExecutionBackend?{cargoExecutionBackend}:{})});
  }
  const result=scriptProcessEnvironment({...readIssuedScriptProcessEnvelopeV1(invocation),capabilities:selected},{...canonical,SEMIO_BUILD_TOOL:capabilities.tool,SEMIO_WORKSPACE_ROOT:root});
  delete result.SEMIO_SCRIPT_CAPABILITIES;
  delete result.SEMIO_SITE_SOURCE_LANE_GRANT;
  delete result.SEMIO_FLOW_GENERATION_GRANT;
  if(orchestration===undefined)delete result.SEMIO_BUILD_GENERATION_PIN;
  if(execution.ownerArguments)result.SEMIO_OWNER_ARGUMENTS=JSON.stringify({version:1,arguments:effective});
  return result;
}
