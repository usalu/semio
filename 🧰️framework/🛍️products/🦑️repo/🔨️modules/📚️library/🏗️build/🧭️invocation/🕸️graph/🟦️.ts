import{readBuildGraphAncestorSelectionV1}from"../🟦️.ts";
import{buildInvocationGraphSelectionV1,buildWholeReadReasonV1,readBuildGraphSelectionV1,type BuildGraphSelectionV1}from"../../🕸️graph/🚪️admission/🟦️.ts";
import type { BuildGraphV1 } from "../../🕸️graph/📋️model/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{checkScriptInvocation,advanceScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🕸️ The options one invocation load passes to a Graph reader. */
export type BuildInvocationGraphLoadOptionsV1={selection:BuildGraphSelectionV1;reuse:boolean;sourceRoot?:string;graph?:{policy?:"fresh"|"current";compact?:boolean;externalInputs?:readonly string[];overlayOnly?:boolean}};

/** 📖️ A Graph reader as the invocation load calls it. */
export type BuildInvocationGraphReaderV1=(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:BuildInvocationGraphLoadOptionsV1)=>Promise<BuildGraphV1>;

/** 🫧️ Reads one invocation’s selected tasks through the private overlay authority. */
export async function loadSelectedOverlayInvocationV1(root:string,args:readonly string[],original:ScriptInvocation,phaseControl:ResourceLeaseControl,externalInputs:readonly string[],read?:BuildInvocationGraphReaderV1):Promise<BuildGraphV1>{
 requireIssuedResourceControlInvocationV1(phaseControl,original);checkResourceLeaseControl(phaseControl);checkScriptInvocation(original);
 const selection=buildInvocationGraphSelectionV1(args);if(selection.kind!=="tasks"||selection.tasks.length===0)throw Error("Selected overlay task invocation required");
 const loader=read??(await import("../../🕸️graph/🟦️.ts")).loadBuildGraphV1,graph=await loader(root,original,phaseControl,{selection,reuse:false,graph:{policy:"fresh",externalInputs,overlayOnly:true}});
 checkResourceLeaseControl(phaseControl);checkScriptInvocation(original);return graph;
}

/** 🔨️ Loads only the selected graph from the project source in `sourceRoot` (a command snapshot; the live tree when absent) while every store, cache and publication stays in `root`, the original workspace; `selected` names the graph when one read serves several invocations, else the invocation's own arguments do, and the load runs through the exact current phase and Original; a reusing load reads the pinned snapshot through a Graph reader it opens itself (or the one its caller already holds), because a nested child process starts with none. */
export async function loadBuildInvocationGraphV1(root:string,args:readonly string[],original:ScriptInvocation,current:ScriptInvocation,phaseControl:ResourceLeaseControl,reuse:boolean,read?:BuildInvocationGraphReaderV1,graphPolicy?:"fresh"|"current",compact?:boolean,externalInputs?:readonly string[],selected?:BuildGraphSelectionV1,sourceRoot?:string):Promise<BuildGraphV1>{
 requireIssuedResourceControlInvocationV1(phaseControl,current);checkResourceLeaseControl(phaseControl);checkScriptInvocation(original);if(current.control!==original.control||current.policy!==original.policy)throw Error("Original nested build process control changed");
 const where=sourceRoot===undefined?{}:{sourceRoot},graphOptions={...(externalInputs===undefined?{}:{externalInputs}),...(graphPolicy?{policy:graphPolicy}:{}),...(compact?{compact}:{})},selection=selected??buildInvocationGraphSelectionV1(args),reason=buildWholeReadReasonV1(args),loader:BuildInvocationGraphReaderV1=read??(await import("../../🕸️graph/🟦️.ts")).loadBuildGraphV1,load:BuildInvocationGraphReaderV1=async(base:string,invocation:ScriptInvocation,control:ResourceLeaseControl,options:BuildInvocationGraphLoadOptionsV1)=>options.reuse?(await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts")).withRepositoryCacheStoreV1(base,"graph",invocation,control,(_store,actual)=>loader(base,invocation,actual,options)):loader(base,invocation,control,options);
 if(reason)console.error(reason);
 if((original.capabilities as {parentGraph?:unknown}).parentGraph!==undefined){
  const {readOwnedBuildInvocationV1}=await import("../../📥️caller/🪪️owned/🟦️.ts"),authority=readOwnedBuildInvocationV1(root,original,args).parentGraph!;
  const refuse=()=>refuseBuildV1("failed","invocation.original-parent-graph-identity-changed");
  const check=()=>{
   checkResourceLeaseControl(phaseControl);checkScriptInvocation(original);
   if(!reuse||process.env.SEMIO_BUILD_GRAPH_PATH!==authority.path||process.env.SEMIO_BUILD_GRAPH_DIGEST!==authority.digest)throw refuse();
  };
  check();
  if((current.capabilities as {native?:unknown}).native!==(original.capabilities as {native?:unknown}).native)throw refuseBuildV1("failed","invocation.original-nested-build-native-resources-changed");
  if(JSON.stringify(readBuildGraphSelectionV1(selection))!==JSON.stringify(buildInvocationGraphSelectionV1(args)))throw refuse();
  const [{withRepositoryCacheStoreV1},{withRepositoryBuildGraphPublicationV1,requireBuildGraphExternalInputsV1},{buildOrchestrationGraphIdentityV1}]=await Promise.all([
   import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),
   import("../../🕸️graph/🟦️.ts"),import("../../📥️caller/📤️orchestration/🟨️.mjs"),
  ]);
  check();
  const graph=await withRepositoryCacheStoreV1(root,"graph",original,phaseControl,(_store,actual)=>withRepositoryBuildGraphPublicationV1(root,actual,async(graph,digest)=>{
   check();
   const held=buildOrchestrationGraphIdentityV1(graph,authority.path,digest);
   if(held.digest!==authority.digest||held.selectionDigest!==authority.selectionDigest)throw refuse();
   if(externalInputs!==undefined)requireBuildGraphExternalInputsV1(graph,externalInputs);
   return graph;
  }));
  check();
  if(graph.admission&&JSON.stringify(readBuildGraphSelectionV1(graph.admission.selection))===JSON.stringify(readBuildGraphSelectionV1(selection)))return graph;
  await advanceScriptInvocation(original,"build:nested-selection","running");
  check();
  const child=await load(root,current,phaseControl,{selection,reuse:false,...where,graph:graphOptions});
  check();
  return child;
 }
 const ancestor=reuse?readBuildGraphAncestorSelectionV1(root,original.capabilities):undefined;
 if(ancestor&&JSON.stringify(ancestor)!==JSON.stringify(selection)){
  if((current.capabilities as {native?:unknown}).native!==(original.capabilities as {native?:unknown}).native)throw refuseBuildV1("failed","invocation.original-nested-build-native-resources-changed");
  await load(root,original,phaseControl,{selection:ancestor,reuse:true,...where,graph:graphOptions});checkResourceLeaseControl(phaseControl);checkScriptInvocation(original);await advanceScriptInvocation(original,"build:nested-selection","running");checkResourceLeaseControl(phaseControl);checkScriptInvocation(original);
  const graph=await load(root,current,phaseControl,{selection,reuse:false,...where,graph:graphOptions});checkResourceLeaseControl(phaseControl);return graph;
 }
 const graph=await load(root,current,phaseControl,{selection,reuse,...where,graph:graphOptions});checkResourceLeaseControl(phaseControl);return graph;
}
