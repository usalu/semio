import type {BuildGraphV1} from "../../../🕸️graph/📋️model/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {writeResultLineV1,machineOutputV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🖼️ Projects an admitted graph using the shared native worker and output writer. */
export async function renderAdmittedBuildGraphQueryV1(root:string,args:readonly string[],graph:BuildGraphV1,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl):Promise<void>{
  const [command,subject]=args;
  let result:unknown=graph;
  const describe=await describeWithheldV1(graph.unavailable??[]);
  if(command==="show"){
    if(subject==="project"){
      const name=args[2];
      if(!name)throw refuseBuildV1("invalid","command.build-project-name-required");
      const {buildOptionV1}=await import("../../../🧭️selection/📥️options/🟦️.ts");
      const render=!buildOptionV1(args,"file");
      const projection=render?await import("../../../🕸️graph/🔍️projection/👓️reader/🟦️.ts"):undefined;
      const selected=projection&&await projection.nativeBuildProjectSelectionV1(root,name,graph.projects,invocation,phaseControl);
      if(typeof selected==="string"){await writeProjectDocumentV1(selected);return;}
      const record=selected!==null&&Object.hasOwn(graph.projects,name)?graph.projects[name]:undefined;
      if(!record){const withheld=graph.unavailable?.find(row=>row.project===name);throw new Error(withheld?describe!(withheld):`Unknown build project: ${name}`);}
      if(projection){
        const {nativeBuildProjectDocumentV1,streamNativeBuildGraphV1}=projection;
        const document=await nativeBuildProjectDocumentV1(root,record,invocation,phaseControl);
        if(document!==undefined){
          await writeProjectDocumentV1(document);
          return;
        }
        if(await streamNativeBuildGraphV1(root,record,invocation,phaseControl,machineOutputV1))return;
      }
      result=record;
    }
    else if(subject==="projects"||subject==="targets"){
      const {nativeCatalogueNamesV1}=await import("../../../🕸️graph/🔍️projection/👓️reader/🟦️.ts");
      const asked=subject==="targets"&&args[2]!==undefined&&!args[2].startsWith("-")?args[2]:undefined;
      if(asked!==undefined&&!Object.hasOwn(graph.projects,asked)){const withheld=graph.unavailable?.find(row=>row.project===asked);throw new Error(withheld?describe!(withheld):`Unknown build project: ${asked}`);}
      const projects=Object.entries(graph.projects).filter(([name])=>asked===undefined||name===asked).map(([name,project])=>({name,targets:subject==="targets"?Object.keys(project.targets):[]}));
      const names=asked===undefined?await nativeCatalogueNamesV1(root,subject,projects,invocation,phaseControl):undefined;
      invocation.control.signal.throwIfAborted();
      result=names??(subject==="projects"?projects.map(row=>row.name):[...new Set(projects.flatMap(row=>row.targets))]).sort();
    }
    else throw refuseBuildV1("invalid","command.expected-repo-show-projects-project-name-targets");
  }
  if(command==="graph"){
    const {buildOptionV1}=await import("../../../🧭️selection/📥️options/🟦️.ts");
    if(!buildOptionV1(args,"file")){
      const {streamNativeBuildGraphV1}=await import("../../../🕸️graph/🔍️projection/👓️reader/🟦️.ts");
      if(await streamNativeBuildGraphV1(root,graph,invocation,phaseControl,machineOutputV1))return;
    }
  }
  await writeGraphQueryResultV1(root,args,invocation,result,phaseControl);
}

function writeProjectDocumentV1(document:string):Promise<void>{
 return new Promise((resolve,reject)=>machineOutputV1.write(document+"\n",error=>error?reject(error):resolve()));
}

/** ⚠️ Writes the localized withholding diagnosis for each unavailable project. */
export async function describeWithheldV1(rows:readonly import("../../../🕸️graph/📋️model/🟦️.ts").BuildUnavailableProjectV1[]){
  if(!rows.length)return undefined;
  const {describeUnavailableProjectV1}=await import("../../../🕸️graph/🕰️generations/🗣️messages/🟨️.mjs"),{resolveLanguageV1}=await import("../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts"),{CATALOG_LANGUAGES_V1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts"),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;
  const describe=(row:Parameters<typeof describeUnavailableProjectV1>[0])=>describeUnavailableProjectV1(row,language);
  for(const row of rows)console.error(describe(row));
  return describe;
}

/** 📤️ Delivers an admitted query result through its owned stream or report store. */
export async function writeGraphQueryResultV1(root:string,args:readonly string[],invocation:import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,result:unknown,control?:ResourceLeaseControl){
  const {buildOptionV1}=await import("../../../🧭️selection/📥️options/🟦️.ts");
  const output=buildOptionV1(args,"file");
  if(output){const {withRepositoryBuildReportV1}=await import("../../../📊️reporting/🟦️.ts");await withRepositoryBuildReportV1(root,output,result,invocation,async artifact=>{writeResultLineV1(artifact.path);},control);}
  else if(Array.isArray(result)&&!args.includes("--json"))writeResultLineV1(result.join("\n"));else{const {writeJsonStreamV1}=await import("../../../🕸️graph/🕰️generations/🌊️json-stream/🟨️.mjs");await writeJsonStreamV1(result,text=>new Promise<void>((resolve,reject)=>{machineOutputV1.write(text,error=>error?reject(error):resolve());}),{signal:control?.signal??invocation.control.signal});machineOutputV1.write("\n");}
}
