import {mock} from "bun:test";
import {deepStrictEqual,rejects} from "node:assert/strict";
import {Database} from "bun:sqlite";
import sourceCases from "./🔣️sources.json" with {type:"json"};
import {parse} from "node:path";
const moduleUrl=new URL("../🟦️.ts",import.meta.url),events:string[]=[],invocation={capabilities:{}},root="/workspace",control={signal:new AbortController().signal};
const mode=process.argv[2],mismatch=mode==="prototype";
if(mode!=="prototype"&&mode!=="release"&&mode!=="snapshot")throw Error("Expected comparison case");
const snapshot = parse(import.meta.dir).root;
let sourceCase = sourceCases[0]!;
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
stub("../👓️reading/🟦️.ts",{readRetainedComponentModelV1:async(intent:any)=>({intent,root:intent.mode,control,pair:{semanticSha256:mismatch?intent.mode:"same"},receipt:{wasmBytes:1},recheck:async()=>events.push("check:"+intent.mode)})});
stub("../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts",{
 checkoutSnapshotOfV1:(value:string,origin:string)=>value===snapshot&&origin===root,
 holdCheckoutSnapshotV1:async()=>events.push("hold:snapshot"),
 requireCheckoutSnapshotRootV1:async()=>({digest:"digest"}),
});
stub("../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts",{
 readComponentSourceVerdictV1:(profile:"prototype"|"release",requested:string)=>{
  deepStrictEqual(requested,snapshot);
  events.push("source:"+profile);
  return {kind:sourceCase[profile]};
 },
});
const {profileIndependenceV1}=await import(moduleUrl.href);
if(mismatch){
 await rejects(()=>profileIndependenceV1(root,invocation as any,["sample"],control as any),/semantic descriptors differ/);
 deepStrictEqual(events,["open:prototype","started:prototype","open:release","started:release","close:release","close:prototype"]);
}else if(mode==="snapshot"){
 const db=new Database(":memory:");
 try{
  for(const row of sourceCases){
   sourceCase=row;
   events.length=0;
   const decision=db.query("select (?1 = 'current' and ?2 = 'current') as comparable").get(row.prototype,row.release) as {comparable:number};
   deepStrictEqual(Boolean(decision.comparable),row.comparable,row.name);
   const compare=()=>profileIndependenceV1(root,invocation as any,["sample","--snapshot-root",snapshot],control as any);
   if(row.comparable)await compare();
   else await rejects(compare,/model source inputs are (stale|unattested)/);
   deepStrictEqual(events,["hold:snapshot","open:prototype","started:prototype","open:release","started:release","source:prototype",...(row.prototype==="current"?["source:release"]:[]),...(row.comparable?["check:prototype","check:release"]:[]),"close:release","close:prototype"]);
  }
 }finally{db.close();}
}else{
 await profileIndependenceV1(root,invocation as any,["sample"],control as any);
 deepStrictEqual(events,["open:prototype","started:prototype","open:release","started:release","check:prototype","check:release","close:release","close:prototype"]);
}
