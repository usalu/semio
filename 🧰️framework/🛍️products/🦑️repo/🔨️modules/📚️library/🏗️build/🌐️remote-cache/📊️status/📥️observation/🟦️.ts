import {withDeadline} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {remoteCacheBaseUrlV1,requireRemoteCacheShapeV1,type RemoteCacheContractV1,type RemoteCacheRenderingV1} from "../../🟦️.ts";
import {remoteCacheFetchV1,resolveAuthorisedRemoteCacheV1} from "../../🛰️fleet/🟦️.ts";
import {collectBoundedCacheBodyV1} from "../../🔐️sealed/🟦️.ts";
import type {RemoteCacheCommandContextV1,RemoteCacheToolV1} from "../../⌨️command/🟦️.ts";
import type {RemoteCacheServerStatusV1} from "../../🖥️server/🟦️.ts";
import observationLimits from "../🔣️observation.json" with {type:"json"};

type Probe={protocol:RemoteCacheToolV1["protocol"];reachable:boolean;authorized:boolean;status:number|null;milliseconds:number};
type SealedFault="server-key-unknown"|"sealed-refused";

function sealedUnavailable(response:Response):SealedFault|undefined{
 if(response.status!==503)return;
 const fault=response.headers.get("x-semio-sealed-error");
 return fault==="server-key-unknown"?fault:fault==="refused"?"sealed-refused":undefined;
}

async function probeRemoteCacheV1(contract:RemoteCacheContractV1,tool:RemoteCacheToolV1,call:typeof fetch,signal:AbortSignal):Promise<Probe>{
 const started=performance.now(),elapsed=()=>Math.round(performance.now()-started);
 try{
  const {status,reachable}=await withDeadline(contract.timeoutSeconds*1000,signal,async bounded=>{const response=await call(remoteCacheBaseUrlV1(contract)+tool.probePath,{method:"GET",signal:bounded});const reachable=sealedUnavailable(response)!=="server-key-unknown";await response.body?.cancel();return {status:response.status,reachable};});
  return {protocol:tool.protocol,reachable,authorized:status===200||status===404,status,milliseconds:elapsed()};
 }catch(error){
  if(signal.aborted)throw error;
  return {protocol:tool.protocol,reachable:false,authorized:false,status:null,milliseconds:elapsed()};
 }
}

type ServerFault=Readonly<{reason:"unreachable"|"denied"|"unsupported"|"failed"|"malformed"|SealedFault;status:number|null}>;
type ServerAnswer=Readonly<{server:RemoteCacheServerStatusV1;fault:null}>|Readonly<{server:null;fault:ServerFault}>;

/** 🩺️ Asks the running server for its own numbers through the signed fetch (the same one every cache client uses, so the request carries this machine's fleet signature or token) and names why there is no answer: unreachable, denied (401, 403), unsupported (404, 405), failed (other statuses) or malformed (not JSON or not a server status); the message comes in both languages. Cancelling the phase throws. */
async function askServerV1(contract:RemoteCacheContractV1,call:typeof fetch,signal:AbortSignal):Promise<ServerAnswer>{
 const faulted=(reason:ServerFault["reason"],status:number|null):ServerAnswer=>({server:null,fault:{reason,status}});
 return withDeadline(contract.timeoutSeconds*1000,signal,async bounded=>{
  let response:Response;
  try{response=await call(`${contract.endpoint}/status`,{signal:bounded});}
  catch(error){if(signal.aborted)throw error;return faulted("unreachable",null);}
  try{
   if(response.status!==200){await response.body?.cancel();return faulted(sealedUnavailable(response)??(response.status===401||response.status===403?"denied":response.status===404||response.status===405?"unsupported":"failed"),response.status);}
   const document=await readBoundedStatus(response);
   requireRemoteCacheShapeV1("ServerStatus",document,"Closed remote cache server status required");
   return {server:document as RemoteCacheServerStatusV1,fault:null};
  }catch(error){
   if(signal.aborted)throw error;
   return faulted(bounded.aborted?"unreachable":"malformed",response.status);
  }
 });
}

async function readBoundedStatus(response:Response):Promise<unknown>{
 const bytes=await collectBoundedCacheBodyV1(response,observationLimits.maximumServerBytes);
 return JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
}

/** 📡️ Obtains only public, redacted remote-cache observations using its normal signed transport. */
export async function observeRemoteCacheStatusV1(context:Omit<RemoteCacheCommandContextV1,"write">){
 const found=await resolveAuthorisedRemoteCacheV1({...context.environment,SEMIO_WORKSPACE_ROOT:context.environment.SEMIO_WORKSPACE_ROOT??context.root},{root:context.root,maximumResponseBytes:observationLimits.maximumServerBytes,signal:context.signal}),resolved=found.resolution;
 if(resolved===undefined)return {version:1,configured:false} as const;
 await context.progress("remote-cache:probe");
 const contract=resolved.contract,token=resolved.token,tools=await context.tools(),renderings:Record<string,RemoteCacheRenderingV1>={},call=remoteCacheFetchV1(resolved.environment,{root:context.root,maximumResponseBytes:observationLimits.maximumServerBytes});
 for(const tool of tools)renderings[tool.tool]=tool.render(contract,resolved.environment);
 const [probes,{server,fault}]=await Promise.all([
  Promise.all(tools.map(tool=>probeRemoteCacheV1(contract,tool,call,context.signal))),
  askServerV1(contract,call,context.signal),
 ]);
 return {version:1,configured:true,contract,token:{environment:contract.auth.tokenEnvironment,present:token!==undefined},renderings,probes,server,
  serverFault:fault===null?null:{reason:fault.reason,status:fault.status},
  resolution:{endpointFrom:resolved.endpointFrom,tokenFrom:resolved.tokenFrom,instanceFrom:resolved.instanceFrom,instanceRefused:resolved.instanceRefused,factsGeneration:resolved.generation,factsState:found.refresh?.state??"none"}} as const;
}

