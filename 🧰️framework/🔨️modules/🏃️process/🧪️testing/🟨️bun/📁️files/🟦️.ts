import{availableParallelism}from"node:os";
import{isAbsolute,join,relative,resolve,sep}from"node:path";
import{lstatSync}from"node:fs";
import{types}from"node:util";
import{describeTestFileExceededV1,type TestFileMemoryV1}from"../../👷️workers/📏️file-budgets/🟦️.ts";
import{captureOwnedCommandResultV1,type OwnedCommandCaptureV1,type OwnedCommandSpawnHookV1}from"../../../🎛️owned-execution/🟦️.ts";
import{deathCauseV1,ownedDeathNoteV1,wardenKillSenderV1}from"../../../🎛️owned-execution/🪦️death-note/🟦️.ts";
import{hostCapacityDirectoryV1}from"../../../🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import{requireIssuedResourceControlInvocationV1,withIssuedResourceOperationV1,withRequestedIssuedResourceControlV1,scriptInvocationEnvironment,scriptProcessEnvironment,readIssuedScriptProcessEnvelopeV1}from"../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type{ScriptInvocation}from"../../../🧭️routing/📥️invocation/🟦️.ts";
import type{ResourceLeaseControl}from"../../../🔒️leases/🟦️.ts";
import{checkResourceLeaseControl}from"../../../🔒️leases/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with { type: "json" };
import { runtimeSupportsV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import { runtimeTestArgumentsV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";
const contract=structuredClone(schema);
/** 🛑️ The longest per-test timeout a selection admits, read from its schema. */
export const OWNED_BUN_TIMEOUT_CEILING_MILLISECONDS_V1:number=contract.definitions.Selection.properties.timeoutMilliseconds.maximum;

/** 🧮️ Bounds actual file concurrency and both per-child and complete-cohort output. */
export interface OwnedBunFilesPolicyV1{readonly version:1;readonly maximumParallelFiles:number;readonly maximumFileOutputBytes:number;readonly maximumFileOutputLines:number;readonly overflow?:"refuse"|"elide";readonly maximumTotalOutputBytes:number}
/** 📋️ Selects explicit test files beneath one caller's working directory and live Original phase; `timeoutMilliseconds` bounds every test of a file and `capabilities` are authored string grants every child birth receives beside the caller's own. */
export interface OwnedBunFilesRequestV1{readonly invocation:ScriptInvocation;readonly control:ResourceLeaseControl;readonly cwd:string;readonly files:readonly string[];readonly arguments:readonly string[];readonly timeoutMilliseconds?:number;readonly capabilities?:Readonly<Record<string,string>>;readonly launches?:readonly(readonly string[])[];readonly environment:Readonly<Record<string,string|undefined>>;readonly policy:OwnedBunFilesPolicyV1;readonly memory?:TestFileMemoryV1;readonly remote?:OwnedBunFilesRemoteV1;readonly onFileResult:(result:OwnedBunFileResultV1,index:number,control:ResourceLeaseControl)=>Promise<void>}
/** 📬️ Returns terminal child DATA in authored file order without escaping a process owner. */
export interface OwnedBunFileResultV1{readonly file:string;readonly capture:OwnedCommandCaptureV1;readonly terminationNote?:string;readonly memory?:Readonly<{peakMegabytes:number;ceilingMegabytes:number;exceeded:boolean}>}

/** 🌐️ Hands files to other machines while the local lanes run the rest: `width` files are offered at once (each by its own lane), `take` answers the terminal result of a file that ran elsewhere or `undefined` when it must run here, and `measure` hears how long a file took here. A file `take` keeps here goes to the local lanes, which never wait for a file that is still out. */
export interface OwnedBunFilesRemoteV1{readonly width:number;readonly take:(file:string,index:number,signal:AbortSignal)=>Promise<OwnedBunFileResultV1|undefined>;readonly measure?:(file:string,seconds:number)=>void|Promise<void>}

/** 🔐️ Captures closed primitive policy fields before any deferred child work. */
export function readOwnedBunFilesPolicyV1(value:unknown):OwnedBunFilesPolicyV1{
 if(!value||typeof value!=="object"||types.isProxy(value)||![Object.prototype,null].includes(Object.getPrototypeOf(value)))throw Error("Plain owned Bun policy required");const row:Record<string,unknown>=Object.create(null);
 const keys=Reflect.ownKeys(value);if(keys.length>6)throw Error("Finite Bun policy fields required");for(const key of keys){if(typeof key!=="string")throw Error("String Bun policy fields required");const field=Object.getOwnPropertyDescriptor(value,key);if(!field||!("value"in field)||!field.enumerable)throw Error("Primitive Bun policy fields required");row[key]=field.value;}
 if(validateJsonSchemaSubset(contract.definitions.Policy,row,contract).length)throw Error("Complete finite owned Bun policy required");const policy=row as unknown as OwnedBunFilesPolicyV1;if(policy.maximumFileOutputBytes>policy.maximumTotalOutputBytes||policy.maximumParallelFiles*policy.maximumFileOutputBytes>contract.definitions.Protocol.const.maximumBufferedOutputBytes)throw Error("Coherent bounded Bun output policy required");return Object.freeze(policy);
}

/** 🪪️ The capabilities every child birth receives: the caller's own, the authored string grants and the declared nested Repo launches appended to (never replacing) the caller's launches, so a child can start exactly those and its caller's. */
function childCapabilitiesV1(parent:object,selection:Readonly<{capabilities?:Readonly<Record<string,string>>;launches?:readonly(readonly string[])[]}>):object|undefined{
 if(selection.capabilities===undefined&&selection.launches===undefined)return undefined;
 const launches=[...((parent as {launches?:readonly(readonly string[])[]}).launches??[])];
 for(const launch of selection.launches??[])if(!launches.some(owned=>JSON.stringify(owned)===JSON.stringify(launch)))launches.push([...launch]);
 return{...parent,...selection.capabilities,...(selection.launches===undefined?{}:{launches})};
}

/** 🧪️ Gives each file its own genuine received process birth while retaining the caller through every child drain. */
export function runOwnedBunFilesV1(options:OwnedBunFilesRequestV1):Promise<readonly OwnedBunFileResultV1[]>{
 try{
  const invocation=options.invocation,control=options.control;requireIssuedResourceControlInvocationV1(control,invocation);
  const onFileResult=options.onFileResult;if(typeof onFileResult!=="function")throw Error("Actual owned Bun terminal result sink required");
  const policy=readOwnedBunFilesPolicyV1(options.policy),selection=Object.freeze({version:1,cwd:options.cwd,files:Object.freeze([...options.files]),arguments:Object.freeze([...options.arguments]),...(options.timeoutMilliseconds===undefined?{}:{timeoutMilliseconds:Math.min(options.timeoutMilliseconds,OWNED_BUN_TIMEOUT_CEILING_MILLISECONDS_V1)}),...(options.capabilities===undefined?{}:{capabilities:Object.freeze({...options.capabilities})}),...(options.launches===undefined||!options.launches.length?{}:{launches:Object.freeze(options.launches.map(launch=>Object.freeze([...launch])))})}),environment=Object.freeze({...options.environment});
  if(validateJsonSchemaSubset(contract.definitions.Selection,selection,contract).length||!runtimeSupportsV1("test")||!isAbsolute(selection.cwd)||[selection.cwd,...selection.files].some(path=>path.length>contract.definitions.Protocol.const.maximumPathCodeUnits||path.includes("\0")))throw Error("Explicit finite owned Bun file selection required");
  const cwd=resolve(selection.cwd),files=selection.files.map(file=>{const local=relative(cwd,file);if(!isAbsolute(file)||local===".."||local.startsWith(".."+sep)||isAbsolute(local))throw Error("Bun file must belong to the actual working directory");return resolve(file);});
  if(new Set(files).size!==files.length)throw Error("Unique actual Bun files required");
  return withIssuedResourceOperationV1(control,async()=>{
   for(const file of files){checkResourceLeaseControl(control);const stat=lstatSync(file);if(!stat.isFile()||stat.isSymbolicLink()||stat.size>contract.definitions.Protocol.const.maximumSourceBytes)throw Error("Bounded regular Bun source file required");}
   const cancellation=new AbortController();return withRequestedIssuedResourceControlV1(control,0,async phase=>{
    const results=new Array<OwnedBunFileResultV1>(files.length),started=performance.now(),remote=options.remote;const granted=childCapabilitiesV1(invocation.capabilities,selection);let next=0,total=0,failed=false,failure:unknown,remoteLanes=0;
    if(remote!==undefined&&(!Number.isInteger(remote.width)||remote.width<1||typeof remote.take!=="function"))throw Error("Actual owned Bun remote port required");
    const retry:number[]=[],waiting:(()=>void)[]=[],wake=():void=>{for(const resume of waiting.splice(0))resume();},fail=(error:unknown):void=>{if(!failed){failed=true;failure=error;cancellation.abort(error);}wake();};
    const settle=async(index:number,result:OwnedBunFileResultV1):Promise<void>=>{
     total+=Buffer.byteLength(result.capture.stdout)+Buffer.byteLength(result.capture.stderr);if(total>policy.maximumTotalOutputBytes)throw Error("Owned Bun cohort output limit exceeded");results[index]=result;
     await withRequestedIssuedResourceControlV1(phase,0,actual=>onFileResult(result,index,actual));
     await phase.publish({resource:"bun:test:file:"+index,mode:"shared",elapsedMs:performance.now()-started});await phase.yieldContinuation();checkResourceLeaseControl(phase);
    };
    const local=async(index:number):Promise<void>=>{const file=files[index];if(file===undefined)throw refuseProcessV1("invalid","testing.exact-admitted-bun-file-required");
     checkResourceLeaseControl(phase);let childPid:number|undefined, childBorn=0;
     const began=performance.now(),run=(onSpawn?:OwnedCommandSpawnHookV1)=>captureOwnedCommandResultV1(process.execPath,[...runtimeTestArgumentsV1([file],selection.timeoutMilliseconds===undefined?undefined:{timeoutMilliseconds:selection.timeoutMilliseconds}),...selection.arguments],cwd,{control:phase,env:granted===undefined?scriptInvocationEnvironment(invocation,environment):scriptProcessEnvironment({...readIssuedScriptProcessEnvelopeV1(invocation),capabilities:granted},environment),output:{maximumBytes:policy.maximumFileOutputBytes,maximumLines:policy.maximumFileOutputLines,overflow:policy.overflow??"refuse"},onSpawn:(pid,kill)=>{childPid=pid;childBorn=Date.now();return onSpawn?.(pid,kill);}});
     let capture:OwnedCommandCaptureV1,memory:OwnedBunFileResultV1["memory"];
     if(!options.memory)capture=await run();
     else{
      const limits=options.memory.limits(file),slot=await options.memory.gate.enter(limits.budgetMegabytes);let hit=0,peak=0;
      try{checkResourceLeaseControl(phase);capture=await run((pid,kill)=>{const done=options.memory!.watch.watch(pid,limits.ceilingMegabytes,megabytes=>{hit=megabytes;kill();},slot.raise);return()=>{peak=done().peakMegabytes;};});}
      finally{slot.release();}
      if(hit>0)capture=Object.freeze({...capture,stderr:capture.stderr+describeTestFileExceededV1(relative(cwd,file).split(sep).join("/"),hit,limits,options.memory.environment)+"\n",status:capture.status===0?null:capture.status,signal:capture.signal??"SIGKILL"});
      memory=Object.freeze({peakMegabytes:Math.max(peak,hit),ceilingMegabytes:limits.ceilingMegabytes,exceeded:hit>0});
     }
     if(remote?.measure!==undefined)void Promise.resolve().then(()=>remote.measure!(file,Math.round((performance.now()-began)/100)/10)).catch(()=>undefined);
     const death=deathCauseV1(capture.signal,capture.status);
     const alarm=childPid!==undefined&&death==="SIGKILL"&&!memory?.exceeded?wardenKillSenderV1(childPid,join(hostCapacityDirectoryV1(environment),"warden","alarms.jsonl"),Date.now(),childBorn):undefined;
     const terminationNote=death===undefined||memory?.exceeded?undefined:ownedDeathNoteV1({label:relative(cwd,file).split(sep).join("/"),pid:childPid,signal:death,status:capture.status,stderrTail:capture.stderr.slice(-500),...alarm?.action==="cancel"?{warden:alarm}:{}});
     await settle(index,Object.freeze({file,capture,...terminationNote===undefined?{}:{terminationNote},...(memory?{memory}:{})}));
    };
    const worker=async():Promise<void>=>{for(;;){
     if(failed)return;let index:number|undefined;
     if(remote===undefined)index=next<files.length?next++:undefined;
     else{index=retry.shift();if(index===undefined){if(remoteLanes===0)return;await new Promise<void>(resume=>{waiting.push(resume);});continue;}}
     if(index===undefined)return;
     try{await local(index);}catch(error){fail(error);}
    }};
    const lane=async():Promise<void>=>{try{for(;;){
     if(failed)return;const index=next++,file=files[index];if(file===undefined)return;let result:OwnedBunFileResultV1|undefined;
     try{checkResourceLeaseControl(phase);result=await remote!.take(file,index,cancellation.signal);}catch{if(failed||cancellation.signal.aborted)return;result=undefined;}
     try{if(result===undefined||result.file!==file){retry.push(index);wake();}else await settle(index,Object.freeze({...result}));}catch(error){fail(error);}
    }}finally{remoteLanes--;wake();}};
    remoteLanes=remote===undefined?0:Math.min(remote.width,files.length);const lanes=remoteLanes;
    await Promise.all([...Array.from({length:Math.min(files.length,availableParallelism(),policy.maximumParallelFiles)},worker),...Array.from({length:lanes},lane)]);if(failed)throw failure;return Object.freeze(results);
   },cancellation.signal);
  });
 }catch(error){const failure=Promise.reject(error);void failure.catch(()=>{});return failure;}
}
