import {lstatSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {BundleScript,requireIssuedScriptInvocationV1,withContainedScriptInvocationV1,withHandledScriptInvocationSignalV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {frameworkOsEngineDeliveriesV1} from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import {repositoryCachePartitionRootDataV1} from "../../../../../📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {withRepositoryWasmPackageV1,withCheckedWasmPackageFileV1,type RepositoryWasmPackageV1} from "../../../../../⚡️caching/📦️artifacts/🕸️wasm/👓️reading/🟦️.ts";
import {withLazyProducerServiceV1} from "../🟦️.ts";
import { refuseDevV1 } from "../../../📖️texts/🟦️.ts";

type Channel=Readonly<{name:string;endpoint:string;secret:string}>;
type Producer=new(root:string,workspace:string,invocation:ScriptInvocation)=>BundleScript;
const channels=new WeakMap<Channel,ScriptInvocation>();

/** 🎟️ Requires the original active Puzzle producer channel and its issuing invocation. */
export function requireLazyPuzzleChannelV1(channel:Channel,invocation:ScriptInvocation):void{
  requireIssuedScriptInvocationV1(invocation);
  if(channels.get(channel)!==invocation)throw refuseDevV1("invalid","playground.live-original-puzzle-channel-required");
}

function missing(root:string,files:readonly string[]):boolean{
  let absent=false;
  for(const name of files){
    try{if(!lstatSync(join(root,name)).isFile())throw refuseDevV1("invalid","playground.expected-a-physical-engine-publication-file");}
    catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;absent=true;}
  }
  return absent;
}

/** 🧩️ Runs the catalogued Puzzle producer only on demand and retains its exact publication. */
export function withLazyPuzzleProducerV1<T>(workspace:string,invocation:ScriptInvocation,body:(channel:Channel)=>Promise<T>):Promise<T>{
  const authority=readNativeCallerAuthorityV1(invocation.capabilities);
  if(!sameCallerCheckoutV1(authority.original,workspace))throw refuseDevV1("invalid","playground.original-puzzle-workspace-required");
  const mode=authority.original.buildMode;
  if(mode!=="prototype"&&mode!=="release")throw refuseDevV1("invalid","playground.original-puzzle-build-mode-required");
  const deliveries=frameworkOsEngineDeliveriesV1(repositoryCachePartitionRootDataV1(workspace,"products"),{version:1,mode,facet:"play"});
  const delivery=deliveries.find(row=>row.id==="puzzle");
  if(!delivery)throw refuseDevV1("invalid","playground.declared-puzzle-delivery-required");
  return withLazyProducerServiceV1<RepositoryWasmPackageV1,T>(async signal=>{
    if(!missing(delivery.root,[".semio-artifact.json",...delivery.files]))return;
    const outcome=await withContainedScriptInvocationV1(invocation,attempt=>withHandledScriptInvocationSignalV1(attempt,signal,async original=>{
      const owner=join(workspace,delivery.sourceOwner);
      const {WasmScript}:{WasmScript?:unknown}=await import(pathToFileURL(join(owner,"📜️script.ts")).href);
      if(typeof WasmScript!=="function"||!(WasmScript.prototype instanceof BundleScript))throw refuseDevV1("invalid","playground.declared-puzzle-wasm-producer-required");
      await new (WasmScript as Producer)(owner,workspace,original).run([]);
    }));
    if(outcome.status==="failed")throw outcome.error;
    if(outcome.value.status==="cancelled")throw signal.reason;
  },async use=>{
    const outcome=await withContainedScriptInvocationV1(invocation,async original=>{
      const control=scriptCompilerAdmissionControlV1(original,"lazy:puzzle:publication",0);
      await withRepositoryWasmPackageV1(original,control,{version:1,sourceOwner:delivery.sourceOwner},use);
    });
    if(outcome.status==="failed")throw outcome.error;
  },withCheckedWasmPackageFileV1,async channel=>{
    channels.set(channel,invocation);
    try{return await body(channel);}finally{channels.delete(channel);}
  });
}
