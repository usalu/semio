import {readRemoteCachePolicyV1} from "../../../../🌐️remote-cache/🟦️.ts";
import {remoteCacheFetchV1} from "../../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {resolveRemoteExecutionEndpointV1,resolveRemoteExecutionSchedulerV1} from "../../../🧭️endpoint/🟦️.ts";
import {readRemoteExecutionPolicyV1} from "../../../🟦️.ts";
import contract from "../🧬️schema/🔣️.json" with {type:"json"};

const limits=contract.definitions.Protocol.const,targetPattern=new RegExp(contract.definitions.Target.pattern,"u");
const bounded=(value:string|undefined)=>value||undefined;
export type CancellationWireV1={version:1;kind:"no-endpoint"|"transport"|"invalid"}|{version:1;kind:"reply";status:number;body:unknown};
export const isCancelTargetV1=(value:string|undefined):value is string=>value!==undefined&&!/[^A-Za-z0-9-]/u.test(value)&&targetPattern.test(value);

/** 📮️ Sends one validated cancellation through the checkout's existing Fleet authority and bounds the scheduler reply. */
export async function requestRemoteCancellationV1(root:string,environment:Readonly<Record<string,string|undefined>>,target:string,join:string|undefined,signal:AbortSignal,onAttempt?:()=>Promise<void>):Promise<CancellationWireV1>{
 if(!isCancelTargetV1(target))return {version:1,kind:"invalid"};
 const policy=readRemoteExecutionPolicyV1(),cache=readRemoteCachePolicyV1(),names=policy.environment;
 const endpoint=resolveRemoteExecutionEndpointV1({root,environment})?.endpoint,named=join??bounded(environment[names.scheduler]);
 const scheduler=named??(endpoint===undefined?undefined:(await resolveRemoteExecutionSchedulerV1({root,environment},endpoint))?.url);
 if(scheduler===undefined)return {version:1,kind:"no-endpoint"};
 await onAttempt?.();
 signal.throwIfAborted();
 const authorization=bounded(environment[names.workerToken])??bounded(environment[cache.server.tokenEnvironment.write])??bounded(environment[cache.defaults.tokenEnvironment]);
 const control=AbortSignal.any([signal,AbortSignal.timeout(policy.worker.heartbeatSeconds*2000)]);
 try{
  const http=remoteCacheFetchV1({...environment,SEMIO_WORKSPACE_ROOT:root},{root,audience:"execution",roleOf:()=>"submit",maximumResponseBytes:limits.maximumBodyBytes});
  const response=await http(scheduler.replace(/\/+$/u,"")+limits.pathPrefix+target+limits.pathSuffix,{method:"POST",signal:control,headers:authorization?{authorization:`Bearer ${authorization}`}:{}});
  if(!response.ok){await response.body?.cancel().catch(()=>{});return {version:1,kind:"reply",status:response.status,body:null};}
  if(!response.body||Number(response.headers.get("content-length"))>limits.maximumBodyBytes){await response.body?.cancel().catch(()=>{});return {version:1,kind:"invalid"};}
  const reader=response.body.getReader(),decoder=new TextDecoder("utf-8",{fatal:true});
  let bytes=0,text="";
  try{
   for(;;){
    control.throwIfAborted();
    const chunk=await reader.read();
    if(chunk.done)break;
    bytes+=chunk.value.byteLength;
    if(bytes>limits.maximumBodyBytes)return {version:1,kind:"invalid"};
    text+=decoder.decode(chunk.value,{stream:true});
   }
   control.throwIfAborted();
   text+=decoder.decode();
   return {version:1,kind:"reply",status:response.status,body:JSON.parse(text)};
  }catch{control.throwIfAborted();return {version:1,kind:"invalid"};}
  finally{await reader.cancel().catch(()=>{});reader.releaseLock();}
 }catch{signal.throwIfAborted();return {version:1,kind:"transport"};}
}
