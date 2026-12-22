#!/usr/bin/env repo
import {dirname,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {Script,ScriptRouter,scriptResourceProcessEnvironmentV1,withScriptInvocationSignalV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {runRepoScriptMain} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import {buildCapacityAskV1,requireRanHereV1,withBuildCapacityV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {descriptorEmitterPinArgumentsV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";

const prefix=["describe","procedural","--profile","prototype","--facet","browser","--snapshot-sources","--published-emitter"];
const bootIds=["flow","flow-extension-bim","flow-extension-brep","flow-extension-dictionary","flow-extension-draw","flow-extension-list","flow-extension-logic","flow-extension-math","flow-extension-primitive","flow-extension-text","playbook","playbook-module-procedural"] as const;
const batchPrefix=["describe",...bootIds,"--profile","prototype","--facet","browser","--snapshot-sources","--published-emitter"];
const retainedRoot="/Users/ueli/.l/3f08/c/7ebe7d0b0e33";
const retained=(selection:readonly string[])=>selection.flatMap(arg=>arg==="--snapshot-sources"?["--snapshot-root",retainedRoot]:[arg]);
const workload=(args:readonly string[])=>["run","workspace:components","--",...args];
class Managed extends Script {
 protected selectionPrefix():readonly string[]{return prefix;}
 async run(args:string[]):Promise<void>{
  if(resolve(process.cwd())!==resolve(this.repoRoot)||args.length!==1)throw Error("component fallback requires workspace cwd and one published emitter pin");
  descriptorEmitterPinArgumentsV1(args[0]!,"prototype",process.platform);
  const selected=[...this.selectionPrefix(),args[0]!],control=scriptCompilerAdmissionControlV1(this.invocation,"component-fallback:run",0);
  const outcome=await withBuildCapacityV1(workload(selected),process.env,async({signal,handle})=>{
   if(!handle||handle.bypassed)throw Error("Component fallback requires a genuine host capacity grant");
   const signals=[control.signal,signal,handle.preempted].filter((value):value is AbortSignal=>value!==undefined);
   await withScriptInvocationSignalV1(this.invocation,AbortSignal.any(signals),async child=>{
    const childControl=scriptCompilerAdmissionControlV1(child,"component-fallback:owner",0),env=scriptResourceProcessEnvironmentV1(childControl,process.env);
    await runOwnedCommand("repo",[resolve(this.repoRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts"),"components",...selected],this.repoRoot,"component-fallback:owner",0,{env,control:childControl,signal:childControl.signal});
   });
  },{control,cwd:this.repoRoot,repositoryRoot:this.repoRoot,tool:"semio",exitCode:()=>process.exitCode});
  requireRanHereV1(outcome);
 }
}
class Batch extends Managed {protected override selectionPrefix():readonly string[]{return batchPrefix;}}
class Plan extends Script {
 protected selectionPrefix():readonly string[]{return prefix;}
 run(args:string[]):void{
  if(args.length)throw Error("component fallback plan takes no arguments");
  const authority=readNativeCallerAuthorityV1(this.invocation.capabilities),ask=buildCapacityAskV1(workload([...this.selectionPrefix(),"<verified-pin>"]),{...process.env,SEMIO_BUILD_TOOL:"semio"});
  if(authority.role!=="build-orchestration"||resolve(authority.repositoryRoot)!==resolve(this.repoRoot)||ask?.operation!=="run"||!ask.targets.includes("components"))throw Error("Actual caller and component capacity plan required");
  console.log(JSON.stringify({authority:authority.role,selection:[...this.selectionPrefix(),"<verified-pin>"],capacity:ask},null,2));
 }
}
class BatchPlan extends Plan {protected override selectionPrefix():readonly string[]{return batchPrefix;}}
class RetainedBatch extends Managed {protected override selectionPrefix():readonly string[]{return retained(batchPrefix);}}
class RetainedBatchPlan extends Plan {protected override selectionPrefix():readonly string[]{return retained(batchPrefix);}}
if(process.env.SEMIO_BUILD_MODE!==undefined&&process.env.SEMIO_BUILD_MODE!=="prototype")throw Error("component fallback requires prototype");
process.env.SEMIO_BUILD_MODE="prototype";
const router=new ScriptRouter(dirname(fileURLToPath(import.meta.url))).register("run",Managed).register("plan",Plan).register("batch",Batch).register("batch-plan",BatchPlan).register("retained-batch",RetainedBatch).register("retained-batch-plan",RetainedBatchPlan);
const segments:Readonly<Record<string,readonly string[]>>=Object.freeze({
 hub:["flow","playbook"],
 "extensions-a":["flow-extension-bim","flow-extension-brep","flow-extension-dictionary"],
 "extensions-b":["flow-extension-draw","flow-extension-list","flow-extension-logic"],
 "extensions-c":["flow-extension-math","flow-extension-primitive","flow-extension-text"],
 "procedural-module":["playbook-module-procedural"],
 ...Object.fromEntries(bootIds.map(id=>[id,[id]])),
});
for(const [name,ids] of Object.entries(segments)){
 const selection=["describe",...ids,"--profile","prototype","--facet","browser","--snapshot-sources","--published-emitter"];
 class Segment extends Managed {protected override selectionPrefix():readonly string[]{return selection;}}
 class SegmentPlan extends Plan {protected override selectionPrefix():readonly string[]{return selection;}}
 class RetainedSegment extends Managed {protected override selectionPrefix():readonly string[]{return retained(selection);}}
 class RetainedSegmentPlan extends Plan {protected override selectionPrefix():readonly string[]{return retained(selection);}}
 router.register("segment-"+name,Segment).register("segment-plan-"+name,SegmentPlan).register("retained-segment-"+name,RetainedSegment).register("retained-segment-plan-"+name,RetainedSegmentPlan);
}
await runRepoScriptMain(router,import.meta.url,{freshCapabilities:argv=>createNativeBuildCallerCapabilitiesV1(router.repoRoot,["./"+relative(router.repoRoot,import.meta.path).split(sep).join("/"),...argv],"semio",process.env)});
