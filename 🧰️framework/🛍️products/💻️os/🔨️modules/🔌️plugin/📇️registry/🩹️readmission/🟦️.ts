import {readFileSync} from "node:fs";
import { readmissionDescribeSegmentsV1 } from "../../🏗️build/🧩️driver-stages/📸️plan/🧭️closure/🟦️.ts";
import {join} from "node:path";
import {readPublishedCatalogSnapshotV1} from "../📖️catalog-view/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {playgroundClosureRootsV1,runtimeComponentClosure} from "../../../../../🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";

type DiagnosticRowV1=Readonly<{code:string;pluginId:string;detail?:string}>;
export type ReadmissionPortsV1=Readonly<{describe:(pluginIds:readonly string[])=>Promise<void>;regenerate:()=>Promise<string>;inspect?:(workspace:string,variant:string,selected:readonly string[])=>Promise<readonly DiagnosticRowV1[]>}>;


/** 🩺️ The withheld plugins a playground variant loads. The closure is taken from the build inventory (every authored component), because the deployed rows lack exactly the plugins an app channel change withholds; their committed descriptors still name the topics they contribute. */
function withheldClosureV1(workspace:string,catalog:string,variant:string,scope:"boot"|"full"):Readonly<{selected:ReadonlySet<string>;withheld:readonly string[]}>{
 const snapshot=readPublishedCatalogSnapshotV1(catalog);
 const withheld=new Set(snapshot.diagnostics.filter(row=>row.code.startsWith("stale-channel")||row.code==="invalid-descriptor"&&row.detail==="descriptor file is missing").map(row=>row.pluginId));
 const playground=snapshot.catalogPlaygrounds.find(row=>row.variant===variant||row.aliases?.includes(variant));
 if(!playground)throw Error(`Selected playground missing: ${variant}`);
 const sources=snapshot.sources;
 if(!sources.some(row=>row.pluginId===playground.pluginId))throw Error(`Selected playground plugin missing: ${playground.pluginId}`);
 const failures=new Map<string,unknown>();
 const components=sources.map(source=>{
  try{
   const descriptor=JSON.parse(readFileSync(join(workspace,source.cratePath,"../../🔣️.json"),"utf8")) as {contributions?:{topicContributions?:readonly {topic?:string}[]}};
   return {...source,contributes:(descriptor.contributions?.topicContributions??[]).flatMap(row=>row.topic===undefined?[]:[row.topic])};
  }catch(error){
   if((error as NodeJS.ErrnoException).code==="ENOENT")withheld.add(source.pluginId);
   else failures.set(source.pluginId,error);
   return source;
  }
 });
 const closure=runtimeComponentClosure(components,playgroundClosureRootsV1(playground,scope));
 if(!closure.includes(playground.pluginId))throw Error(`Selected playground plugin outside closure: ${playground.pluginId}`);
 for(const id of closure)if(failures.has(id))throw Error(`Selected playground descriptor cannot be read: ${id}`,{cause:failures.get(id)});
 return {selected:new Set(closure),withheld:closure.filter(id=>withheld.has(id))};
}

/** 🔁️ Describes the withheld components of a playground variant again from freshly built bytes and regenerates the catalog, so that they are admitted before the boot selects its components; every other plugin stays withheld with its diagnostic. Returns the catalog root the run goes on with.
 * @see ./🧪️tests/🟦️.ts
 * @see ../📽️projection/🟦️.ts `renderCatalogFiles` */
export async function readmitPlaygroundClosureV1(workspace:string,catalog:string,variant:string,scope:"boot"|"full",ports:ReadmissionPortsV1):Promise<string>{
 const inspect=ports.inspect??(async(root:string,_variant:string,selected:readonly string[])=>{
  const {generatePluginRegistryReport}=await import("../🔎️discovery/🟦️.ts");
  return generatePluginRegistryReport(root,{staleChannel:"exclude",selectedPluginIds:selected}).diagnostics;
 });
 const initialScope=withheldClosureV1(workspace,catalog,variant,scope),initial=(await inspect(workspace,variant,[...initialScope.selected])).filter(row=>initialScope.selected.has(row.pluginId)),stale=initialScope.withheld;
 const retryable=(row:DiagnosticRowV1)=>row.code==="stale-channel"||row.code==="stale-channel-dependency"||row.code==="invalid-descriptor"&&row.detail==="descriptor file is missing";
 if(initial.some(row=>!retryable(row)||!stale.includes(row.pluginId)))throw Error(`Selected catalogue findings cannot be readmitted: ${initial.map(row=>row.pluginId).join(", ")}`);
 if(!stale.length)return catalog;
 if(initial.length){
  console.log(`[readmission] describing ${stale.join(", ")} again for the current app channel / ${stale.join(", ")} werden für den aktuellen App-Kanal neu beschrieben`);
  await ports.describe(stale);
 }
 const next=await ports.regenerate(),nextScope=withheldClosureV1(workspace,next,variant,scope);
 const remaining=(await inspect(workspace,variant,[...nextScope.selected])).filter(row=>nextScope.selected.has(row.pluginId));
 if(nextScope.withheld.length||remaining.length)throw Error(`Still withheld after description: ${[...new Set([...nextScope.withheld,...remaining.map(row=>row.pluginId)])].join(", ")} / Nach der Beschreibung weiterhin zurückgehalten`);
 return next;
}

/** ✍️ `components describe <plugin-id…>` inside the running command: writes the committed descriptor pairs of the named components.
 * @see ../../🏗️build/🧩️driver-stages/🟦️.ts `describeComponentsV1` */
export async function describeWorkspaceComponentsV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:readonly string[]):Promise<void>{
 const [{describeComponentsV1},{withRepositoryCompilerRuntimeEntriesV1},{readNativeCallerAuthorityV1},{repositoryCargoNetworkV1}]=await Promise.all([
  import("../../🏗️build/🧩️driver-stages/🟦️.ts"),
  import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts"),
  import("../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts"),
  import("../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts"),
 ]);
 const {codeRoot}=readNativeCallerAuthorityV1(invocation.capabilities);
 await withRepositoryCompilerRuntimeEntriesV1(codeRoot,invocation,control as never,()=>describeComponentsV1(workspace,invocation,readmissionDescribeSegmentsV1(pluginIds),control as never,repositoryCargoNetworkV1(invocation,workspace)));
}
