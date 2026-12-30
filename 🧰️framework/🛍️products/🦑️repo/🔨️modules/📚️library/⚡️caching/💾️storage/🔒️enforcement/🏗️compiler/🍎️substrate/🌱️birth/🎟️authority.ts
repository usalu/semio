import {readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {isMcpDarwinBirthCallerV1} from "./🎟️mcp.ts";
import {isCompilerLaneDemandV1,isRustPartitionSetupV1} from "../../../../../../🏗️build/🧰️tool-setup/🎯️role-scope/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🪪️ Resolves the canonical repository root held by the original Darwin tools setup invocation. */
export function requireDarwinRustBirthAuthorityV1(invocation:ScriptInvocation,control:ResourceLeaseControl):string{
 requireIssuedResourceControlInvocationV1(control,invocation);
 const authority=readNativeCallerAuthorityV1(readIssuedScriptProcessEnvelopeV1(invocation).capabilities);
 if(process.platform!=="darwin"||authority.role!=="build-orchestration"||!("arguments"in authority.original)||!((words=>isRustPartitionSetupV1(words)||isCompilerLaneDemandV1(words))(authority.original.arguments[0]==="repo"?authority.original.arguments.slice(1):authority.original.arguments)||(authority.original.launches!==undefined&&isMcpDarwinBirthCallerV1({...authority.original,launches:authority.original.launches},authority.repositoryRoot,authority.originalRoot))))
  throw Error("Exact Darwin Rust partition setup authority required");
 return authority.repositoryRoot;
}

/** 🔎️ Tells whether the original command may birth the Darwin compiler lane, instead of refusing inside the birth. */
export function darwinRustBirthAuthorizedV1(invocation:ScriptInvocation,control:ResourceLeaseControl):boolean{
 try{requireDarwinRustBirthAuthorityV1(invocation,control);return true;}catch{return false;}
}
