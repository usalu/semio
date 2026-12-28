/** 🧭 The planner port of the host service: opens a fact index once per content key and answers plan requests from it. Pure over a neutral build graph; the graph loader is injected. */
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {join} from "node:path";
import {canonicalJsonV1} from "../../📨️protocol/🔑️capability/🟨️.mjs";
import {stateConfigurationFromBuildGraphV1} from "../🗺️graph/🟨️.mjs";
import {buildBooleanOptionV1} from "../../../🧭️selection/📥️options/🟦️.ts";
import {taskKeysV1} from "../../../🕸️graph/🧮️derived-nodes/🎯️task-state/🟨️.mjs";
import {createReadShareV1,readKeyV1} from "../../../🕸️graph/🤝️read-share/🟦️.ts";
import {snapshotKeyV1} from "../../../📸️snapshot/📌️read/🟦️.ts";
import {footprintHoldsV1} from "../../../🧊️revision/🦶️footprint/🟦️.ts";
import {planSealKeyV1,planSealLineV1} from "../../🔏️plan-seal/🟨️.mjs";

/** 🚨 A requested target does not exist in the graph. */
export class UnknownTargetErrorV1 extends Error{constructor(target){super("Unknown target "+target);this.name="UnknownTargetErrorV1";this.code="unknown-target";this.target=target;}}

/** 🚫 A reached task names a required producer absent from the selected graph. */
export class MissingQualifiedDependencyErrorV1 extends Error{constructor(consumer,{dependency,reason}){super("Task "+consumer+" requires missing "+dependency+(reason?": "+reason:""));this.name="MissingQualifiedDependencyErrorV1";this.code="missing-qualified-dependency";this.consumer=consumer;this.dependency=dependency;if(reason!==undefined)this.reason=reason;}}

/** 🔢 Digest of the planner-relevant content of a graph. */
export function graphDigestV1(graph){return createHash("sha256").update(canonicalJsonV1(stateConfigurationFromBuildGraphV1(graph))).digest("hex");}

/** 🎯 The task reference that selects every task of the loaded slice (roster commands carry no literal task). */
export const ALL_TARGETS_V1="*:*";

/** 🎯 The tasks a roster request (`*:*`) names in a slice: for the owner selection of an invocation with literal projects and targets (`run-many`) exactly those projects times those targets that exist (what they need follows from the plan walk), for every other selection every task of the slice. A selected project without the target contributes nothing, as the tool skips it too.
 * @see ../../🧪️tests/🎯️roster-scope/🟦️.ts */
export function rosterTaskIdsV1(selection,tasks){
 if(selection?.kind!=="owners"||!Array.isArray(selection.targets)||selection.targets.length===0)return[...tasks.keys()];
 const excluded=new Set(selection.exclude??[]);
 return selection.projects.filter(name=>!excluded.has(name)).flatMap(name=>selection.targets.map(target=>name+":"+target)).filter(id=>tasks.has(id));
}

/** 📏 The resident size of a loaded graph, estimated from at most 64 evenly spread project records and doubled for the interned copy: serialising the whole graph for its size allocated a string as large as the graph (1.2 GB of JSON for 4748 projects) on every load. */
export function estimatedGraphBytesV1(graph){
 const names=Object.keys(graph.projects??{});if(!names.length)return 0;
 const count=Math.min(names.length,64);
 let bytes=0;
 for(let sample=0;sample<count;sample++){
  const name=names[Math.floor(sample*names.length/count)];
  bytes+=Buffer.byteLength(JSON.stringify(graph.projects[name]));
 }
 return Math.round(bytes/count*names.length)*2;
}

/** 🧭 Builds the port. `loadGraph({root,signal})` returns the neutral graph; `identify` may return a cheap content key, else the loaded graph's digest is the key. `taskState({root,workspace})` answers `{graph,recorder,leased?}` (the workspace graph and the task recorder; `leased(body)` runs the whole keying section under the shared lease of the image the graph is cached in, absent where nothing is leased): the keys of the planned tasks are computed on the graph and a task whose recorded key matches is not stale, the reply carries every key. `capture({root,workspace,agent,parent,dirty,cursor,signal}, body)` runs the slice load of one plan with its reads captured and answers `{result,pinned}`: the pinned revision is the plan's pin and replaces the `pin` hook. With `loadSlice({root,workspace,arguments,tool,graphPolicy,signal})` the index is only the workspace key and each plan is computed from, and returns, the graph slice the invocation selects (`{graph,generationPin}`): the loader is the single owner of the fact index of the host. */
export function createGraphPlannerPortV1({loadGraph,loadSlice,identify,bytesOf=estimatedGraphBytesV1,stale=()=>true,pin,capture,taskState,seal}){
 const indexOf=graph=>{
  const configuration=stateConfigurationFromBuildGraphV1(graph),tasks=new Map();
  for(const owner of configuration.owners)for(const task of owner.tasks)tasks.set(owner.name+":"+task.name,{id:owner.name+":"+task.name,dependsOn:task.dependsOn,...task.missingQualified?{missingQualified:task.missingQualified}:{},cacheable:task.cacheable!==false,outputs:task.outputs??[],root:owner.root,target:task.name,declaration:task.command[0]});
  return tasks;
 };
 const reads=createReadShareV1();
 return{
  async identify({root,signal}){return identify?identify({root,signal}):undefined;},
  async load({root,workspace,signal}){
   if(loadSlice)return{key:createHash("sha256").update("workspace\0"+workspace).digest("hex"),value:{tasks:new Map()},bytes:0};
   const graph=await loadGraph({root,signal});signal?.throwIfAborted();
   const tasks=indexOf(graph);
   return{key:graphDigestV1(graph),value:{tasks},bytes:bytesOf(graph)};
  },
  async plan({index,targets,revision,parent,dirty,cursor,agent,priority,signal,workspace,root,arguments:invocation,tool,graphPolicy,grant,owner,snapshot,batch,progress,wantsReport}){
   const sealKey=seal!==undefined&&capture?.repin!==undefined&&loadSlice&&invocation&&parent===undefined&&dirty===undefined?planSealKeyV1({implementation:seal.implementation,root,tool,graphPolicy,targets,arguments:invocation,snapshot:snapshotKeyV1(snapshot)}):undefined;
   let sealOutcome;
   const hit=sealKey===undefined?undefined:await(async()=>{
    const began=performance.now(),entry=await seal.store.read(sealKey);
    if(entry===undefined)return undefined;
    const verdict=await footprintHoldsV1({root,rows:entry.footprint,signal});
    if(!verdict.held){sealOutcome={key:"moved",fields:{path:verdict.moved.path}};return undefined;}
    try{return{entry,pinned:await capture.repin({revision:entry.revision,agent,signal}),checked:verdict.checked,milliseconds:Math.round(performance.now()-began)};}
    catch(error){if(error?.code!=="unknown-revision")throw error;sealOutcome={key:"repin",fields:{}};return undefined;}
   })();
   const shared=hit?undefined:loadSlice&&invocation?await reads.run(readKeyV1({batch,workspace,root,arguments:invocation,tool,graphPolicy,grant,owner,snapshot:snapshotKeyV1(snapshot),agent,parent,dirty,cursor}),{signal,onProgress:progress,wantsReport},async context=>{
    const sliceLoad=()=>loadSlice({root,workspace,arguments:invocation,tool,graphPolicy,grant,owner,snapshot,priority,signal:context.signal,onProgress:context.progress,wantsReport:context.wantsReport}),captured=capture?await capture({root,workspace,agent,parent,dirty,cursor,signal:context.signal},sliceLoad):undefined,slice=captured?captured.result:await sliceLoad();
    return{captured,slice,tasks:indexOf(slice.graph)};
   },batch!==undefined):undefined,captured=shared?.value.captured,slice=hit?hit.entry.slice:shared?.value.slice,tasks=hit?new Map(hit.entry.rows.map(row=>[row.id,row])):shared?shared.value.tasks:index.value.tasks,order=[],seen=new Set(),visiting=new Set();
   if(slice&&targets.includes(ALL_TARGETS_V1))targets=rosterTaskIdsV1(slice.graph.admission?.selection,tasks);
   for(const target of targets)if(!tasks.has(target))throw new UnknownTargetErrorV1(target);
   const excludeDependencies=invocation?.[0]==="inputs"||buildBooleanOptionV1(invocation??[],["exclude-dependencies","exclude-task-dependencies"])===true||slice?.graph?.admission?.selection?.excludeDependencies===true;
   const selected=new Set(targets),stack=[{id:undefined,dependencies:[...targets].sort().values()}];
   let steps=0;
   signal?.throwIfAborted();
   while(stack.length){
    if(signal&&++steps%4096===0){
     await new Promise(resolve=>setImmediate(resolve));
     signal.throwIfAborted();
    }
    const frame=stack[stack.length-1],next=frame.dependencies.next();
    if(next.done){
     stack.pop();
     if(frame.id!==undefined){visiting.delete(frame.id);seen.add(frame.id);order.push(frame.id);}
     continue;
    }
    const id=next.value;
    if(seen.has(id)||visiting.has(id)||!tasks.has(id))continue;
    const task=tasks.get(id);
    const missing=excludeDependencies&&!selected.has(id)?undefined:task.missingQualified?.find(row=>!excludeDependencies||!row.projectMissing);
    if(missing)throw new MissingQualifiedDependencyErrorV1(id,missing);
    visiting.add(id);
    stack.push({id,dependencies:[...task.dependsOn].sort().values()});
   }
   signal?.throwIfAborted();
   const pinned=hit?hit.pinned:captured?{revision:captured.pinned.revision.id,manifest:captured.pinned.manifest.digest,pin:captured.pinned.pin}:pin?await pin({workspace,root,agent,targets,order,parent,dirty,cursor,signal}):undefined;
   revision=pinned?.revision??revision;
   const declarationsOnly=tool==="semio"&&invocation?.[0]==="inputs";
   let keys,staleSet;
   if(declarationsOnly){
    staleSet=new Set(order);
   }else if(taskState){
    const state=await taskState({root,workspace}),section=async()=>{
     await state.graph.verify?.({signal});
     const boundary=invocation?.indexOf("--")??-1,forwarded=boundary<0?[]:invocation.slice(boundary+1);
     keys=await taskKeysV1({graph:state.graph,tasks,order,forwarded,signal});
     const fresh=await state.recorder.upToDate(workspace,new Map([...keys].filter(([id])=>tasks.get(id).cacheable)));
     staleSet=new Set(order.filter(id=>!fresh.has(id)||!tasks.get(id).outputs.every(output=>existsSync(join(root,output)))));
    };
    await(state.leased===undefined?section():state.leased(section));
   }else{
    const stales=await stale({workspace,ids:order,revision,signal});
    staleSet=new Set(stales===true?order:stales||[]);
   }
   const loadStats=slice?.stats,sliceDocument=slice===undefined?undefined:(({stats,...rest})=>rest)(slice);
   if(hit)sealOutcome={key:"reused",fields:{tasks:order.length,rows:hit.checked,milliseconds:hit.milliseconds}};
   else if(sealKey!==undefined&&captured&&sliceDocument){
    try{
     const entry={version:1,key:sealKey,revision:captured.pinned.revision.id,rows:[...tasks.values()],slice:sliceDocument,footprint:captured.footprint,sealedAtMs:Date.now()},written=await seal.store.write(sealKey,entry);
     sealOutcome=written.written?{key:"written",fields:{tasks:order.length,rows:captured.footprint.length,bytes:written.bytes}}:{key:"refused",fields:{reason:written.reason}};
    }catch(error){sealOutcome={key:"refused",fields:{reason:String(error?.code??error?.message??error)}};}
   }
   return{stats:{captureFiles:captured?.pinned.manifest.entries.length??0,captureProbes:captured?.probes??0,unstaged:captured?.unstaged.length??0,...sealOutcome?{seal:{...sealOutcome,line:planSealLineV1(sealOutcome.key,sealOutcome.fields)}}:{},...loadStats===undefined?{}:{load:loadStats}},...pinned?.manifest?{manifest:pinned.manifest}:{},...pinned?.pin?{pin:pinned.pin}:{},...sliceDocument?{slice:sliceDocument}:{},revision:revision??createHash("sha256").update(canonicalJsonV1({workspace,key:index.key,generation:slice?.generationPin??null})).digest("hex"),tasks:order.map(id=>{const task=tasks.get(id);return{id,dependsOn:task.dependsOn.filter(dep=>tasks.has(dep)).sort(),cacheable:task.cacheable,outputs:task.outputs,stale:staleSet.has(id),...keys?{key:keys.get(id)??null}:{}};})};
  },
 };
}
