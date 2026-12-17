import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,scriptInvocationEnvironment,scriptProcessEnvironment,scriptResourceProcessEnvironmentV1,SCRIPT_PROCESS_INVOCATION_ENV,type ScriptInvocation} from "@semio-tech/process/routing";
import {readOwnedBuildInvocationV1} from "../../../../🏗️build/📥️caller/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireRetainedHubChildCustodyV1,type RetainedHubChildCustodyV1} from "../../../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🪪️custody/🟦️.ts";
import callerSchema from "../../../../🏗️build/🧬️schema/📥️caller.json" with {type:"json"};
import {rootDevProcessMatrixLaunchV1} from "../🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";

/** 🎭️ Lends only the declared prototype renderer Original inside the exact held matrix phase. */
export async function withProcessMatrixRendererOriginalV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,custody:RetainedHubChildCustodyV1,consume:(child:Readonly<{args:readonly string[];environment:NodeJS.ProcessEnv}>)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 const held=requireRetainedHubChildCustodyV1(custody,invocation),envelope=readIssuedScriptProcessEnvelopeV1(invocation),authority=readNativeCallerAuthorityV1(envelope.capabilities);
 if(authority.role!=="build-orchestration"||authority.originalRoot!==held.workspace)throw Error("Original Process matrix workspace required");
 const original=authority.original as Parameters<typeof rootDevProcessMatrixLaunchV1>[2],matrix=rootDevProcessMatrixLaunchV1(held.workspace,original.arguments.slice(1),original);
 if(matrix.digest!==held.digest)throw Error("Exact retained renderer source required");
 const request=original.launches[2]!,args=request.slice(1),parsed=rootDevPlaygroundRequestV1(args);
 if(!parsed||parsed.variant!=="s"||parsed.renderer!=="react"||parsed.profile!=="prototype"||!parsed.serveExisting||parsed.sourceCutDigest!==held.digest||parsed.sourceCutComponent!==undefined)throw Error("Exact retained Process renderer required");
 const caller=readOwnedBuildInvocationV1(held.workspace,invocation,args),{parentGraph:_graph,artifacts:_artifacts,...native}=caller as typeof caller&{artifacts?:string};
 const child=Object.freeze({...native,buildMode:"prototype" as const,arguments:Object.freeze([...request]),selection:Object.freeze([...request]),launches:Object.freeze([Object.freeze([...request])])});
 if(validateJsonSchemaSubset(callerSchema,child).length)throw Error("Exact prototype renderer Original required");
 const inherited=scriptInvocationEnvironment(invocation,process.env),projected=JSON.parse(inherited[SCRIPT_PROCESS_INVOCATION_ENV]!);
 const env=scriptProcessEnvironment({...projected,capabilities:child},{...inherited,SEMIO_BUILD_MODE:"prototype",SEMIO_BUILD_TOOL:child.tool,SEMIO_SCRIPT_CAPABILITIES:undefined,SEMIO_BUILD_GRAPH_PATH:undefined,SEMIO_BUILD_GRAPH_DIGEST:undefined,SEMIO_BUILD_REUSE_GRAPH:undefined,SEMIO_RETAINED_HUB_CHILD:undefined,SEMIO_OWNED_JOINED_SERVE_NONCE_V1:undefined,SEMIO_OWNED_CAD_SERVE_NONCE_V1:undefined,S_HUB_URL:undefined,S_LOCAL_ONLY:undefined});
 const environment=scriptResourceProcessEnvironmentV1(control,env);
 requireRetainedHubChildCustodyV1(custody,invocation);checkResourceLeaseControl(control);
 const result=await consume(Object.freeze({args:Object.freeze([...args]),environment:Object.freeze(environment)}));
 requireRetainedHubChildCustodyV1(custody,invocation);checkResourceLeaseControl(control);return result;
}
