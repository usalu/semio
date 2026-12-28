import type { NativeBuildCallerCapabilitiesV1 } from "./📋️contract/🟦️.ts";
import authoringSchema from "../🧬️schema/📥️authoring.json" with { type: "json" };
import schema from "../🧬️schema/📥️caller.json" with { type: "json" };
import nativeSchema from "../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json" with { type: "json" };
import executionPolicy from "../../⚡️caching/📦️artifacts/📋️native-orchestration/🔣️policy.json" with { type: "json" };
import { canonicalArchitectureEnvironment } from "../../⚡️caching/🦀️cargo/🌿️environment/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { resolve } from "node:path";
import {frozenOriginOfV1,machineRootOfV1} from "../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟦️.ts";
import {snapshotSiteSelectionV1,SNAPSHOT_SITE_GRANT_ENVIRONMENT_V1} from "../📸️snapshot/🪪️site-grant/🟦️.ts";
import {snapshotFlowCallerReferenceV1,SNAPSHOT_FLOW_GRANT_ENVIRONMENT_V1} from "../📸️snapshot/🪪️flow-grant/📥️reference/🟦️.ts";

/** 🔎️ Reports bounded schema diagnostics without serializing caller capabilities. */
function nativeCapabilityRefusalV1(label:string,errors:readonly string[]):Error {
 const details=errors.slice(0,8).map(error=>error.slice(0,256)).join("; "),remaining=errors.length>8?"; additional schema errors omitted":"";
 return Error(label+": "+details+remaining);
}

/** 🎟️ Creates the configured native grant before the build process envelope is issued. */
export function createNativeBuildCallerCapabilitiesV1(root:string,args:readonly string[],tool:string,environment:NodeJS.ProcessEnv):NativeBuildCallerCapabilitiesV1 {
  const policyErrors=validateJsonSchemaSubset(nativeSchema.$defs.NativeOwnerExecutionPolicyV1,executionPolicy);if(policyErrors.length)throw nativeCapabilityRefusalV1("Build native execution policy refused",policyErrors);
  const original=frozenOriginOfV1(root,environment),canonical=canonicalArchitectureEnvironment(original??root,environment),offline=canonical.CARGO_NET_OFFLINE??"false";
  if(!["true","false"].includes(offline))throw Error("Build native network selection refused");
  const selection=["repo",...args],site=snapshotSiteSelectionV1(selection),holder=environment[SNAPSHOT_SITE_GRANT_ENVIRONMENT_V1],siteSourceGrant=original!==undefined&&original!==resolve(root)&&environment.SEMIO_BUILD_MODE==="release"&&site&&holder&&/^[a-f0-9]{32}$/u.test(holder)?{version:1 as const,holder,target:site.target}:undefined;
  const flowSourceGrant=snapshotFlowCallerReferenceV1(resolve(root),original,selection,environment.SEMIO_BUILD_MODE??"prototype",environment[SNAPSHOT_FLOW_GRANT_ENVIRONMENT_V1]);
  const capabilities={tool,workspaceRoot:resolve(root),codeRoot:resolve(root),...original===undefined||original===resolve(root)?{}:{originalRoot:original},arguments:selection,selection,buildMode:(environment.SEMIO_BUILD_MODE??"prototype") as "prototype"|"release",native:{artifactDirectory:canonical.CARGO_TARGET_DIR!,transport:executionPolicy.transport,child:executionPolicy.child,network:{offline:offline==="true"}},launches:[selection],...siteSourceGrant?{siteSourceGrant}:{},...flowSourceGrant?{flowSourceGrant}:{}};
  const issues=validateJsonSchemaSubset(schema,capabilities);if(issues.length)throw nativeCapabilityRefusalV1("Build native caller capabilities refused",issues);
  return capabilities;
}

/** 📝️ Admits explicit editor resource grants before an original process envelope is created. */
export function readBuildAuthoringCapabilitiesV1(root:string,args:readonly string[],tool:string,value:unknown,environment:NodeJS.ProcessEnv={}):NativeBuildCallerCapabilitiesV1 {
  if(validateJsonSchemaSubset(authoringSchema,value).length)throw Error("Build authoring capabilities refused");
  const declared=value as NativeBuildCallerCapabilitiesV1,request=["repo",...args],workspaceRoot=resolve(root);
  if(resolve(workspaceRoot,declared.workspaceRoot)!==workspaceRoot||resolve(workspaceRoot,declared.codeRoot)!==workspaceRoot||declared.tool!==undefined&&declared.tool!==tool||JSON.stringify(declared.arguments)!==JSON.stringify(request)||JSON.stringify(declared.selection)!==JSON.stringify(request)||!declared.launches.some(launch=>JSON.stringify(launch)===JSON.stringify(request)))throw Error("Original authored build request changed");
  const original=frozenOriginOfV1(workspaceRoot,environment),capabilities={...declared,tool,workspaceRoot,codeRoot:workspaceRoot,...original===undefined||original===workspaceRoot?{}:{originalRoot:original},native:{...declared.native,artifactDirectory:resolve(original??workspaceRoot,declared.native.artifactDirectory)}};
  if(validateJsonSchemaSubset(schema,capabilities).length)throw Error("Initial build caller capabilities refused");
  return capabilities;
}

export {buildExecutionArgumentsV1,issueBuildTaskEnvironmentV1} from "./🎫️task/🟦️.ts";
export {readOwnedBuildInvocationV1} from "./🪪️owned/🟦️.ts";

