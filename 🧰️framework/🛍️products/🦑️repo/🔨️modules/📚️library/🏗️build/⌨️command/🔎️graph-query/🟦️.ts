import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {markBuildCapacityPhaseV1} from "../../🌡️host-capacity/🚏️marks/🟦️.ts";
import {writeResultLineV1,machineOutputV1,withInterruptibleMachineOutputV1,type MachineOutputSinkV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";

import {describeWithheldV1,renderAdmittedBuildGraphQueryV1,writeGraphQueryResultV1} from "./🎨️result/🟦️.ts";
import {runPinnedBuildGraphQueryV1} from "./🧷️pinned/📥️query/🟦️.ts";
import {requireSelectedGraphQueryOwnersV1} from "./🎯️owners/🟦️.ts";

/** 🌊️ Serves a complete retained graph under the Original's existing read and assembly grants. */
export async function writeCurrentWholeBuildGraphV1(root:string,args:readonly string[],invocation:ScriptInvocation,control:ResourceLeaseControl,requireNative=false):Promise<boolean>{
  const {buildOptionV1}=await import("../../🧭️selection/🟦️.ts"),file=buildOptionV1(args,"file");
  const {projectCurrentBuildGraphV1}=await import("../../🕸️graph/📥️load/🟦️.ts");
  const {nativeBuildGraphAssemblyV1,streamNativeBuildGraphV1}=await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
  const serve=async(output:MachineOutputSinkV1)=>{
    const assembly=file?undefined:await nativeBuildGraphAssemblyV1(root,invocation,output,describeWithheldV1);
    if(requireNative&&assembly===undefined)return false;
    await projectCurrentBuildGraphV1(root,invocation,control,async(graph,reader)=>{
      await describeWithheldV1(graph.unavailable??[]);
      if(file||!await streamNativeBuildGraphV1(root,graph,invocation,reader,output))await writeGraphQueryResultV1(root,args,invocation,graph);
    },{assembleCurrent:assembly,stdoutOnly:!file});
    return true;
  };
  return requireNative?withInterruptibleMachineOutputV1(control.signal,serve):serve(machineOutputV1);
}

/** 🔎️ Answers graph queries with the selected policy and projects the requested machine output. */
export async function runBuildGraphQueryV1(root:string,args:readonly string[],invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,policy?:"fresh"|"current",sealedProject?:string):Promise<void>{
  const command=args[0];
  const boundary=args.indexOf("--");
  if(args.some((word,index)=>(boundary<0||index<boundary)&&(/^--?file(?:=|$)/u).test(word))){
    const {buildOptionV1}=await import("../../🧭️selection/📥️options/🟦️.ts"),name=buildOptionV1(args,"file");
    const {repositoryBuildReportNameV1}=await import("../../📊️reporting/🟦️.ts");
    repositoryBuildReportNameV1(name??"");
  }
  if(process.env.SEMIO_BUILD_REUSE_GRAPH==="true"){
    await runPinnedBuildGraphQueryV1(root,args,invocation,phaseControl);
    return;
  }
  await markBuildCapacityPhaseV1("plan");
  const {buildInvocationGraphSelectionV1}=await profilePhaseV1("graph.query.selection",()=>import("../../🕸️graph/🚪️admission/🟦️.ts")),selection=sealedProject?{kind:"all" as const}:buildInvocationGraphSelectionV1(args),whole=selection.kind==="all";
  const subject=args[1],effective=policy??(whole?"current":"fresh");
  if(command==="show"&&(subject==="projects"||subject==="targets"&&(args[2]===undefined||args[2].startsWith("-")))&&whole&&effective==="current"&&(await import("../../🕸️graph/📍️pin/🟦️.ts")).boundGenerationPinV1()===undefined){
    const {buildOptionV1}=await import("../../🧭️selection/🟦️.ts"),presentation=buildOptionV1(args,"file")?undefined:args.includes("--json")?"json":"text";
    const {readCurrentBuildCatalogueV1}=await profilePhaseV1("graph.current.query-module",()=>import("../../🕸️graph/🔎️queries/🟦️.ts")),catalogue=await readCurrentBuildCatalogueV1(root,invocation,phaseControl,subject,presentation);
    await describeWithheldV1(catalogue.unavailable);
    if("document" in catalogue&&catalogue.document!==undefined)writeResultLineV1(catalogue.document);
    else await writeGraphQueryResultV1(root,args,invocation,catalogue.names);
    return;
  }
  if(sealedProject){
    const {buildOptionV1}=await import("../../🧭️selection/🟦️.ts");
    const {readCurrentBuildProjectV1}=await import("../../🕸️graph/📥️load/🟦️.ts");
    const render=!buildOptionV1(args,"file");
    const assembly=render?await (await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts")).nativeBuildGraphAssemblyV1(root,invocation,machineOutputV1,describeWithheldV1):undefined;
    const project=await readCurrentBuildProjectV1(root,invocation,phaseControl,sealedProject,render,assembly);
    if(project===undefined)return;
    const describe=await describeWithheldV1(project.unavailable);
    if(!project.record){const withheld=project.unavailable.find(row=>row.project===sealedProject);throw new Error(withheld?describe!(withheld):`Unknown build project: ${sealedProject}`);}
    if(project.document!==undefined)writeResultLineV1(project.document);
    else await writeGraphQueryResultV1(root,args,invocation,project.record);
    return;
  }
  if(command==="graph"&&whole&&effective==="current"&&process.env.SEMIO_BUILD_GRAPH_VERIFY!=="1"&&(await import("../../🕸️graph/📍️pin/🟦️.ts")).boundGenerationPinV1()===undefined){
    await writeCurrentWholeBuildGraphV1(root,args,invocation,phaseControl);
    return;
  }
  await requireSelectedGraphQueryOwnersV1(root,args,selection);
  const {loadBuildGraphV1}=await import("../../🕸️graph/🟦️.ts");
  const graph=await loadBuildGraphV1(root,invocation,phaseControl,{selection,reuse:false,graph:{policy:effective,...(whole&&command==="show"&&args[1]==="project"&&args[2]?{closure:[args[2]]}:{}),...(command==="show"&&(args[1]==="projects"||args[1]==="targets")?{lean:true}:{})}});
  await renderAdmittedBuildGraphQueryV1(root,args,graph,invocation,phaseControl);
}
