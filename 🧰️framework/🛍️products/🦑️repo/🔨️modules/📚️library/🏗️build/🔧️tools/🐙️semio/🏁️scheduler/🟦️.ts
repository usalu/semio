import {availableParallelism} from "node:os";
import {lstat,readdir} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {gitV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🌿️git/🟦️.ts";
import {ToolErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🏃️run/🟦️.ts";
import {semioActionKeyV1,semioCanonicalV1,semioHashV1,semioSelectFilesV1,type SemioEntryV1,type SemioEventV1,type SemioRecordTaskV1,type SemioRecordV1,type SemioStatusV1} from "../🟦️.ts";
import {semioCacheInputDigestsV1,type SemioCacheInputPortV1} from "../📥️cache-inputs/🟦️.ts";
import type {SemioCacheSelectionPortV1} from "../📥️cache-inputs/🔍️selection/🟦️.ts";
import {SemioStoreV1,semioOutputAuthorityV1} from "../🗄️store/🟦️.ts";
import {packSemioEntryV1,unpackSemioEntryV1,type SemioRemoteV1} from "../🌐️remote/🟦️.ts";
import type {SemioActionKeyPortV1} from "../🔑️action-key/🟦️.ts";
import type {SemioExecutorV1,SemioDependencyGenerationV1} from "../🚀️exec/🟦️.ts";
import type {FlowGenerationOutcomeV1} from "../../../📥️caller/🎯️flow-task/🟦️.ts";
import type {StaticGenerationOutcomeV1} from "../../../📥️caller/🎯️static-task/🟦️.ts";
import {readReadinessDeclarationV1,resolveReadinessV1,watchReadinessV1,type ReadinessWatchV1} from "../../../🟢️readiness/🟦️.ts";
import {buildCacheDecisionV1,buildTaskInputsV1,planBuildTasksV1,type BuildTaskPlanV1,type BuildTaskRequestV1,type BuildTaskV1} from "../../../🧮️task-model/🟦️.ts";
import type { BuildGraphV1 } from "../../../🕸️graph/📋️model/🟦️.ts";

/** 🔌️ What a run needs from the outside: the workspace, the stores, how to list files, how to run a task body, the environment, a clock and a log. */
export type SemioPortsV1=Readonly<{workspace:string;store:SemioStoreV1;remote?:SemioRemoteV1;inventory(signal:AbortSignal):Promise<readonly string[]>;execute:SemioExecutorV1;environment:Readonly<Record<string,string|undefined>>;now():number;write(chunk:string):void;runtime?(command:string,signal:AbortSignal):Promise<string>;actionKey?:SemioActionKeyPortV1;cacheInputs?:SemioCacheInputPortV1;cacheSelection?:SemioCacheSelectionPortV1}>;
/** 🎛️ Cancellation and progress of one run. */
export type SemioHooksV1=Readonly<{signal:AbortSignal;onEvent?:(event:SemioEventV1)=>void|Promise<void>;onSettled?:()=>void|Promise<void>}>;

import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const inventoryPolicy=schema.definitions.Policy.const;
const EXCLUDED=new Set([".git",".🧬semio",".cache", ".r",".nx","node_modules","target","dist","build","coverage",".venv","__pycache__"]);
const order=(left:string,right:string)=>left<right?-1:left>right?1:0;

/** 🌳️ Whether the workspace lies inside a Git work tree, judged from the `.git` entry of it or of a parent. */
async function insideGitV1(workspace:string):Promise<boolean>{
 for(let directory=resolve(workspace);;directory=dirname(directory)){
  try{await lstat(join(directory,".git"));return true;}catch(error){const code=(error as NodeJS.ErrnoException).code;if(code!=="ENOENT"&&code!=="ENOTDIR")throw error;}
  if(dirname(directory)===directory)return false;
 }
}

/** 📚️ Lists the workspace's source files: Git's present tracked and untracked-but-not-ignored files; a walk that skips the declared excluded directories only where Git cannot be asked (the workspace is no Git work tree, or the Git tool is not installed). A Git failure inside a work tree (timeout, damaged index) fails with its reason instead of changing the file set and so the cache keys. */
export async function semioInventoryV1(workspace:string,signal?:AbortSignal):Promise<string[]>{
 signal?.throwIfAborted();
 if(await insideGitV1(workspace)){
  const files=new Set<string>(),removed=new Set<string>(),pending=Buffer.alloc(inventoryPolicy.maximumInventoryPathBytes+2);
  let length=0,records=0,totalBytes=0,result:Awaited<ReturnType<typeof gitV1>>|undefined;
  const consume=(raw:Uint8Array)=>{
   signal?.throwIfAborted();
   totalBytes+=raw.byteLength;
   if(totalBytes>inventoryPolicy.maximumInventoryBytes)throw refuseBuildV1("invalid","tools.bounded-git-inventory-required");
   const bytes=Buffer.from(raw.buffer,raw.byteOffset,raw.byteLength);
   for(let at=0;at<bytes.length;){
    const delimiter=bytes.indexOf(0,at),end=delimiter<0?bytes.length:delimiter;
    if(length+end-at>pending.length)throw Error("Bounded Git inventory path required / Begrenzter Git-Dateipfad erforderlich");
    if(delimiter<0){bytes.copy(pending,length,at,end);length+=end-at;break;}
    if(++records>inventoryPolicy.maximumInventoryRecords)throw refuseBuildV1("invalid","tools.bounded-git-inventory-required");
    if(length!==0)bytes.copy(pending,length,at,end);
    const row=length===0?bytes.toString("utf8",at,end):pending.toString("utf8",0,length+end-at),path=row.slice(2);
    if(row[1]!==" "||!path||!"HSMRCK?U".includes(row[0]!))throw refuseBuildV1("invalid","tools.closed-git-inventory-status-required");
    if(!path.split("/").some(part=>EXCLUDED.has(part))){
     if(row[0]==="R")removed.add(path);else files.add(path);
    }
    length=0;at=delimiter+1;
   }
  };
  try{result=await gitV1(["-c","core.fsmonitor=false","ls-files","-co","-d","-t","--exclude-standard","-z"],{cwd:workspace,signal,onStdoutChunk:consume});}
  catch(error){if(!(error instanceof ToolErrorV1)||error.code!=="tool-missing")throw error;}
  if(result){
   if(result.status!==0)throw refuseBuildV1("invalid","tools.git-could-not-list-the-files-of",{workspace:String(workspace),status:String(result.signal??result.status),stderr:result.stderr.trim()});
   if(length!==0)throw refuseBuildV1("invalid","tools.complete-git-inventory-required");
   for(const path of removed)files.delete(path);
   return [...files].sort(order);
  }
 }
 return semioFilesystemInventoryV1(workspace,signal);
}

/** 🌳️ Lists an independent workspace without inheriting an enclosing checkout's ignore rules. */
export async function semioFilesystemInventoryV1(workspace:string,signal?:AbortSignal):Promise<string[]>{
 const files:string[]=[],pending=[""];
 while(pending.length){
  signal?.throwIfAborted();
  const directory=pending.pop()!;
  for(const entry of await readdir(join(workspace,directory),{withFileTypes:true})){
   if(EXCLUDED.has(entry.name))continue;
   const path=directory?directory+"/"+entry.name:entry.name;
   if(entry.isDirectory())pending.push(path);else if(entry.isFile()||entry.isSymbolicLink())files.push(path);
  }
 }
 return files.sort(order);
}

type SlotWaiter={grant:()=>void;refuse:(reason:unknown)=>void;next?:SlotWaiter};

class Slots{
 private free:number;
 private first:SlotWaiter|undefined;
 private last:SlotWaiter|undefined;
 private readonly signal: AbortSignal;
 constructor(count:number,signal:AbortSignal){ this.signal=signal;
  this.free=count;
  signal.addEventListener("abort",()=>{
   for(let waiter=this.first;waiter;waiter=waiter.next)waiter.refuse(signal.reason);
   this.first=this.last=undefined;
  },{once:true});
 }
 acquire():Promise<void>{
  if(this.signal.aborted)return Promise.reject(this.signal.reason);
  if(this.free>0){this.free--;return Promise.resolve();}
  return new Promise((grant,refuse)=>{
   const waiter={grant,refuse};
   if(this.last)this.last.next=waiter;else this.first=waiter;
   this.last=waiter;
  });
 }
 release():void{
  const waiter=this.first;
  if(!waiter){this.free++;return;}
  this.first=waiter.next;
  if(!this.first)this.last=undefined;
  waiter.grant();
 }
}

type Outcome=Readonly<{status:SemioStatusV1;digest:string;flowGeneration?:FlowGenerationOutcomeV1;staticGeneration?:StaticGenerationOutcomeV1}>;
type Deferred=Readonly<{promise:Promise<Outcome>;accept(outcome:Outcome):void}>;

const READY:Outcome=Object.freeze({status:"executed",digest:"none"}),LOST:Outcome=Object.freeze({status:"failed",digest:"none"});

/** 🏗️ Runs a request: plans the closure, restores every task whose action key is cached locally or remotely, executes the others with at most `parallel` at a time, stores their outputs, skips what depends on a failure, and stops on cancellation. Continuous tasks (servers) start first, count as ready when they say so (printed marker, declared readiness probe, or their process starting), hold no slot, and run until the closure completes or the run is cancelled; tasks that depend on one wait for its readiness only. `onSettled` fires once every regular task finished without failure, which is where a watcher starts. The run record tells what each task did. */
export async function runSemioTasksV1(graph:BuildGraphV1,request:BuildTaskRequestV1,ports:SemioPortsV1,hooks:SemioHooksV1):Promise<SemioRecordV1>{
 return runPlannedSemioTasksV1(graph,request,planBuildTasksV1(graph,request),ports,hooks);
}

/** 🏁️ Executes a task closure already planned against the same issued graph. */
export async function runPlannedSemioTasksV1(graph:BuildGraphV1,request:BuildTaskRequestV1,plan:BuildTaskPlanV1,ports:SemioPortsV1,hooks:SemioHooksV1):Promise<SemioRecordV1>{
 const ids=Object.keys(plan.tasks).sort(order),total=ids.length,prerequisites=new Set(ids.flatMap(id=>plan.tasks[id]!.dependencies));
 const own=new AbortController(),signal=AbortSignal.any([hooks.signal,own.signal]),slots=new Slots(Math.max(1,request.parallel??availableParallelism()),signal);
 const records:SemioRecordTaskV1[]=[],results=new Map<string,Promise<Outcome>>(),services=new Map<string,Deferred>(),runtimes=new Map<string,Promise<string>>();
 let done=0,inventory:Promise<readonly string[]>|undefined,closing=false,failed=false;
 const continuous=(id:string)=>plan.tasks[id]!.definition.continuous===true,required=(id:string)=>prerequisites.has(id);
 const emit=async(event:Omit<SemioEventV1,"done"|"total">)=>{if(hooks.onEvent)await hooks.onEvent({...event,done,total});};
 const digest=semioCacheInputDigestsV1(ports.workspace,signal,ports.cacheInputs);
 const service=(id:string):Deferred=>{let known=services.get(id);if(!known){let accept!:(outcome:Outcome)=>void;const promise=new Promise<Outcome>(resolve=>{accept=resolve;});known={promise,accept};services.set(id,known);}return known;};
 const outputsOf=(task:BuildTaskV1)=>(task.definition.outputs??[]).map(pattern=>pattern.replaceAll("{projectRoot}",task.root==="."?"":task.root).replaceAll("{projectName}",task.project).replaceAll("{workspaceRoot}/","").replaceAll("{workspaceRoot}","").replace(/^\.\//u,"").replace(/^\/+/u,""));
 const finish=async(task:BuildTaskV1,started:number,status:SemioStatusV1,outputs:string,detail:Partial<SemioRecordTaskV1>={},flowGeneration?:FlowGenerationOutcomeV1,staticGeneration?:StaticGenerationOutcomeV1):Promise<Outcome>=>{
  if(status==="failed")failed=true;
  done++;records.push({id:task.id,status,startedMs:started,endedMs:ports.now(),...detail});
  await emit({kind:"end",task:task.id,status});
  return {status,digest:outputs,...flowGeneration?{flowGeneration}:{},...staticGeneration?{staticGeneration}:{}};
 };
 const waitFor=(dependency:string)=>continuous(dependency)?service(dependency).promise:results.get(dependency)!;
 const inherited=(task:BuildTaskV1,rows:readonly Outcome[]):readonly SemioDependencyGenerationV1[]=>Object.freeze(rows.flatMap((row,index)=>row.flowGeneration||row.staticGeneration?[Object.freeze({task:task.dependencies[index]!,...row.flowGeneration?{outcome:row.flowGeneration}:{},...row.staticGeneration?{staticOutcome:row.staticGeneration}:{}})]:[]));
 const serve=async(task:BuildTaskV1):Promise<Outcome>=>{
  const ready=service(task.id);
  const dependencies=await Promise.all(task.dependencies.map(waitFor)),started=ports.now();
  if(signal.aborted){ready.accept(LOST);return finish(task,started,"cancelled","none");}
  if(dependencies.some(row=>row.status==="failed"||row.status==="skipped"||row.status==="cancelled")){ready.accept(LOST);return finish(task,started,"skipped","none",{reason:"dependency"});}
  await emit({kind:"start",task:task.id});
  const execution=task.definition.execution,markers=typeof execution.readyWhen==="string"?[execution.readyWhen]:Array.isArray(execution.readyWhen)?(execution.readyWhen as string[]):[],declaration=markers.length?undefined:readReadinessDeclarationV1(task.definition.metadata,task.id);
  const watch:ReadinessWatchV1|undefined=declaration?watchReadinessV1(resolveReadinessV1(declaration,{...ports.environment,...(execution.env??{})},task.id),signal):undefined;
  let observed=false,tail="";const seen=new Set<string>();
  const mark=()=>{if(!observed){observed=true;ready.accept(READY);ports.write(`[semio] task-ready ${task.id}\n`);}};
  if(watch)void watch.ready.then(()=>mark(),()=>undefined);
  const write=(chunk:string)=>{
   ports.write(chunk);
   if(watch){watch.observe(chunk);return;}
   if(markers.length){tail=(tail+chunk).slice(-4096);for(const marker of markers)if(tail.includes(marker))seen.add(marker);if(seen.size===markers.length)mark();}
  };
  let result;
  try{result=await ports.execute(task,signal,write,watch||markers.length?undefined:mark,inherited(task,dependencies));}
  catch(error){watch?.stop();if(!observed)ready.accept(LOST);if(closing||signal.aborted)return finish(task,started,closing&&!hooks.signal.aborted?"executed":"cancelled","none",closing?{reason:"stopped"}:{});return finish(task,started,"failed","none",{reason:String((error as Error).message??error)});}
  watch?.stop();
  if(closing||signal.aborted){if(!observed)ready.accept(LOST);return finish(task,started,hooks.signal.aborted?"cancelled":"executed","none",{reason:"stopped"});}
  const reason=`Continuous task exited ${observed?"while required by selected tasks":"before readiness"}: ${task.id}`;
  if(!observed)ready.accept(LOST);
  if(!observed||required(task.id)||result.exitCode!==0){const row=await finish(task,started,"failed","none",{exitCode:result.exitCode,reason});own.abort(Error(reason));return row;}
  return finish(task,started,"executed","none");
 };
 const work=async(task:BuildTaskV1):Promise<Outcome>=>{
  const dependencies=await Promise.all(task.dependencies.map(waitFor)),started=ports.now();
  if(signal.aborted)return finish(task,started,"cancelled","none");
  if(dependencies.some(row=>row.status==="failed"||row.status==="skipped"||row.status==="cancelled"))return finish(task,started,"skipped","none",{reason:"dependency"});
  try{await slots.acquire();}catch{return finish(task,started,"cancelled","none");}
  try{
   signal.throwIfAborted();
   await emit({kind:"start",task:task.id});
   let decision=buildCacheDecisionV1(task,request.skipCache===true);
   const outputs=outputsOf(task),declared=task.definition.outputs,optional=(task.definition.metadata as {semio?:{optionalOutputs?:unknown}}|undefined)?.semio?.optionalOutputs===true;
   const refuseMissing=task.definition.cache===true&&!optional;
   let key:string|undefined;
   if(decision.cache){
    const inputs=buildTaskInputsV1(graph,task);
    if(inputs.some(input=>input.kind==="unsupported"||input.kind==="runtime"&&!ports.runtime))decision={cache:false,reason:"unsupported-input"};
    else{
     inventory??=ports.inventory(signal);
     const paths=await inventory,include=inputs.flatMap(input=>input.kind==="file"&&!input.exclude?[input.pattern]:[]),exclude=[...inputs.flatMap(input=>input.kind==="file"&&input.exclude?[input.pattern]:[]),...outputs.flatMap(path=>[path,path+"/**"])];
     const files=await ports.cacheSelection?.(paths,include,exclude,signal)??semioSelectFilesV1(paths,include,exclude);
     const digests=await digest(files),rows=files.map((path,index)=>[path,digests[index]!] as const);
     const external=inputs.flatMap(input=>input.kind==="external"?input.names.map(name=>[`external:${name}`,semioHashV1(semioCanonicalV1((graph.externalNodes??{})[name]??(graph.externalNodes??{})["npm:"+name]??null))] as const):[]);
     const runtime=await Promise.all(inputs.flatMap(input=>input.kind==="runtime"?[input.command]:[]).map(async command=>{let known=runtimes.get(command);if(!known){known=ports.runtime!(command,signal);runtimes.set(command,known);}return [`runtime:${command}`,await known] as const;}));
     signal.throwIfAborted();
     key=await (ports.actionKey??semioActionKeyV1)({task:task.id,execution:task.definition.execution,args:task.args,outputs:declared??[],files:rows,environment:[...inputs.flatMap(input=>input.kind==="environment"?[[input.name,ports.environment[input.name]??""] as const]:[]),...external,...runtime],dependencies:task.dependencies.map((dependency,index)=>[dependency,dependencies[index]!.digest] as const)},signal);
    }
   }
   const accepts=key===undefined?undefined:semioOutputAuthorityV1(ports.workspace,task.id,outputs,signal);
   const restore=async(entry:SemioEntryV1,source:"local"|"remote",control=signal)=>{await ports.store.restore(ports.workspace,entry,control);return finish(task,started,"restored",entry.digest,{source,key:entry.key});};
   const execute=async(_owner:boolean,held:AbortSignal=signal,entry?:SemioEntryV1):Promise<Outcome>=>{
    if(entry)return restore(entry,"local",held);
    let result;
    try{result=task.definition.execution.kind==="noop"?{exitCode:0}:await ports.execute(task,held,ports.write,undefined,inherited(task,dependencies));}
    catch(error){if(signal.aborted)return finish(task,started,"cancelled","none");return finish(task,started,"failed","none",{reason:String((error as Error).message??error)});}
    if(result.exitCode!==0)return finish(task,started,"failed","none",{exitCode:result.exitCode});
    const captured=await ports.store.capture(ports.workspace,task.id,key??"0".repeat(64),outputs,key!==undefined,held);
    held.throwIfAborted();
    if(captured.missing.length&&refuseMissing)return finish(task,started,"failed","none",{reason:`Declared output was not produced: ${captured.missing.join(", ")}`});
    if(key!==undefined){
     await ports.store.publish(captured.entry);
     if(ports.remote&&request.skipRemoteCache!==true){
      try{await ports.remote.put(key,await packSemioEntryV1(captured.entry,sha=>ports.store.readBlob(sha),held),held);}
      catch{held.throwIfAborted();}
      held.throwIfAborted();
     }
    }
    return finish(task,started,"executed",captured.entry.digest,key?{key}:{},result.flowGeneration,result.staticGeneration);
   };
   if(decision.cache&&key!==undefined){
    const local=await ports.store.lookup(key,accepts,signal);
    if(local)return await restore(local,"local");
    if(ports.remote&&request.skipRemoteCache!==true){
     try{
      const bytes=await ports.remote.get(key,signal);
      signal.throwIfAborted();
      if(bytes){
       const entry=await unpackSemioEntryV1(bytes,key,(sha,body)=>ports.store.putBlob(sha,body),accepts,signal);
       signal.throwIfAborted();await ports.store.publish(entry);return await restore(entry,"remote");
      }
     }catch{signal.throwIfAborted();}
    }
    return await ports.store.withFlight(key,signal,execute,accepts);
   }
   return await execute(true);
  }catch(error){
   if(signal.aborted)return finish(task,started,"cancelled","none");
   return finish(task,started,"failed","none",{reason:String((error as Error).message??error)});
  }finally{
   if(request.bail===true&&failed)own.abort(Error("Bail"));
   slots.release();
  }
 };
 try{
  for(const id of ids){
   if(results.has(id))continue;
   const pending=[{id,next:0}],active=new Set([id]);
   while(pending.length){
    const frame=pending.at(-1)!,task=plan.tasks[frame.id]!;
    if(frame.next<task.dependencies.length){
     const dependency=task.dependencies[frame.next++]!;
     if(results.has(dependency))continue;
     if(active.has(dependency)||!Object.hasOwn(plan.tasks,dependency))throw refuseBuildV1("invalid","tools.closed-semio-task-dependencies-required",{id:String(task.id),dependency:String(dependency)});
     active.add(dependency);pending.push({id:dependency,next:0});
    }else{
     results.set(task.id,(continuous(task.id)?serve(task):work(task)).catch(error=>{own.abort(error);throw error;}));
     pending.pop();active.delete(task.id);
    }
   }
  }
  await Promise.all(ids.filter(id=>!continuous(id)).map(id=>results.get(id)!));
  if(!failed&&!signal.aborted&&hooks.onSettled)await hooks.onSettled();
  await Promise.all(plan.selected.filter(continuous).map(id=>results.get(id)!));
 }finally{
  closing=true;own.abort(refuseBuildV1("failed","tools.the-selected-task-closure-completed"));
  await Promise.allSettled(results.values());
 }
 const cancelled=hooks.signal.aborted;
 return {version:1,exitCode:cancelled?130:failed?1:0,cancelled,tasks:records};
}
