import {checkResourceLeaseControl, type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireIssuedResourceControlInvocationV1, type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {message,projectionExecutableV1,sendProjection} from "../../🔍️projection/👓️reader/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

const policy=schema.definitions.Protocol.const;
export const authoredOwnerTextBytesV1=schema.definitions.Text.maxLength;
type Request=Readonly<{owner:string;root:string;targets:readonly string[];declaration:string;package:string|null;script:string}>;
type Facts=Readonly<{declaration:string;targets:readonly string[];packages:readonly string[];imports:readonly string[];runtimeImports:readonly string[]}>;

/** 🧰️ Selects the authored inference observer registered by the actual frontend. */
export function authoredOwnerWorkerEnabledV1():boolean {
 return process.env[policy.environment]==="1";
}

/** 📥️ Projects only bytes already witnessed by the Original's owner discovery phase. */
export async function nativeAuthoredOwnerFactsV1(root:string,request:Request,original:ScriptInvocation,control:ResourceLeaseControl):Promise<Facts|undefined>{
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 const wire=Buffer.from(JSON.stringify({version:1,...request}));
 if(wire.length>policy.maximumBytes)return undefined;
 const answer=await sendProjection(root,executable,policy.argument,wire,original,control);
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(schema.definitions.Result,answer,schema).length)throw Error(message);
 const facts=answer.facts as Facts;
 if(facts.declaration!==request.declaration||facts.targets.length!==request.targets.length||
   facts.targets.some((target,index)=>target!==request.targets[index]))throw Error(message);
 return facts;
}
