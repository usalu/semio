import {spawn} from "node:child_process";
import {realpath} from "node:fs/promises";
import {compileSchemaV1,createFrameDecoderV1} from "../../../🏡️resident/📨️protocol/🟨️.mjs";
import watcherSchema from "../../../🏡️resident/🧬️schema/🔣️.json" with {type:"json"};
import {nativeExclusionArgumentsV1} from "../../../🏡️resident/🔭️watch/🟨️.mjs";
import {findInstalledResidentWatcherV1} from "../../../🏡️resident/🔭️watch/🏗️provision/🔌️tools/🟨️.mjs";
import {terminateOwnedChildTree} from "../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import type {WatchSetOptionsV1} from "../../../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🌳️roots/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {profileMarkV1} from "../../../⏱️profile/🟨️.mjs";
import {refuseBuildV1} from "../../../📖️texts/🟦️.ts";
import {withRepositoryToolingStoreV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

const policy=schema.definitions.Policy.const;
const validate=compileSchemaV1(watcherSchema,"WatcherFrame");

type WatchScope={readonly selected:readonly string[];readonly projectRoots:readonly string[];readonly includeGlobal:boolean};

/** 🧭 Encodes the ASCII projection of the admitted project roots for the observer. */
export function nativeWatchScopeFrameV1(scope:WatchScope):Buffer|undefined{
 if(scope.selected.includes("."))return undefined;
 const roots=(items:readonly string[])=>[...new Set(items.filter(path=>path!=="."&&!/[^\x00-\x7f]/u.test(path)))];
 const selected=roots(scope.selected),projects=scope.includeGlobal?roots(scope.projectRoots):[];
 const limits=schema.definitions.NativeScopeRoots;
 const valid=(path:string)=>path.length<=limits.items.maxLength&&!/[^ -~]|\\/u.test(path)&&path.split("/").every(part=>part!==""&&part!=="."&&part!=="..");
 if(selected.length>limits.maxItems||projects.length>limits.maxItems||!selected.every(valid)||!projects.every(valid))return undefined;
 const bytes=(items:readonly string[])=>items.reduce((size,path)=>size+path.length+1,0)-Number(items.length!==0);
 const length=2+bytes(selected)+bytes(projects);
 if(length>policy.nativeScopeBytes)return undefined;
 const payload=Buffer.allocUnsafe(4+length);
 payload.writeUInt32BE(length);
 payload[4]=Number(scope.includeGlobal);
 payload.write(selected.join("\0")+"\n"+projects.join("\0"),5,"ascii");
 return payload;
}

/** 🔭️ Uses the pinned native observation tool when its registered installation is available. */
export async function openNativeBuildWatchV1(options:WatchSetOptionsV1,signal:AbortSignal,remaining:number|null,toolRoot=options.root,scope?:WatchScope){
 signal.throwIfAborted();
 if(Object.keys(options.layout.expanded??{}).length)return undefined;
 const binary=await installedWatcherV1(toolRoot,process.env);
 signal.throwIfAborted();
 return binary===undefined?undefined:openRegisteredWatchV1(binary,options,signal,remaining,scope&&nativeWatchScopeFrameV1(scope));
}

async function installedWatcherV1(workspace:string,environment:NodeJS.ProcessEnv):Promise<string|undefined>{
 return findInstalledResidentWatcherV1(workspace,{environment:{...environment,SEMIO_TOOL_REPO_WATCH:undefined}}).catch(error=>{
  if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;
  throw error;
 });
}

/** 🛠️ Starts the pinned observer under the Tools reader and hands its ready process to the command. */
export async function openOwnedNativeBuildWatchV1(options:WatchSetOptionsV1,invocation:ScriptInvocation,control:ResourceLeaseControl,scope:WatchScope):Promise<{close():Promise<void>}|undefined>{
 checkResourceLeaseControl(control);
 if(Object.keys(options.layout.expanded??{}).length||!await installedWatcherV1(options.root,process.env))return undefined;
 checkResourceLeaseControl(control);
 let watcher:{close():Promise<void>}|undefined;
 try{
  return await withRepositoryToolingStoreV1(options.root,invocation,control,async(store,actual)=>{
   const binary=await installedWatcherV1(options.root,store.environment);
   if(binary===undefined)return undefined;
   requireNativeStoragePathV1(store.root,binary);
   await store.recheck();
   watcher=await openRegisteredWatchV1(binary,options,control.signal,checkResourceLeaseControl(actual),nativeWatchScopeFrameV1(scope));
   profileMarkV1("watch.native.custody","tools-launch");
   return watcher;
  });
 }catch(error){await watcher?.close();throw error;}
}

/** 👁️ Observes one physical root, closing the native process before the caller releases its owned phase. */
async function openRegisteredWatchV1(binary:string,options:WatchSetOptionsV1,signal:AbortSignal,remaining:number|null,scope?:Buffer){
 const root=await realpath(options.root);
 signal.throwIfAborted();
 const child=spawn(binary,[scope===undefined?"watch":"watch-scoped","--root",root,"--latency-ms",String(policy.nativeLatencyMilliseconds),
   ...nativeExclusionArgumentsV1({rooted:options.layout.excluded})],{cwd:options.root,stdio:["pipe","pipe","inherit"],windowsHide:true});
 let stopped=false,initialized=false,failed=false,closing:Promise<void>|undefined;
 let ready!:(value:void)=>void,refuse!:(reason:unknown)=>void;
 const readiness=new Promise<void>((resolve,reject)=>{ready=resolve;refuse=reject;});
 const fail=(reason:unknown)=>{
  if(stopped||failed)return;
  failed=true;
  if(initialized)options.onError(reason);else refuse(reason);
 };
 const closed=new Promise<void>(resolve=>{
  child.once("error",fail);
  child.once("close",()=>{decoder.end();fail(refuseBuildV1("missing","watch.native.ended"));resolve();});
 });
 const close=()=>closing??=(async()=>{
  stopped=true;signal.removeEventListener("abort",abort);
  child.stdin.end();
  const grace=setTimeout(()=>terminateOwnedChildTree(child),policy.nativeStopMilliseconds);
  grace.unref?.();
  try{await closed;}finally{clearTimeout(grace);}
 })();
 const abort=()=>{refuse(signal.reason);void close();};
 const decoder=createFrameDecoderV1({
  maximumFrameBytes:policy.nativeFrameBytes,
  onError:error=>fail(refuseBuildV1("invalid","watch.native.protocol",{}, {cause:error})),
  onFrame(frame){
   if(stopped||failed)return;
   if(validate(frame).length){fail(refuseBuildV1("invalid","watch.native.protocol"));return;}
   if(frame.t==="ready"&&!initialized){
    if(frame.root!==root||frame.replay){fail(refuseBuildV1("invalid","watch.native.protocol"));return;}
    initialized=true;ready();return;
   }
   if(frame.t!=="batch"||!initialized||!Array.isArray(frame.c)){
    fail(refuseBuildV1("missing","watch.native.lost"));return;
   }
   for(const row of frame.c){
    if(stopped||failed)return;
    const path=Array.isArray(row)&&row.length===3&&typeof row[2]==="string"?row[2].replaceAll("\\","/").normalize("NFC"):undefined;
    if(path===undefined||path.startsWith("/")||path.includes("\0")||path.split("/").includes("..")){
     fail(refuseBuildV1("invalid","watch.native.protocol"));return;
    }
    if(path)options.listener(String(row[0]),path);
   }
  },
 });
 child.stdout.on("data",chunk=>decoder.push(chunk));
 child.stdin.on("error",fail);
 if(scope!==undefined)child.stdin.write(scope);
 signal.addEventListener("abort",abort,{once:true});
 if(signal.aborted)abort();
 const startup=setTimeout(()=>fail(refuseBuildV1("missing","watch.native.ready")),Math.max(1,Math.min(policy.nativeReadyMilliseconds,remaining??Infinity)));
 try{
  await readiness;signal.throwIfAborted();
  profileMarkV1("watch.native","events");
  if(scope!==undefined)profileMarkV1("watch.native.scope","project-roots");
  return {close};
 }catch(error){await close();throw error;}
 finally{clearTimeout(startup);}
}
