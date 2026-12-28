import {prepareStorybookEnginesV1} from "../🧰️preparation/🕸️engines/🟦️.ts";
import {countedCompilerCapacityRequestV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{checkScriptInvocation,createIssuedResourceControlV1,requireIssuedResourceControlRefinementV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireNativeStorageReservationV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {createRequire} from "node:module";
import {dirname,join,resolve} from "node:path";
import {lstat} from "node:fs/promises";
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {withCompilerState} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗃️state/🟦️.ts";
import {collectArtifactFiles} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🗂️files/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {stageRepositoryArtifacts,withRepositoryArtifactDestinationV1} from "../../../⚡️caching/📦️artifacts/🟦️.ts";
import {withRepositoryCacheStoreV1,type RepositoryCacheStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {withStorybookStorageV1} from "../💾️storage/🟦️.ts";
import {prepareStorybookAssets} from "../🧰️preparation/🟦️.ts";
import schema from "../💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import {assertNoOwnedStorybookMdx,assertUiStorybookDiscovery} from "../🟦️.ts";
import { runtimeFileV1, runtimeServeV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌍️serve/🟦️.ts";
import { runtimeKeyV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";

/** 🗃️ Points Vite and Storybook itself at the owned compiler state: without `CACHE_DIR` Storybook writes below `node_modules`, which is a sealed read-only generation.
 * @see https://github.com/lukeed/empathic#cache */
export function storybookCacheEnvironmentV1(directory:string):Readonly<Record<"SEMIO_VITE_CACHE_DIRECTORY"|"CACHE_DIR",string>>{return {SEMIO_VITE_CACHE_DIRECTORY:directory,CACHE_DIR:directory};}

/** 📖️ Builds and publishes Storybook inside retained dependency and product filesystem owners. */
export async function buildRepositoryStorybookV1(workspace:string,mode:string,invocation:ScriptInvocation):Promise<void>{
 if(process.env.STORYBOOK_OUTPUT_DIR!==undefined)throw Error("Storybook output belongs to the declared finite products store");prepareStorybookAssets(()=>checkScriptInvocation(invocation));assertNoOwnedStorybookMdx(workspace);const scope=process.env.STORYBOOK_SCOPE??"";await prepareStorybookEnginesV1(workspace,mode,scope,invocation);const control=scriptCompilerAdmissionControlV1(invocation,"storybook:build",600000);
 await withRepositoryCacheStoreV1(workspace,"dependencies",invocation,control,(_dependencies,dependencyPhase)=>withStorybookStorageV1(workspace,mode,scope,invocation,dependencyPhase,async(store,layout,temporary,storePhase)=>{
  const require=createRequire(join(workspace,"package.json")),manifest=require.resolve("storybook/package.json"),installed=require(manifest) as {version:string;bin:string};if(typeof installed.bin!=="string")throw Error("Original Storybook CLI entry required");const cli=join(dirname(manifest),installed.bin);
  await withCompilerState({capacity:countedCompilerCapacityRequestV1(),root:layout.state,owner:"storybook",compiler:`storybook:${installed.version}:${runtimeKeyV1()}`,configuration:scope,mode:mode as "prototype"|"release",control:storePhase,environment:store.environment,storage:store.storage,storageControl:store.control,files:[".semio-artifact.json"]},async(directory,compilerEnvironment,control)=>{
   requireNativeStoragePathV1(store.root,directory);await store.recheck();await runOwnedCommand(process.execPath,[cli,"build","-c",".storybook","--output-dir",temporary],workspace,"storybook:build",0,{deadline:control,signal:control.signal,env:{...compilerEnvironment,...storybookCacheEnvironmentV1(directory),SEMIO_STORYBOOK_BUILD:"true",STORYBOOK_DISABLE_TELEMETRY:"1"}});
   const files=await collectArtifactFiles(temporary,control.signal);let bytes=0;for(const path of files.values()){requireNativeStoragePathV1(store.root,path);bytes+=(await lstat(path)).size;}if(files.size>schema.definitions.Protocol.const.maximumOutputFiles||bytes>schema.definitions.Protocol.const.maximumOutputBytes)throw Error("Storybook deliverable exceeds finite output boundary");await store.recheck();await withRepositoryArtifactDestinationV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:control,directory:layout.output},destination=>stageRepositoryArtifacts(destination,`storybook:${mode}:${scope}`,files));
  });
 }));assertUiStorybookDiscovery(workspace);
}

/** 👁️ Native watcher events unless the container needs polling: chokidar lets `CHOKIDAR_USEPOLLING` override the configured `usePolling`, and a polled repository keeps one stat watcher per file (several GB and a pinned core without a single request served). */
export function storybookPollingDefaultV1(environment:Readonly<Record<string,string|undefined>>=process.env):string{return environment.DEVCONTAINER==="true"?"true":"false";}

/** 🔭️ Holds the prototype development compiler and bounded cache through original server settlement. */
export async function serveRepositoryStorybookV1(workspace:string,scope:string,args:readonly string[],invocation:ScriptInvocation):Promise<void>{
 if(args.some(arg=>!["--quiet","--debug","--ci","--no-manager-cache","--no-version-updates"].includes(arg)))throw Error("Storybook development arguments must preserve owned configuration and storage");prepareStorybookAssets(()=>checkScriptInvocation(invocation));await prepareStorybookEnginesV1(workspace,"prototype",scope,invocation);const control=scriptCompilerAdmissionControlV1(invocation,"storybook:dev",0);await withRepositoryCacheStoreV1(workspace,"dependencies",invocation,control,(_dependencies,dependencyPhase)=>withStorybookStorageV1(workspace,"prototype",scope,invocation,dependencyPhase,async(store,layout,_temporary,storePhase)=>{
  const require=createRequire(join(workspace,"package.json")),manifest=require.resolve("storybook/package.json"),installed=require(manifest) as {version:string;bin:string};if(typeof installed.bin!=="string")throw Error("Original Storybook CLI entry required");
  await withCompilerState({root:layout.state,owner:"storybook",compiler:`storybook:${installed.version}:${runtimeKeyV1()}`,configuration:scope,mode:"prototype",control:storePhase,capacity:null,environment:store.environment,storage:store.storage,storageControl:store.control,files:[".semio-artifact.json"]},async(directory,environment,control)=>{
   requireNativeStoragePathV1(store.root,directory);await store.recheck();const host=process.env.DEVCONTAINER==="true"?"0.0.0.0":"127.0.0.1",port=process.env.STORYBOOK_PORT??"6010",exact=["1","true"].includes(process.env.STORYBOOK_EXACT_PORT??"");
   await runOwnedCommand(process.execPath,[join(dirname(manifest),installed.bin),"dev","-c",".storybook","-p",port,...(exact?["--exact-port"]:[]),"--host",host,"--no-open",...args],workspace,"storybook:dev",0,{deadline:control,signal:control.signal,env:{...environment,SEMIO_BUILD_MODE:"prototype",...storybookCacheEnvironmentV1(directory),STORYBOOK_SCOPE:scope,STORYBOOK_DISABLE_TELEMETRY:"1",WATCHPACK_POLLING:process.env.WATCHPACK_POLLING??storybookPollingDefaultV1(),CHOKIDAR_USEPOLLING:process.env.CHOKIDAR_USEPOLLING??storybookPollingDefaultV1()}});
  });
 }));
}

/** 🌐️ Serves only the actual bounded built artifact and releases server custody on cancellation. */
export async function serveRepositoryStorybookArtifactV1(workspace:string,mode:string,scope:string,invocation:ScriptInvocation):Promise<void>{return withStorybookStorageV1(workspace,mode,scope,invocation,createIssuedResourceControlV1(invocation,"cache:entry",0),(store,layout,_temporary,actualPhase)=>serveStorybookArtifactInStorageV1(store,layout.output,actualPhase,{host:process.env.STORYBOOK_STATIC_HOST??"127.0.0.1",port:Number(process.env.STORYBOOK_PORT??"6010")}));}

/** 📡️ Serves an issued original product artifact through a cancellable bounded HTTP owner. */
export async function serveStorybookArtifactInStorageV1(store:RepositoryCacheStoreV1,output:string,phaseControl:ResourceLeaseControl,options:Readonly<{host:string;port:number;signal?:AbortSignal;ready?:(port:number)=>Promise<void>}>):Promise<void>{
 requireNativeStorageReservationV1(store.storage,store.control);requireIssuedResourceControlRefinementV1(store.control,phaseControl);const control=phaseControl,signal=options.signal?AbortSignal.any([control.signal,options.signal]):control.signal,documentRoot=requireNativeStoragePathV1(store.root,output),status=await lstat(documentRoot);await store.recheck();if(!status.isDirectory()||status.isSymbolicLink())throw Error("Built Storybook artifact required");
 const server=await runtimeServeV1({hostname:options.host,port:options.port,async fetch(request){try{signal.throwIfAborted();const pathname=decodeURIComponent(new URL(request.url).pathname),path=requireNativeStoragePathV1(documentRoot,resolve(documentRoot,"."+pathname));let file=path;try{if((await lstat(path)).isDirectory())file=join(path,"index.html");}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}requireNativeStoragePathV1(documentRoot,file);const output=runtimeFileV1(file);if(!await output.exists())return new Response("Not Found",{status:404});return new Response(output.body());}catch{return new Response("Forbidden",{status:403});}}});
 const settled=new Promise<void>((accept,reject)=>{const abort=()=>reject(signal.reason);signal.addEventListener("abort",abort,{once:true});if(signal.aborted)abort();});void settled.catch(()=>{});try{const port=server.port;if(port===undefined)throw Error("Original Storybook server port required");await options.ready?.(port);await settled;}finally{await server.stop(true);}
}
