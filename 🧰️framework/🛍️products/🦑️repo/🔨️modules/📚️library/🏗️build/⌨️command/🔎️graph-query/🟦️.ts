import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {markBuildCapacityPhaseV1} from "../../🌡️host-capacity/🚏️marks/🟦️.ts";
import {writeResultLineV1,machineOutputV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";

/** 🔎️ Answers graph queries with the selected policy and projects the requested machine output. */
export async function runBuildGraphQueryV1(root:string,args:readonly string[],invocation:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,phaseControl:ResourceLeaseControl,policy?:"fresh"|"current",sealedProject?:string):Promise<void>{
  const command=args[0];
  await markBuildCapacityPhaseV1("plan");
  const {buildInvocationGraphSelectionV1}=await profilePhaseV1("graph.query.selection",()=>import("../../🕸️graph/🚪️admission/🟦️.ts")),selection=sealedProject?{kind:"all" as const}:buildInvocationGraphSelectionV1(args),whole=selection.kind==="all";
  const subject=args[1],effective=policy??(whole?"current":"fresh"),reuse=process.env.SEMIO_BUILD_REUSE_GRAPH==="true";
  if(command==="show"&&(subject==="projects"||subject==="targets")&&whole&&effective==="current"&&!reuse&&(await import("../../🕸️graph/📍️pin/🟦️.ts")).boundGenerationPinV1()===undefined){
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
    const project=await readCurrentBuildProjectV1(root,invocation,phaseControl,sealedProject,!buildOptionV1(args,"file"));
    const describe=await describeWithheldV1(project.unavailable);
    if(!project.record){const withheld=project.unavailable.find(row=>row.project===sealedProject);throw new Error(withheld?describe!(withheld):`Unknown build project: ${sealedProject}`);}
    if(project.document!==undefined)writeResultLineV1(project.document);
    else await writeGraphQueryResultV1(root,args,invocation,project.record);
    return;
  }
  if(command==="graph"&&whole&&effective==="current"&&!reuse&&process.env.SEMIO_BUILD_GRAPH_VERIFY!=="1"&&(await import("../../🕸️graph/📍️pin/🟦️.ts")).boundGenerationPinV1()===undefined){
    const {buildOptionV1}=await import("../../🧭️selection/🟦️.ts"),file=buildOptionV1(args,"file");
    const {projectCurrentBuildGraphV1}=await import("../../🕸️graph/📥️load/🟦️.ts");
    const {nativeBuildGraphAssemblyV1,streamNativeBuildGraphV1}=await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
    const assembly=file?undefined:await nativeBuildGraphAssemblyV1(root,invocation,machineOutputV1,describeWithheldV1);
    await projectCurrentBuildGraphV1(root,invocation,phaseControl,async(graph,reader)=>{
      await describeWithheldV1(graph.unavailable??[]);
      if(file||!await streamNativeBuildGraphV1(root,graph,invocation,reader,machineOutputV1))await writeGraphQueryResultV1(root,args,invocation,graph);
    },assembly);
    return;
  }
  if(selection.kind==="owners"){const{readBuildOwnerRegistryV1}=await import("../../🕸️graph/🚪️admission/🟦️.ts"),{selectBuildNamesV1}=await import("../../🧭️selection/📥️options/🟦️.ts"),producer=await import("../../🕸️graph/📥️inference/🟨️.mjs");if(!selectBuildNamesV1(readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root))).owners,selection.projects,selection.exclude).length)throw new Error(`Unknown build project: ${args[2]}`);}
  const {loadBuildGraphV1}=await import("../../🕸️graph/🟦️.ts");
  const graph=await loadBuildGraphV1(root,invocation,phaseControl,{selection,reuse,graph:{policy:effective,...(whole&&command==="show"&&args[1]==="project"&&args[2]?{closure:[args[2]]}:{}),...(command==="show"&&(args[1]==="projects"||args[1]==="targets")?{lean:true}:{})}});
  let result:unknown=graph;
  const describe=await describeWithheldV1(graph.unavailable??[]);
  if(command==="show"){
    if(subject==="project"){
      const name=args[2];
      if(!name)throw new Error("Build project name required");
      const record=Object.hasOwn(graph.projects,name)?graph.projects[name]:undefined;
      if(!record){const withheld=graph.unavailable?.find(row=>row.project===name);throw new Error(withheld?describe!(withheld):`Unknown build project: ${name}`);}
      const {buildOptionV1}=await import("../../🧭️selection/🟦️.ts");
      if(!buildOptionV1(args,"file")){
        const {nativeBuildProjectDocumentV1,streamNativeBuildGraphV1}=await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
        const document=await nativeBuildProjectDocumentV1(root,record,invocation,phaseControl);
        if(document!==undefined){
          await new Promise<void>((resolve,reject)=>machineOutputV1.write(document+"\n",error=>error?reject(error):resolve()));
          return;
        }
        if(await streamNativeBuildGraphV1(root,record,invocation,phaseControl,machineOutputV1))return;
      }
      result=record;
    }
    else if(subject==="projects"||subject==="targets"){
      const {nativeCatalogueNamesV1}=await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
      const projects=Object.entries(graph.projects).map(([name,project])=>({name,targets:subject==="targets"?Object.keys(project.targets):[]}));
      const names=await nativeCatalogueNamesV1(root,subject,projects,invocation,phaseControl);
      invocation.control.signal.throwIfAborted();
      result=names??(subject==="projects"?projects.map(row=>row.name):[...new Set(projects.flatMap(row=>row.targets))]).sort();
    }
    else throw new Error("Expected repo show projects|project <name>|targets");
  }
  if(command==="graph"){
    const {buildOptionV1}=await import("../../🧭️selection/🟦️.ts");
    if(!buildOptionV1(args,"file")){
      const {streamNativeBuildGraphV1}=await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
      if(await streamNativeBuildGraphV1(root,graph,invocation,phaseControl,machineOutputV1))return;
    }
  }
  await writeGraphQueryResultV1(root,args,invocation,result);
}

async function describeWithheldV1(rows:readonly import("../../🕸️graph/📋️model/🟦️.ts").BuildUnavailableProjectV1[]){
  if(!rows.length)return undefined;
  const {describeUnavailableProjectV1}=await import("../../🕸️graph/🕰️generations/🔌️load/🟨️.mjs"),{resolveLanguageV1}=await import("../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts"),{CATALOG_LANGUAGES_V1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts"),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;
  const describe=(row:Parameters<typeof describeUnavailableProjectV1>[0])=>describeUnavailableProjectV1(row,language);
  for(const row of rows)console.error(describe(row));
  return describe;
}

async function writeGraphQueryResultV1(root:string,args:readonly string[],invocation:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,result:unknown){
  const {buildOptionV1}=await import("../../🧭️selection/🟦️.ts");
  const output=buildOptionV1(args,"file");
  if(output){const {withRepositoryBuildReportV1}=await import("../../📊️reporting/🟦️.ts");await withRepositoryBuildReportV1(root,output,result,invocation,async artifact=>{writeResultLineV1(artifact.path);});}
  else if(Array.isArray(result)&&!args.includes("--json"))writeResultLineV1(result.join("\n"));else{const {writeJsonStreamV1}=await import("../../🕸️graph/🕰️generations/🌊️json-stream/🟨️.mjs");await writeJsonStreamV1(result,text=>new Promise<void>((resolve,reject)=>{machineOutputV1.write(text,error=>error?reject(error):resolve());}),{signal:invocation.control.signal});machineOutputV1.write("\n");}
}
