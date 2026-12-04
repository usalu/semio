import {readRemoteCachePolicyV1} from "../../../🌐️remote-cache/🟦️.ts";
import {remoteCacheFetchV1} from "../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {fleetHeadersV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {connectGrpcV1} from "../../📡️wire/🚪️grpc/🟦️.ts";
import {resolveRemoteExecutionEndpointV1,resolveRemoteExecutionSchedulerV1} from "../../🧭️endpoint/🟦️.ts";
import {readRemoteExecutionPolicyV1} from "../../🟦️.ts";
import contract from "../🧬️schema/🔣️.json" with {type:"json"};

const limits=contract.definitions.Limits.const;
const method="build.bazel.remote.execution.v2.Capabilities/GetCapabilities";
type Environment=Readonly<Record<string,string|undefined>>;
const supplied=(environment:Environment,key:string)=>environment[key]||undefined;

async function boundedBody(response:Response,signal:AbortSignal):Promise<string|null>{
 const length=response.headers.get("content-length"),body=response.body;
 if(!body)return null;
 if(!response.ok||length!==null&&Number(length)>limits.maximumServerBytes){await body.cancel().catch(()=>{});return null;}
 const reader=body.getReader(),decoder=new TextDecoder("utf-8",{fatal:true});
 let size=0,text="";
 try{
  for(;;){
   signal.throwIfAborted();
   const chunk=await reader.read();
   signal.throwIfAborted();
   if(chunk.done)break;
   size+=chunk.value.byteLength;
   if(size>limits.maximumServerBytes)return null;
   text+=decoder.decode(chunk.value,{stream:true});
  }
  return text+decoder.decode();
 }finally{await reader.cancel().catch(()=>{});reader.releaseLock();}
}

/** 🧪️ Obtains raw protocol evidence from the existing checkout-scoped credentialed transport. */
export async function observeExecutionStatusV1(root:string,environment:Environment,join:string|undefined,signal:AbortSignal){
 const names=readRemoteExecutionPolicyV1().environment,cache=readRemoteCachePolicyV1();
 const found=resolveRemoteExecutionEndpointV1({root,environment}),endpoint=found?.endpoint;
 const named=join??supplied(environment,names.scheduler);
 const scheduler=named??(endpoint===undefined?undefined:(await resolveRemoteExecutionSchedulerV1({root,environment},endpoint))?.url)??null;
 const token=supplied(environment,cache.server.tokenEnvironment.write)??supplied(environment,cache.server.tokenEnvironment.read)??supplied(environment,cache.defaults.tokenEnvironment),worker=supplied(environment,names.workerToken);
 const redact=(value:string)=>[token,worker].reduce<string>((detail,secret)=>secret===undefined?detail:detail.split(secret).join("[redacted]"),value).slice(0,300);
 const probes=new AbortController(),control=AbortSignal.any([signal,probes.signal]);
 const callSignal=()=>AbortSignal.any([control,AbortSignal.timeout(limits.timeoutMilliseconds)]);
 const grpc=async()=>{
  if(endpoint===undefined||!/^(grpcs?|https?):\/\//u.test(endpoint))return null;
  const started=performance.now(),client=connectGrpcV1(endpoint,{sign:(name,digest)=>token?{}:fleetHeadersV1(root,"submit","execution","POST",`http://x/${name}`,digest)});
  try{
   const bytes=await client.unaryBytes(method,{}, {metadata:token?{authorization:`Bearer ${token}`}:{},timeoutMilliseconds:limits.timeoutMilliseconds,signal:callSignal()},limits.maximumCapabilityBytes);
   return {milliseconds:Math.round(performance.now()-started),bytes:Buffer.from(bytes).toString("hex"),detail:""};
  }catch(error){
   control.throwIfAborted();
   return {milliseconds:Math.round(performance.now()-started),bytes:null,detail:redact((error as Error).message)};
  }finally{client.close();}
 };
 const server=async()=>{
  if(scheduler===null)return null;
  const timeout=callSignal(),authorization=worker??token;
  try{
   const answer=await remoteCacheFetchV1({...environment,SEMIO_WORKSPACE_ROOT:root},{root,audience:"execution",roleOf:()=>"submit",maximumResponseBytes:limits.maximumServerBytes})(scheduler.replace(/\/+$/u,"")+"/status",{signal:timeout,headers:authorization?{authorization:`Bearer ${authorization}`}:{}});
   return await boundedBody(answer,timeout);
  }catch{control.throwIfAborted();return null;}
 };
 const [grpcBytes,serverBytes]=await Promise.all([grpc(),server()]).finally(()=>probes.abort());
 signal.throwIfAborted();
 return {version:1,resolution:found===undefined?null:{endpoint:found.endpoint,endpointFrom:found.endpointFrom,factsGeneration:found.factsGeneration},scheduler,grpc:grpcBytes,server:serverBytes};
}
