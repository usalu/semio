import {callerSourcePathV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {withBuildOrchestrationTaskEnvironmentV1} from "../../../📥️caller/📤️orchestration/🟦️.ts";
import {repositoryCacheStorePartitionRootV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {createHash} from "node:crypto";
import {repoProfileV1} from "../../../⏱️profile/🟨️.mjs";
import {diagnosticsV1} from "../../../🩺️diagnostics/🟨️.mjs";
import {join,resolve} from "node:path";
import {advanceScriptInvocation,readIssuedScriptProcessEnvelopeV1,withRequestedIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readBuildMode} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {withRemovalOnlyRepositoryCacheStoreV1,withRepositoryCacheStoreV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import budgetPolicy from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import ledgerPolicy from "../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import type {BackendContextV1,BackendExecutionContextV1,BuildBackendV1} from "../../../🔌️backends/🟦️.ts";
import type { BuildCacheContextV1, BuildCacheToolV1 } from "../../../⚙️operations/📋️contract/🟦️.ts";
import type {RemoteCacheToolV1} from "../../../🌐️remote-cache/⌨️command/🟦️.ts";
import {remoteCacheBaseUrlV1,remoteCacheEffectiveUploadV1} from "../../../🌐️remote-cache/🟦️.ts";
import {refreshFleetCacheFactsV1,remoteCacheFetchV1,resolveRemoteCacheV1} from "../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {buildAffectedFilesV1,buildBooleanOptionV1,buildDispatchOptionsV1,buildExecutionOptionsV1,buildOptionV1,buildOptionsV1,affectedBuildProjectsV1,planOnlyInvocationV1,selectBuildTasksV1} from "../../../🧭️selection/🟦️.ts";
import {buildExecEnvironmentV1} from "../../../⚙️operations/🌱️exec-environment/🟦️.ts";
import {buildDryRunPlanV1,planBuildTasksV1,type BuildTaskPlanV1,type BuildTaskRequestV1,type BuildTaskV1} from "../../../🧮️task-model/🟦️.ts";
import type {NativeExecutionRequestV1} from "../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts";
import {SemioStoreV1} from "../🗄️store/🟦️.ts";
import {semioHttpRemoteV1,type SemioRemoteV1} from "../🌐️remote/🟦️.ts";
import {semioLocalExecutorV1,semioRuntimeOutputV1,type SemioEnvironmentScopeV1} from "../🚀️exec/🟦️.ts";
import {nativeSemioCacheInputsV1} from "../📥️cache-inputs/🟦️.ts";
import {withNativeSemioCacheSelectionsV1,type SemioCacheSelectionPortV1} from "../📥️cache-inputs/🔍️selection/🟦️.ts";
import {withNativeSemioActionKeysV1,type SemioActionKeyPortV1} from "../🔑️action-key/🟦️.ts";
import {runPlannedSemioTasksV1,semioInventoryV1} from "../🏁️scheduler/🟦️.ts";
import {SEMIO_POLICY_V1 as policy,semioCacheSettlementsV1} from "../🟦️.ts";
import{formatStampProtocolV1}from"../../../🧷️format-stamps/🟨️.mjs";
import{staleImplementationV1}from"../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";

const both=(en:string,de:string)=>`${en}\n${de}`,CARGO_DIRECTORIES=["CARGO_TARGET_DIR","CARGO_BUILD_TARGET_DIR","CARGO_BUILD_BUILD_DIR"],hash=(value:string)=>createHash("sha256").update(value).digest("hex");

/** 📍️ The directory of the engine's action cache inside the products partition, the one the cache ledger declares as its own area. */
export function semioStoreDirectoryV1(productsRoot:string):string{return join(productsRoot,policy.ledgerDirectory);}

/** 💶️ The bytes the ledger grants the engine's area: its share of the products partition. */
export function semioBudgetBytesV1():number{
 const area=(ledgerPolicy as {areas:readonly {id:string;budget?:{basisPoints?:number}}[]}).areas.find(row=>row.id===policy.ledgerArea),share=area?.budget?.basisPoints;
 if(share===undefined)throw Error("The cache ledger must declare the engine's area");
 return Math.floor((budgetPolicy as {partitions:{products:{maximumLogicalBytes:number}}}).partitions.products.maximumLogicalBytes*share/10000);
}

type StoreBodyV1<T>=(store:SemioStoreV1,products:Awaited<Parameters<Parameters<typeof withRepositoryCacheStoreV1>[4]>[0]>,actual:Parameters<Parameters<typeof withRepositoryCacheStoreV1>[4]>[1])=>Promise<T>;
function productsBodyV1<T>(context:BackendContextV1,body:StoreBodyV1<T>):Parameters<typeof withRepositoryCacheStoreV1<T>>[4]{
 return async(products,actual)=>{
  await products.recheck();
  if(products.root!==repositoryCacheStorePartitionRootV1(products,context.root,"products"))throw Error(both("The original declared products partition is required","Die ursprünglich deklarierte Produkt-Partition ist erforderlich"));
  return body(new SemioStoreV1(semioStoreDirectoryV1(products.root)),products,actual);
 };
}
async function openStore<T>(context:BackendContextV1,body:StoreBodyV1<T>):Promise<T>{
 return withRepositoryCacheStoreV1(context.root,"products",context.invocation,context.phase,productsBodyV1(context,body));
}
/** 🫥️ Reads or collects the products store only when its image is born (`undefined` otherwise, nothing created), for status and gc. */
async function openExistingStore<T>(context:BackendContextV1,body:StoreBodyV1<T>):Promise<T|undefined>{
 return withRemovalOnlyRepositoryCacheStoreV1(context.root,"products",context.invocation,context.phase,productsBodyV1(context,body));
}

const cache:BuildCacheToolV1=Object.freeze({
 tool:"semio",
 async status(context:BuildCacheContextV1){
  await context.progress("measuring");
  if(context.action){
   const action=context.action;
   return await openExistingStore({root:context.root,invocation:context.invocation,phase:context.phaseControl,args:[],tool:"semio"},store=>store.actionReceipt(action,context.phaseControl.signal))??{version:1 as const,tool:"semio" as const,...action,status:"missing" as const};
  }
  return await openExistingStore({root:context.root,invocation:context.invocation,phase:context.phaseControl,args:[],tool:"semio"},async store=>{const usage=await store.status();return Object.freeze({version:1 as const,tool:"semio",available:true,directory:store.directory,entries:usage.entries,bytes:usage.bytes});})??Object.freeze({version:1 as const,tool:"semio",available:false,directory:null,entries:0,bytes:0});
 },
 async clear(context:BuildCacheContextV1){const {resetSemioProductsV1}=await import("../🗄️store/🗑️reset/🟦️.ts");await resetSemioProductsV1(context.root,context.invocation,context.phaseControl);}
});

const remote:RemoteCacheToolV1=Object.freeze<RemoteCacheToolV1>({
 tool:"semio",
 protocol:"nx-self-hosted",
 probePath:"/v1/cache/semio-"+"0".repeat(64),
 render:(contract)=>Object.freeze({mechanism:"semio-engine",applied:Object.freeze([`url=${remoteCacheBaseUrlV1(contract)}`,`upload=${remoteCacheEffectiveUploadV1(contract)}`,`timeoutSeconds=${contract.timeoutSeconds}`,`retries=${contract.retries}`]),unsupported:Object.freeze(["compression","download"] as const),uploadEnforcedBy:remoteCacheEffectiveUploadV1(contract)?"none":"client"} as const)
});

/** 📣️ Retains scheduler-side failure reasons at the backend boundary. */
export function semioFailureDetailsV1(record:Readonly<{tasks:readonly Readonly<{id:string;status:string;reason?:string}>[]}>):string[]{return record.tasks.flatMap(task=>task.status==="failed"&&task.reason?[`[semio] ${task.id}: ${task.reason}`]:[]);}

/** 🪪️ Binds a request to the mode of the original caller, so every planned task carries it in its id. */
export function semioAuthorizedRequestV1(request:BuildTaskRequestV1,mode:string|undefined):BuildTaskRequestV1{return mode==="prototype"||mode==="release"?{...request,authority:mode}:request;}

/** 🧰️ The base environment of a task: its declared variables except the Cargo directories (pinned apart), the identity of the task and the tool, and the project environment of `repo-exec`. */
export function semioTaskBaseEnvironmentV1(root:string,task:BuildTaskV1,environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv{
 return {...environment,...Object.fromEntries(Object.entries(task.definition.execution.env??{}).filter(([key])=>!CARGO_DIRECTORIES.includes(key))),SEMIO_BUILD_TOOL:"semio",SEMIO_WORKSPACE_ROOT:root,SEMIO_TASK_PROJECT:task.project,SEMIO_TASK_TARGET:task.target,...(task.configuration?{SEMIO_TASK_CONFIGURATION:task.configuration}:{}),...(task.target==="repo-exec"?buildExecEnvironmentV1(task.project,task.root):{})};
}

/** 🦀️ The Cargo directories a task declares, resolved against the workspace. */
export function semioCargoDirectoriesV1(root:string,task:BuildTaskV1):Record<string,string>{
 return Object.fromEntries(CARGO_DIRECTORIES.flatMap(key=>{const value=task.definition.execution.env?.[key];return typeof value==="string"?[[key,resolve(root,value)]]:[];}));
}

async function semioDelegatedTaskPlanV1(root:string,graph:BackendExecutionContextV1["graph"],request:BuildTaskRequestV1,invocation:BackendExecutionContextV1["invocation"],phase:BackendExecutionContextV1["phase"]):Promise<BuildTaskPlanV1>{
 const {nativeTaskPlanV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
 const native=await nativeTaskPlanV1(root,graph,request,invocation,phase);
 if(native)repoProfileV1().mark("orchestration.native-reachability");
 checkResourceLeaseControl(phase);
 return native??planBuildTasksV1(graph,request);
}

/** 🧭️ Independently resolves the issued Semio selection against its admitted graph before a task may delegate. */
export async function semioOriginalReachableTasksV1(root:string,graph:BackendExecutionContextV1["graph"],invocation:BackendExecutionContextV1["invocation"],phase:BackendExecutionContextV1["phase"]):Promise<ReadonlySet<string>>{
 const original=readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {tool?:string;selection?:string[];buildMode?:string};
 if(original.tool!=="semio"||original.selection?.[0]!=="repo")throw Error(both("Original orchestration selection required","Ursprüngliche Orchestrierungsauswahl erforderlich"));
 const {resolveBuildInvocationV1,parseBuildInvocationV1}=await import("../../../🧭️invocation/🟦️.ts");
 const environment={...process.env,SEMIO_BUILD_MODE:original.buildMode};
 const selected=parseBuildInvocationV1(original.selection.slice(1),{...environment,SEMIO_BUILD_TOOL:original.tool});
 const resolved=resolveBuildInvocationV1(root,selected.args,environment);
 const request=semioAuthorizedRequestV1(await selectBuildTasksV1(root,graph,resolved.args,invocation,undefined,undefined,phase),original.buildMode);
 const plan=await semioDelegatedTaskPlanV1(root,graph,request,invocation,phase);
 return new Set(Object.keys(plan.tasks));
}

async function run(context:BackendExecutionContextV1,request:BuildTaskRequestV1,watch?:string,prepared?:BuildTaskPlanV1):Promise<void>{
 const {root,invocation,graph,phase}=context,caller=await import("../../../📥️caller/🟦️.ts"),orchestration=await import("../../../📥️caller/📤️orchestration/🟨️.mjs") as {buildOrchestrationContextV1(projects:unknown,selection:unknown):unknown;buildOrchestrationDelegatesV1(execution:unknown):boolean};
 const sourceWorkspace=callerSourcePathV1(invocation.capabilities,root);
 await refreshFleetCacheFactsV1({root});
 const resolved=resolveRemoteCacheV1({...process.env,SEMIO_WORKSPACE_ROOT:process.env.SEMIO_WORKSPACE_ROOT??root}),contract=resolved?.contract,token=resolved?.token;
 const client:SemioRemoteV1|undefined=contract?semioHttpRemoteV1({url:remoteCacheBaseUrlV1(contract),timeoutMilliseconds:contract.timeoutSeconds*1000,retries:contract.retries,...(token?{token}:{}),fetch:remoteCacheFetchV1({...process.env,SEMIO_WORKSPACE_ROOT:process.env.SEMIO_WORKSPACE_ROOT??root},{root})}):undefined,upload=contract?remoteCacheEffectiveUploadV1(contract):false;
 const remoteClient:SemioRemoteV1|undefined=client&&{get:client.get,put:upload?client.put:async()=>{}};
 const authorized=semioAuthorizedRequestV1(request,(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {buildMode?:string}).buildMode);
 const {nativeTaskPlanV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
 const native=prepared??await nativeTaskPlanV1(root,graph,authorized,invocation,phase),plan=native??planBuildTasksV1(graph,authorized);
 if(native)await advanceScriptInvocation(invocation,"build:semio:native-task-plan","running");
 const namespace=hash(JSON.stringify({selected:plan.selected,args:authorized.args,exec:authorized.exec,configuration:authorized.configuration})).slice(0,16),chain=(process.env.SEMIO_BUILD_SELECTION_CHAIN??"").split(":").filter(Boolean);
 if(chain.includes(namespace))throw Error(both("Recursive build task selection refused","Rekursive Build-Task-Auswahl abgelehnt"));
 const base=(task:BuildTaskV1)=>({...semioTaskBaseEnvironmentV1(root,task,process.env),SEMIO_BUILD_SELECTION_CHAIN:[...chain,namespace].join(":")});
 const issued=(task:BuildTaskV1,environment:NodeJS.ProcessEnv=base(task))=>{
  const result={...caller.issueBuildTaskEnvironmentV1(sourceWorkspace,invocation,task.definition.execution,task.args,environment),...semioCargoDirectoriesV1(root,task)};
  if((task.configuration==="prototype"||task.configuration==="release")&&task.configuration!==result.SEMIO_BUILD_MODE)throw Error(both(`Conflicting build modes: task ${task.id} is ${task.configuration}, the original caller is ${result.SEMIO_BUILD_MODE}`,`Widersprüchliche Build-Modi: Task ${task.id} ist ${task.configuration}, der ursprüngliche Aufrufer ist ${result.SEMIO_BUILD_MODE}`));
  return result;
 };
 let reachable:Promise<ReadonlySet<string>>|undefined;
 const authorize=async(task:BuildTaskV1)=>{
  reachable??=semioOriginalReachableTasksV1(root,graph,invocation,phase);
  if(!(await reachable).has(task.id))throw Error(both("Original orchestration task is unreachable","Ursprüngliche Orchestrierungs-Task ist nicht erreichbar"));
 };
 const scope:SemioEnvironmentScopeV1=async(task,body,dependencies)=>{
  const delegation=(task.definition.metadata as {semio?:{execution?:{kind?:string;children?:unknown}}}|undefined)?.semio?.execution;
  if(orchestration.buildOrchestrationDelegatesV1(delegation)){
   const context=orchestration.buildOrchestrationContextV1(graph.projects,{project:task.project,target:task.target,...(task.configuration?{configuration:task.configuration}:{})}) as object;
   await authorize(task);
   return withBuildOrchestrationTaskEnvironmentV1(root,invocation,phase,task.definition.execution,task.args,base(task),context,(planned,asked,actual)=>semioDelegatedTaskPlanV1(root,planned,semioAuthorizedRequestV1(asked,(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {buildMode?:string}).buildMode),invocation,actual),(environment,actual)=>body({...environment,...semioCargoDirectoriesV1(root,task)},actual.signal));
  }
  const flowGrant=(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {flowSourceGrant?:{producer:string}}).flowSourceGrant;
  if(flowGrant&&task.id===flowGrant.producer){
   const flow=await import("../../../📥️caller/🎯️flow-task/🟦️.ts"),selected={project:task.project,target:task.target,...task.configuration?{configuration:task.configuration}:{}};
   return flow.withBuildFlowTaskEnvironmentV1(root,invocation,phase,selected,task.definition.execution,task.args,base(task),(planned,asked,actual)=>semioDelegatedTaskPlanV1(root,planned,semioAuthorizedRequestV1(asked,(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {buildMode?:string}).buildMode),invocation,actual),(environment,actual)=>body({...environment,...semioCargoDirectoriesV1(root,task)},actual.signal));
  }
   const grant=(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {siteSourceGrant?:{target:string}}).siteSourceGrant;
   if(grant){
    const site=await import("../../../📥️caller/🎯️site-task/🟦️.ts"),selected={project:task.project,target:task.target,...task.configuration?{configuration:task.configuration}:{}};
    const [{isStaticArtifactProducerTaskV1},staticTask]=await Promise.all([import("../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🎫️generation/🟦️.ts"),import("../../../📥️caller/🎯️static-task/🟦️.ts")]);
    if(isStaticArtifactProducerTaskV1(selected)&&staticTask.isSelectedStaticPrerequisiteV1(grant.target,task.id,plan))return staticTask.withBuildStaticTaskEnvironmentV1(root,invocation,phase,selected,task.definition.execution,task.args,base(task),(planned,asked,actual)=>semioDelegatedTaskPlanV1(root,planned,semioAuthorizedRequestV1(asked,(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {buildMode?:string}).buildMode),invocation,actual),(environment,actual)=>body({...environment,...semioCargoDirectoriesV1(root,task)},actual.signal));
    if(site.isExactSiteTaskV1(grant.target,selected)){const {flowPrerequisiteOutcomeV1}=await import("../../../📥️caller/🎯️flow-task/🟦️.ts"),outcome=flowPrerequisiteOutcomeV1(dependencies??[]),staticOutcomes=staticTask.staticPrerequisiteOutcomesV1(dependencies??[]);return site.withBuildSiteTaskEnvironmentV1(root,invocation,phase,selected,task.definition.execution,task.args,base(task),(planned,asked,actual)=>semioDelegatedTaskPlanV1(root,planned,semioAuthorizedRequestV1(asked,(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {buildMode?:string}).buildMode),invocation,actual),(environment,actual)=>body({...environment,...semioCargoDirectoriesV1(root,task)},actual.signal),outcome,staticOutcomes.length?staticOutcomes:undefined);}
   }
  return body(issued(task));
 };
 const execute=async(store:SemioStoreV1,controller:AbortController,startWatch?:()=>void)=>{
  const cacheInputs=authorized.skipCache?undefined:await nativeSemioCacheInputsV1(root,invocation,phase,sourceWorkspace);
  const caller=invocation.capabilities as {workspaceRoot?:unknown;codeRoot?:unknown},held=typeof caller.codeRoot==="string"&&caller.codeRoot!==caller.workspaceRoot?(await import("../../../⌨️command/📥️entry/🤝️runtime-exec/🟦️.ts")).receivedExecRuntimeV1(invocation):undefined;
  const project:import("../🚀️exec/🟦️.ts").SemioCommandProjectionV1|undefined=held?async(task,command,args,body)=>{if(task.target!=="repo-exec")return body(args);const {withVerifiedExecInputProjectionV1}=await import("../../../⌨️command/🏃️task/📥️exec-input/🟦️.ts");return withVerifiedExecInputProjectionV1(invocation,phase,command,args,body);}:undefined;
  const schedule=(actionKey?:SemioActionKeyPortV1,cacheSelection?:SemioCacheSelectionPortV1)=>runPlannedSemioTasksV1(graph,authorized,plan,{actionKey,cacheInputs,cacheSelection,workspace:sourceWorkspace,store,...(remoteClient?{remote:remoteClient}:{}),inventory:signal=>semioInventoryV1(sourceWorkspace,signal),execute:semioLocalExecutorV1(root,task=>issued(task),process.execPath,scope,path=>callerSourcePathV1(invocation.capabilities,path),project),environment:process.env,now:Date.now,write:chunk=>{process.stdout.write(chunk);},runtime:semioRuntimeOutputV1(sourceWorkspace,{...process.env,SEMIO_WORKSPACE_ROOT:sourceWorkspace})},{signal:AbortSignal.any([phase.signal,invocation.control.signal,controller.signal]),onEvent:async event=>{
   checkResourceLeaseControl(phase);
   await advanceScriptInvocation(invocation,`build:semio:${event.kind}`,"running");
   if(event.kind==="end")console.log(`[semio] ${event.status} ${event.task} (${event.done}/${event.total})`);
  },...(startWatch?{onSettled:startWatch}:{})});
  const record=authorized.skipCache?await schedule():await withNativeSemioCacheSelectionsV1(root,invocation,phase,selection=>withNativeSemioActionKeysV1(root,invocation,phase,key=>schedule(key,selection)));
  const diagnostics=diagnosticsV1();
  if(diagnostics.enabled("cache"))for(const settlement of semioCacheSettlementsV1(record.tasks))diagnostics.diagnose("cache",()=>settlement);
  const yielded=record.exitCode===0?undefined:record.tasks.find(task=>task.status==="failed"&&task.exitCode===formatStampProtocolV1().exitCode);
  if(yielded)throw staleImplementationV1(both(`Task ${yielded.id} yielded: its process needs a fresh start (exit ${yielded.exitCode})`,`Task ${yielded.id} gab ab: ihr Prozess braucht einen frischen Start (Exit ${yielded.exitCode})`));
  if(record.exitCode!==0){for(const detail of semioFailureDetailsV1(record))console.error(detail);throw Error(both(`Build invocation failed (${record.exitCode}): ${record.tasks.filter(task=>task.status==="failed").map(task=>task.id).join(", ")||"cancelled"}`,`Build-Aufruf fehlgeschlagen (${record.exitCode}): ${record.tasks.filter(task=>task.status==="failed").map(task=>task.id).join(", ")||"abgebrochen"}`));}
 };
 if(watch===undefined){await openStore(context,async store=>execute(store,new AbortController()));return;}
 const selection=await import("../../../🧭️selection/🟦️.ts"),child=await import("../../../📥️caller/📤️child/🟦️.ts");
 await openStore(context,async store=>{
  const controller=new AbortController();
  await withRequestedIssuedResourceControlV1(phase,0,async childPhase=>{
   let watching:Promise<void>|undefined;
   try{
    await execute(store,controller,()=>{watching=selection.watchBuildTargetV1(root,graph,watch,invocation,childPhase,{readOwnedBuildInvocationV1:caller.readOwnedBuildInvocationV1,runOwnedBuildChildInvocationV1:child.runOwnedBuildChildInvocationV1});watching.catch(error=>controller.abort(error));});
   }finally{controller.abort();await watching?.catch(error=>{if(!controller.signal.aborted)throw error;});}
  },controller.signal);
 });
}

async function affectedSelection(context:BackendExecutionContextV1,files:readonly string[]):Promise<readonly string[]>{
 const {root,graph,invocation,phase}=context;
 const {nativeAffectedProjectsV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
 const projects=await nativeAffectedProjectsV1(root,graph,files,invocation,phase);
 if(projects===undefined)return affectedBuildProjectsV1(graph,files);
 if(files.length)await advanceScriptInvocation(invocation,"build:semio:native-affected-projects","running");
 return projects;
}

/** 🔌️ The in-house engine behind the neutral interface: it plans and keys tasks over the portable graph, restores or executes them, runs continuous tasks and watchers, issues task authority like every backend, and keeps its action cache in the products partition, where the cache ledger declares, sizes and collects it. */
export const backend:BuildBackendV1=Object.freeze({
 id:"semio",
 async setup(context:BackendContextV1){console.log(both("[semio] The in-house build engine needs no external tool to provision.","[semio] Die hauseigene Build-Engine benötigt kein externes Werkzeug."));checkResourceLeaseControl(context.phase);},
 async reset(context:BackendContextV1){await cache.clear({root:context.root,invocation:context.invocation,phaseControl:context.phase,progress:async()=>{}});const {invalidateBuildGraphV1}=await import("../../../🕸️graph/🟦️.ts");await invalidateBuildGraphV1(context.root,context.invocation,context.phase);},
 async prepareStorage(context:BackendContextV1){await openStore(context,async()=>undefined);},
 async cache(){return cache;},
 async remoteCache(){return remote;},
 async collectCache(context:Readonly<{root:string;invocation:BackendContextV1["invocation"];phase:BackendContextV1["phase"];dryRun:boolean;signal:AbortSignal}>){return await openExistingStore({root:context.root,invocation:context.invocation,phase:context.phase,args:[],tool:"semio"},async store=>{
  const result=await store.collect({maximumBytes:semioBudgetBytesV1(),dryRun:context.dryRun});
  return `${result.removedEntries} entries, ${result.removedBlobs} blobs, ${result.freedBytes} bytes${context.dryRun?" (dry run)":""}; ${result.remainingBytes} bytes remain of ${semioBudgetBytesV1()}${result.unreadable?`; ${result.unreadable} unreadable and not counted / nicht lesbar und nicht gezählt`:""}`;
 })??`0 entries, 0 blobs, 0 bytes${context.dryRun?" (dry run)":""}; the products image is not born, nothing created / Produkt-Image nicht angelegt, nichts angelegt`;},
 affectedProjects:affectedSelection,
 async execute(context:BackendExecutionContextV1){
  const {root,invocation,graph}=context,args=[...context.args],command=args[0]!;
  if(command==="inputs"){
   const {projectSemioTaskInputsV1}=await import("../../../📥️inputs/⌨️command/🟦️.ts");
   console.log(await projectSemioTaskInputsV1(root,graph,args[1]??"",invocation,context.phase));
   return;
  }
  const boundary=args.indexOf("--"),head=args.slice(0,boundary<0?undefined:boundary);
  let affectedFiles:Promise<readonly string[]>|undefined;
  const readAffectedFiles=()=>affectedFiles??=buildAffectedFilesV1(root,head,invocation,context.phase);
  const choose=()=>selectBuildTasksV1(root,graph,args,invocation,files=>affectedSelection(context,files),readAffectedFiles,context.phase);
  const mode=(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {buildMode?:string}).buildMode;
  const plannerRequest=async (operation:"run"|"run-many"|"affected"):Promise<NativeExecutionRequestV1>=>{
   const authority=mode==="prototype"||mode==="release"?mode:undefined;
   const environment=process.env.SEMIO_BUILD_MODE;
   const {nativeTaskArgumentsEnabledV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
   if(nativeTaskArgumentsEnabledV1(operation)){
    const argv=args.slice(1);
    if(operation==="affected"){
     const explicit=buildOptionsV1(head,["files"]).some(value=>value.split(",").some(Boolean));
     const query=!explicit&&!buildBooleanOptionV1(head,"all");
     return {selection:{operation:"affected-argv",argv,mode:environment,...(query?{observedFiles:await readAffectedFiles()}:{})},args:[],authority,excludeDependencies:false};
    }
    return {selection:{operation:operation==="run"?"run-argv":"run-many-argv",argv,mode:environment},args:[],authority,excludeDependencies:false};
   }
   if(operation!=="affected"){
    const {readRunRequestV1,readRunManyRequestV1}=await import("../../../🧭️selection/🏃️run-many/🟦️.ts");
    if(operation==="run"){
     const {task,...request}=readRunRequestV1(args);
     return {...request,authority,selection:{operation,task,mode:environment}};
    }
    const {projects,exclude,targets,...request}=readRunManyRequestV1(args);
    return {...request,authority,selection:{operation,projects,exclude,targets,mode:environment}};
   }
   const list=(...names:string[])=>buildOptionsV1(head,names).flatMap(value=>value.split(",").filter(Boolean));
   const all=buildBooleanOptionV1(head,"all")??false;
   const selection={operation,files:all?[]:await readAffectedFiles(),all,exclude:list("exclude"),targets:list("targets","target","t"),mode:environment};
   return {selection,configuration:buildOptionV1(head,"configuration","c"),args:boundary<0?[]:args.slice(boundary+1),authority,
    excludeDependencies:buildBooleanOptionV1(head,["exclude-dependencies","exclude-task-dependencies"])??false};
  };
  if(command==="exec"&&planOnlyInvocationV1(head)){
   const {publishExecPlanV1}=await import("../../../⚙️operations/🗓️exec-plan/🟦️.ts");
   await publishExecPlanV1(root,graph,head,invocation,context.phase);
   return;
  }
  if(planOnlyInvocationV1(head)){
   let plan:ReturnType<typeof buildDryRunPlanV1>|undefined;
   if(command==="run"||command==="run-many"||command==="affected"){
    const {nativeDryRunV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
    const native=await nativeDryRunV1(root,graph,()=>plannerRequest(command),invocation,context.phase);
    if(native instanceof Error){
     buildDispatchOptionsV1(head);
     repoProfileV1().mark("dry-run.native-refusal");
     throw native;
    }
    plan=native;
   }
   if(plan!==undefined){
    buildDispatchOptionsV1(head);
    repoProfileV1().mark("dry-run.native");
    await advanceScriptInvocation(invocation,"build:semio:native-dry-run","running");
   }else{
    const request=await choose(),untouched=command==="affected"&&!request.tasks.length;
    plan=buildDryRunPlanV1(untouched?{version:1,tasks:{},selected:[]}:planBuildTasksV1(graph,semioAuthorizedRequestV1(request,mode)));
   }
   const output=buildOptionV1(head,"graph");
   if(output&&output!=="stdout"&&output!=="true"){const {withRepositoryBuildReportV1}=await import("../../../📊️reporting/🟦️.ts");await withRepositoryBuildReportV1(root,output,plan,invocation,async artifact=>{console.log(artifact.path);});}
   else console.log(JSON.stringify(plan,null,2));
   return;
  }
  let prepared:Readonly<{requested:string[];plan:BuildTaskPlanV1;args:string[]}>|undefined,selection:BuildTaskRequestV1|undefined;
  if(command==="run"||command==="run-many"||command==="affected"){
   const {nativeExecutionPlanV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
   prepared=await nativeExecutionPlanV1(root,graph,()=>plannerRequest(command),invocation,context.phase);
   if(prepared)selection={...buildExecutionOptionsV1(head),tasks:prepared.requested,args:prepared.args};
  }
  const request=selection??await choose();
  if(command==="affected"&&!request.tasks.length){console.log("[semio] no affected tasks");return;}
  const {storeReceiptTasksV1,withStoreReceiptsV1}=await import("../../../🧾️store-receipt/🟦️.ts");
  await withStoreReceiptsV1({root,native:{invocation,control:context.phase},tasks:(await storeReceiptTasksV1(root,graph,args,invocation,readBuildMode(process.env.SEMIO_BUILD_MODE),request)).map(task=>({...task,receipt:callerSourcePathV1(invocation.capabilities,task.receipt)})),run:()=>run(context,request,context.watch,prepared?.plan),repair:task=>run(context,{...request,tasks:[task.id],args:request.tasks.includes(task.id)?request.args:[],skipCache:true,excludeDependencies:true})});
 }
});
