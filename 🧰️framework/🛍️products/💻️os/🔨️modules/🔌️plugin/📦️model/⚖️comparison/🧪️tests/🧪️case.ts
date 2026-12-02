import {mock} from "bun:test";
import {deepStrictEqual,rejects} from "node:assert/strict";
const moduleUrl=new URL("../🟦️.ts",import.meta.url),events:string[]=[],invocation={capabilities:{}},root="/workspace",control={signal:new AbortController().signal};
const mode=process.argv[2],mismatch=mode==="prototype";
if(mode!=="prototype"&&mode!=="release")throw Error("Expected comparison case");
const stub=(path:string,value:unknown)=>mock.module(new URL(path,moduleUrl).href,()=>value);
stub("../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts",{requireIssuedResourceControlInvocationV1:()=>{}});
stub("../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts",{
 readNativeCallerAuthorityV1:()=>({repositoryRoot:root,original:{buildMode:mode}}),
 withRepositoryArtifactV1:async({request}:any,body:any)=>{events.push("open:"+request.mode);try{return await body(request);}finally{events.push("close:"+request.mode);}},
 withRepositoryArtifactTaskV1:async(reader:any,_invocation:any,body:any)=>body(reader),
});
stub("../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts",{withRepositoryCacheStoreV1:async(_root:any,_name:any,_invocation:any,_control:any,body:any)=>body({root,storage:{},control},control)});
stub("../../🖨️describe/🧩️component-stage/🟦️.ts",{componentStageTargetsV1:()=>[{pluginId:"sample",cratePath:"sample"}],profileIndependenceSampleV1:(targets:any)=>targets});
stub("../🧭️head/🟦️.ts",{withResolvedComponentModelV1:async(_root:any,intent:any,_signal:any,body:any)=>body(intent,()=>events.push("started:"+intent.mode))});
stub("../👓️reading/🟦️.ts",{readRetainedComponentModelV1:async(intent:any)=>({control,pair:{semanticSha256:mismatch?intent.mode:"same"},receipt:{wasmBytes:1},recheck:async()=>events.push("check:"+intent.mode)})});
const {profileIndependenceV1}=await import(moduleUrl.href);
if(mismatch){
 await rejects(()=>profileIndependenceV1(root,invocation as any,["sample"],control as any),/semantic descriptors differ/);
 deepStrictEqual(events,["open:prototype","started:prototype","open:release","started:release","close:release","close:prototype"]);
}else{
 await profileIndependenceV1(root,invocation as any,["sample"],control as any);
 deepStrictEqual(events,["open:prototype","started:prototype","open:release","started:release","check:prototype","check:release","close:release","close:prototype"]);
}
