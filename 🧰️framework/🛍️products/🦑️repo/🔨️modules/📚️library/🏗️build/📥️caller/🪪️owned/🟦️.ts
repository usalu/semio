import type {NativeBuildCallerCapabilitiesV1} from "../📋️contract/🟦️.ts";
import {declaredCapabilitiesV1} from "../🛰️service/🟦️.ts";
import schema from "../../🧬️schema/📥️caller.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readIssuedScriptProcessEnvelopeV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {buildOperationArgumentsV1} from "../../⚙️operations/🔤️options/🟦️.ts";
import {resolve} from "node:path";
import {refuseBuildV1} from "../../📖️texts/🟦️.ts";
import type {RepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {sameWorkspaceCheckoutV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟨️.mjs";
/** 🚫️ The first failed condition of an issued caller as a localized refusal, or `undefined` when it is a Repo build caller of `root`: a caller of another tool (an Nx task carries `nx` as first argument and no `tool`), a caller violating the caller schema, a caller of another checkout.
 * @see ../../🧬️schema/📥️caller.json */
export function ownedCallerRefusalV1(capabilities:NativeBuildCallerCapabilitiesV1,root:string):RepoErrorV1|undefined{
 const first=String((capabilities as {arguments?:readonly unknown[]}).arguments?.[0]),issues=validateJsonSchemaSubset(schema,capabilities);
 if(first!=="repo")return refuseBuildV1("refused","caller.first-argument-refused",{argument:first});
 if(issues.length)return refuseBuildV1("refused","caller.schema-refused",{issue:issues[0]!});
 if(!sameWorkspaceCheckoutV1(capabilities,root))return refuseBuildV1("refused","caller.checkout-refused",{root:resolve(root),workspaceRoot:capabilities.workspaceRoot,originalRoot:capabilities.originalRoot??capabilities.workspaceRoot});
 return undefined;
}
/** 🪪️ Admits only an already declared Repo request beneath its privately live original; the `--parallel` of a host capacity grant is a resource, not part of the declared identity. */
export function readOwnedBuildInvocationV1(root:string,invocation:ScriptInvocation,args:readonly string[]):NativeBuildCallerCapabilitiesV1{
 const original=readIssuedScriptProcessEnvelopeV1(invocation),capabilities=declaredCapabilitiesV1(original.capabilities as NativeBuildCallerCapabilitiesV1);const refusal=ownedCallerRefusalV1(capabilities,root);if(refusal!==undefined)throw refusal;
 const request:string[]=["repo"];let tool=capabilities.tool;const selected:string[]=[];for(let index=0;index<args.length;index++){const argument=args[index]!;if(argument==="--"){selected.push(...args.slice(index));break;}if(argument==="--tool"){tool=args[++index]as typeof tool;continue;}if(argument.startsWith("--tool=")){tool=argument.slice(7)as typeof tool;continue;}if(argument==="--workers"){index++;continue;}if(argument.startsWith("--workers=")){continue;}if(argument==="--graph-policy"){index++;continue;}if(argument.startsWith("--graph-policy=")){continue;}selected.push(argument);}request.push(...buildOperationArgumentsV1(selected));const granted=(list:readonly string[]):string[]=>{const kept:string[]=[];for(let position=0;position<list.length;position++){const word=list[position]!;if(word==="--"){kept.push(...list.slice(position));break;}if(word==="--parallel"||word==="--parallelism"){position++;continue;}if(word.startsWith("--parallel=")||word.startsWith("--parallelism="))continue;kept.push(word);}return kept;},bare=JSON.stringify(granted(request));if(tool!==capabilities.tool||!capabilities.launches.some(launch=>JSON.stringify(granted(launch))===bare))throw refuseBuildV1("failed","caller.undeclared-original-repo-build-selection");return capabilities;
}

