import {withRepositoryCommandDiagnosticsV1,withRepositoryCommandEnvironmentV1} from "../../../📥️context/🟦️.ts";
import {withTicketBuildLeaseV1} from "../../../../🔒️leases/🎫️ticket-build/🟦️.ts";
import {sealedCurrentReadV1} from "../../../../🕸️graph/🚦️current/🟦️.ts";
import currentCatalogueTransport from "../../../../🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json" with {type:"json"};
import {preflightGraphGenerationV1} from "../../../../🕸️graph/🚦️current/🛂️preflight/🟦️.ts";
import {bindNativeCurrentCatalogueV1,type CurrentCatalogueResponseV1} from "../../../../🕸️graph/🔍️projection/👓️reader/🟦️.ts";
import {announceCurrentCatalogueV1,renderGenerationMessageV1} from "../../../../🕸️graph/🕰️generations/🗣️messages/🟨️.mjs";
import {bindCapturedPhysicalSourceV1} from "../../../../📥️inputs/🔏️revision/🟨️.mjs";
import {parseBuildInvocationV1} from "../../../../🧭️invocation/🟦️.ts";
import {buildOptionV1} from "../../../../🧭️selection/🟦️.ts";
import {markBuildCapacityPhaseV1} from "../../../../🌡️host-capacity/🚏️marks/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../../⏱️profile/🟨️.mjs";
import {describeWithheldV1,writeGraphQueryResultV1} from "../../🎨️result/🟦️.ts";
import {checkScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {CATALOG_LANGUAGES_V1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";

/** 🌱️ Answers live current queries from a physically retained generation before capturing the command implementation. */
export async function tryLiveCurrentGraphQueryV1(root:string,argv:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl):Promise<boolean>{
 if(bindCapturedPhysicalSourceV1(root)!==undefined)return false;
 const {args:parsed}=parseBuildInvocationV1(argv,process.env);
 let stream:CurrentCatalogueResponseV1|undefined,published:"catalogue"|"project"|"whole"|undefined;
 let single:Awaited<ReturnType<typeof import("../../../../🕸️graph/🔍️projection/📇️current-project/🟦️.ts").readNativeCurrentProjectV1>>;
 const announce=async(answer:Omit<CurrentCatalogueResponseV1,"graph">,unavailable:CurrentCatalogueResponseV1["graph"]["unavailable"],actual:ResourceLeaseControl)=>{
  requireIssuedResourceControlInvocationV1(actual,original);
  checkResourceLeaseControl(actual);
  checkScriptInvocation(original);
  const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;
  announceCurrentCatalogueV1(answer,(key,fields)=>{process.stderr.write(renderGenerationMessageV1(key,fields,language)+"\n");});
  await describeWithheldV1(unavailable);
  checkResourceLeaseControl(actual);
  checkScriptInvocation(original);
 };
 const report=async(args:readonly string[],invocation:ScriptInvocation,actual:ResourceLeaseControl,record:unknown)=>{
  const {withRepositoryReportRuntimeEntriesV1}=await import("../../../../📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
  await withRepositoryReportRuntimeEntriesV1(root,invocation,actual,()=>writeGraphQueryResultV1(root,args,invocation,record,actual));
 };
 const publish=async(args:readonly string[],invocation:ScriptInvocation,actual:ResourceLeaseControl,
  generation:Omit<CurrentCatalogueResponseV1,"graph">,unavailable:CurrentCatalogueResponseV1["graph"]["unavailable"],record:unknown)=>{
  await announce(generation,unavailable,actual);
  await report(args,invocation,actual,record);
 };
 await withTicketBuildLeaseV1(root,parsed,()=>withRepositoryCommandDiagnosticsV1(root,original,control,actual=>withRepositoryCommandEnvironmentV1(root,argv,original,actual,async({selected,resolved,invocation})=>{
  const [operation,subject,name]=resolved.args;
  const environment=selected.graphPolicy===undefined?process.env:{...process.env,SEMIO_BUILD_GRAPH_POLICY:selected.graphPolicy};
  if(!sealedCurrentReadV1(resolved.args,environment))return;
  const output=buildOptionV1(resolved.args,"file");
  if(operation==="graph"){
   if(!output&&!resolved.args.includes("--json"))return;
   const {boundGenerationPinV1}=await import("../../../../🕸️graph/📍️pin/🟦️.ts");
   if(boundGenerationPinV1()!==undefined)return;
   const {buildInvocationGraphSelectionV1}=await import("../../../../🕸️graph/🚪️admission/🟦️.ts");
   if(buildInvocationGraphSelectionV1(resolved.args).kind!=="all")return;
   await markBuildCapacityPhaseV1("plan");
   if(output){
    const {projectionExecutableV1}=await import("../../../../🕸️graph/🔍️projection/👓️reader/🟦️.ts");
    if(await projectionExecutableV1(root)===undefined)return;
    const {projectCurrentBuildGraphV1}=await import("../../../../🕸️graph/📥️load/🟦️.ts");
    const graph=await projectCurrentBuildGraphV1(root,invocation,actual,async(value,reader)=>{
     await describeWithheldV1(value.unavailable??[]);
     checkResourceLeaseControl(reader);
     return value;
    });
    await report(resolved.args,invocation,actual,graph);
   }else{
    const {writeCurrentWholeBuildGraphV1}=await import("../../🟦️.ts");
    if(!await writeCurrentWholeBuildGraphV1(root,resolved.args,invocation,actual,true))return;
   }
   published="whole";
   return;
  }
  if(operation!=="show")return;
  if(subject==="project"&&name){
   const {literalBuildProjectSelectorsV1}=await import("../../../../🧭️selection/📥️options/🟦️.ts");
   if(!literalBuildProjectSelectorsV1([name],[]))return;
   await markBuildCapacityPhaseV1("plan");
   await profilePhaseV1("graph.current.preflight",()=>preflightGraphGenerationV1(root));
   const {readNativeCurrentProjectV1}=await import("../../../../🕸️graph/🔍️projection/📇️current-project/🟦️.ts");
   single=await readNativeCurrentProjectV1(root,name,invocation,actual,!output);
   if(output&&single!==undefined){
    await publish(resolved.args,invocation,actual,single,single.unavailable,single.record);
    published="project";
   }
   return;
  }
  if(subject!=="projects"&&subject!=="targets")return;
  const render=await bindNativeCurrentCatalogueV1(root,subject,invocation,actual,output?undefined:resolved.args.includes("--json")?"json":"text");
  if(render===undefined)return;
  const actorPreflight=process.env[currentCatalogueTransport.definitions.Policy.const.preflightEnvironment]==="1";
  if(!actorPreflight)await profilePhaseV1("graph.current.preflight",()=>preflightGraphGenerationV1(root));
  await markBuildCapacityPhaseV1("plan");
  const answer=await render({mode:actorPreflight?"workspace-preflight":"workspace"});
  if(answer===undefined)return;
  if(!output){stream=answer;return;}
  if(answer.graph.names===undefined)return;
  await publish(resolved.args,invocation,actual,answer,answer.graph.unavailable,answer.graph.names);
  published="catalogue";
 }),{diagnostics:false}),{signal:control.signal,notice:line=>console.error(line)});
 if(single?.document!==undefined){
  await announce(single,single.unavailable,control);
  writeResultLineV1(single.document);
  profileMarkV1("graph.native-current-project.front-door");
  return true;
 }
 if(published===undefined){
  if(stream?.graph.document===undefined)return false;
  await announce(stream,stream.graph.unavailable,control);
  writeResultLineV1(stream.graph.document);
 }
 profileMarkV1(published==="whole"?"graph.native-current-whole.front-door":published==="project"?"graph.native-current-project.front-door":"graph.native-current-catalogue.front-door");
 return true;
}
