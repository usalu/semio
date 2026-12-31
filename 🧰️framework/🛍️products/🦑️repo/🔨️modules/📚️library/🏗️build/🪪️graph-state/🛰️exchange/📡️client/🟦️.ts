import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,statSync,unlinkSync,utimesSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {GRAPH_STATE_POLICY_V1 as policy} from "../../🟦️.ts";
import {graphRefusalOfV1,type GraphRefusalV1,type GraphAnswerV1,type GraphRefusalCodeV1} from "../🧯️refusal/🟦️.ts";

const EMPTY=createHash("sha256").digest("hex");
/** ⚙️ Where the fleet cache is and what this machine may do there; `stateDirectory` holds the markers of the unreachable-or-denied breaker shared by the processes of one machine. */
export type GraphFleetSettingsV1=Readonly<{endpoint:string;instance:string;token:string|undefined;upload:boolean;stateDirectory:string}>;
/** 🚦️ Why a request gave no answer. */
export type GraphFleetFaultV1="down"|"denied"|"unsupported";
export type GraphLookupFaultV1="unavailable"|"transport"|"denied"|"record"|"blob-missing"|"blob-integrity"|"payload"|"unknown";
type GraphBlobFaultV1=Extract<GraphLookupFaultV1,"transport"|"denied"|"blob-missing"|"blob-integrity">;
type GraphResponseV1={status:number;response:Response;signal:AbortSignal};
/** 🎟️ The answer to a claim. */
export type GraphFleetClaimV1={state:"granted";untilMilliseconds:number}|{state:"held";by:string;untilMilliseconds:number;expectedMilliseconds?:number}|{state:"stored"}|{state:"full"}|{state:"unavailable";fault:GraphFleetFaultV1};

/** ⏱️ The request class and effective budget of a timed-out required upload. */
export type GraphPutTimeoutV1=Readonly<{request:"cas-put"|"action-result-put";deadlineMilliseconds:number}>;
/** 📥️ What a write ended with: stored, or the refusal with its true reason (the status and first words of the answer of the cache, no answer in time, no connection). */
export type GraphPutV1=Readonly<{stored:true}>|Readonly<{stored:false;refusal:GraphRefusalV1;timeout?:GraphPutTimeoutV1}>;

/** 📡️ The fleet cache as the graph exchange uses it. Each request has a timeout. Transport faults produce an answer and can open the shared breaker. A supplied cancellation signal rejects with its reason. */
export interface GraphFleetClientV1{
 readonly settings:GraphFleetSettingsV1;
 /** 🚦️ Whether a request would be sent now: the breaker is closed, or it is open and no probe is in flight (the next request is then the probe). */
 usable():boolean;
 /** 🔓️ Whether the breaker is open: the last request that reached the endpoint failed and no later request was answered. */
 open():boolean;
 breakerRemainingMilliseconds?():number;
 claimsUsable():boolean;
 getResult(key:string,signal?:AbortSignal):Promise<Uint8Array|"miss"|GraphFleetFaultV1>;
 getBlob(hash:string,size:number,signal?:AbortSignal,onFault?:(reason:GraphBlobFaultV1)=>void):Promise<Uint8Array|undefined>;
 hasBlob(hash:string,signal?:AbortSignal):Promise<boolean|undefined>;
 putBlob(hash:string,bytes:Uint8Array,signal?:AbortSignal):Promise<GraphPutV1>;
 putResult(key:string,bytes:Uint8Array,slot:string,expect?:string,signal?:AbortSignal):Promise<GraphPutV1>;
 claim(key:string,owner:string,ttlMilliseconds:number,expectedMilliseconds?:number):Promise<GraphFleetClaimV1>;
 renew(key:string,owner:string,ttlMilliseconds:number):Promise<"granted"|"lost"|"fault">;
 release(key:string,owner:string):Promise<void>;
 await(key:string,timeoutMilliseconds:number,signal?:AbortSignal):Promise<"stored"|"lapsed"|"timeout"|"fault">;
}

const body=(bytes:Uint8Array):BodyInit=>isOwned(bytes)?bytes:new Uint8Array(bytes),isOwned=(bytes:Uint8Array):bytes is Uint8Array<ArrayBuffer>=>bytes.buffer instanceof ArrayBuffer;
const fresh=(path:string,window:number):boolean=>{try{return Date.now()-statSync(path).mtimeMs<window;}catch{return false;}};
const remaining=(path:string,window:number):number=>{try{return Math.max(0,Math.ceil(window-(Date.now()-statSync(path).mtimeMs)));}catch{return 0;}};
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as {code?:string}).code==="EPERM";}};
const holder=(path:string):boolean=>{try{return alive(Number(JSON.parse(readFileSync(path,"utf8")).pid));}catch{return false;}};
const claimProbe=(directory:string):(()=>void)|undefined=>{
 const path=join(directory,"probe");
 for(let round=0;round<2;round++){
  try{mkdirSync(directory,{recursive:true});writeFileSync(path,JSON.stringify({pid:process.pid}),{flag:"wx"});return()=>{try{unlinkSync(path);}catch{}};}
  catch(error){if((error as {code?:string}).code!=="EEXIST")return undefined;if(holder(path))return undefined;try{unlinkSync(path);}catch{}}
 }
 return undefined;
};
const stamp=(directory:string,name:string):void=>{try{mkdirSync(directory,{recursive:true});const path=join(directory,name);writeFileSync(path,String(Date.now()));const now=new Date();utimesSync(path,now,now);}catch{}};

async function readBlobBytesV1(response:Response,size:number,signal:AbortSignal):Promise<Uint8Array|undefined>{
 const reader=response.body?.getReader();
 if(reader===undefined){signal.throwIfAborted();return undefined;}
 const cancel=()=>{void reader.cancel().catch(()=>undefined);};
 signal.addEventListener("abort",cancel,{once:true});
 try{
  signal.throwIfAborted();
  let bytes:Uint8Array|undefined,written=0;
  for(;;){
   const {done,value}=await reader.read();
   signal.throwIfAborted();
   if(done)return written===size?bytes:undefined;
   if(value.byteLength>size-written)return undefined;
   if(value.byteLength===0)continue;
   (bytes??=new Uint8Array(size)).set(value,written);
   written+=value.byteLength;
  }
 }finally{
  signal.removeEventListener("abort",cancel);
  cancel();
  reader.releaseLock();
 }
}

/** 📡️ Creates the client of one process. A lookup whose timeout fired `breaker.lateMilliseconds` or more after its deadline says the event loop of this process was stalled, not that the server was silent (the answer may have arrived unread): it is asked once more with `breaker.confirmMilliseconds` before the unreachable marker is written; a silent server and a refused connection mark at once.
 * @see ./🧪️tests/🚦️confirm/🟦️.ts */
export function createGraphFleetClientV1(settings:GraphFleetSettingsV1,world:Readonly<{fetch?:(url:string,init:RequestInit)=>Promise<Response>;onBreakerOpen?:(cause:Readonly<{code:GraphRefusalCodeV1;status:number|null}>)=>void}>={}):GraphFleetClientV1{
 const request=world.fetch??fetch,base=`${settings.endpoint}/${settings.instance}`,t=policy.timeouts,b=policy.breaker,headers=(extra:Record<string,string>={}):Record<string,string>=>({...(settings.token?{authorization:"Bearer "+settings.token}:{}),...extra});
 const faultOf=(status:number):GraphFleetFaultV1=>status===401||status===403?"denied":status===404||status===405?"unsupported":"down";
 const mark=(fault:GraphFleetFaultV1,cause?:GraphAnswerV1)=>{
  const opening=fault!=="unsupported"&&!isOpen();
  stamp(settings.stateDirectory,fault==="denied"?"denied":fault==="unsupported"?"noclaims":"down");
  if(opening&&cause!==undefined)try{const {code,status}=graphRefusalOfV1(cause),event=Object.freeze({code,status});if(world.onBreakerOpen)world.onBreakerOpen(event);else process.stderr.write("[graph-cache-breaker] "+JSON.stringify(event)+"\n");}catch{}
 };
 async function call(method:string,url:string,timeout:number,init:{body?:BodyInit;headers?:Record<string,string>;confirm?:boolean}={},signal?:AbortSignal):Promise<GraphResponseV1|GraphFleetFaultV1>{
  let answer=await attempt(method,url,timeout,init,signal);
  if("error" in answer&&answer.error==="timeout"&&init.confirm===true&&answer.late>=b.lateMilliseconds)answer=await attempt(method,url,Math.max(timeout,b.confirmMilliseconds),init,signal);
  if("error" in answer){
   if(answer.error!=="open")mark("down",answer.error);
   return "down";
  }
  return answer;
 }
 const waiting:(()=>void)[]=[];let flying=0;
 const admit=(signal?:AbortSignal):Promise<()=>void>=>{
  const take=()=>{flying++;let done=false;return()=>{if(done)return;done=true;flying--;waiting.shift()?.();};};
  if(flying<policy.requests.readsInFlightMaximum)return Promise.resolve(take());
  return new Promise((resolve,reject)=>{
   const go=()=>{signal?.removeEventListener("abort",cancel);resolve(take());},cancel=()=>{const at=waiting.indexOf(go);if(at>=0)waiting.splice(at,1);reject(signal!.reason);};
   waiting.push(go);signal?.addEventListener("abort",cancel,{once:true});
  });
 };
 const marker=(name:string)=>join(settings.stateDirectory,name),isOpen=():boolean=>fresh(marker("down"),Infinity)||fresh(marker("denied"),Infinity),probing=():boolean=>holder(marker("probe"));
 const heal=(startedMilliseconds:number,status:number)=>{for(const name of status===401||status===403?["down"]:["down","denied"])try{if(statSync(marker(name)).mtimeMs<=startedMilliseconds)unlinkSync(marker(name));}catch{}};
 async function attempt(method:string,url:string,timeout:number,init:{body?:BodyInit;headers?:Record<string,string>},signal?:AbortSignal):Promise<GraphResponseV1|{error:"timeout"|"network";late:number}|{error:"open"}>{
  signal?.throwIfAborted();
  if(isOpen()&&probing())return{error:"open"};
  const release=method==="GET"?await admit(signal):()=>{};
  const probe=isOpen()?claimProbe(settings.stateDirectory):undefined;
  if(isOpen()&&probe===undefined){release();return{error:"open"};}
  const startedMilliseconds=Date.now(),began=performance.now(),deadline=AbortSignal.timeout(timeout),requestSignal=signal===undefined?deadline:AbortSignal.any([signal,deadline]);
  try{const response=await request(url,{method,headers:headers(init.headers),signal:requestSignal,...(init.body===undefined?{}:{body:init.body})});if(response.status<500)heal(startedMilliseconds,response.status);return{status:response.status,response,signal:requestSignal};}
  catch(error){signal?.throwIfAborted();return{error:(error as {name?:string})?.name==="TimeoutError"||(error as {name?:string})?.name==="AbortError"?"timeout":"network",late:Math.max(0,Math.round(performance.now()-began-timeout))};}
  finally{release();probe?.();}
 }
 async function put(request:GraphPutTimeoutV1["request"],url:string,deadlineMilliseconds:number,init:{body:BodyInit;headers:Record<string,string>},signal?:AbortSignal):Promise<GraphPutV1>{
  const answer=await attempt("PUT",url,deadlineMilliseconds,init,signal);
  if("error" in answer&&answer.error==="open")return{stored:false,refusal:graphRefusalOfV1("network")};
  if("error" in answer){
   mark("down",answer.error);
   return{stored:false,refusal:graphRefusalOfV1(answer.error),...(answer.error==="timeout"?{timeout:{request,deadlineMilliseconds}}:{})};
  }
  if(answer.status===200)return{stored:true};
  let body="";try{body=await answer.response.text();}catch{signal?.throwIfAborted();}
  return{stored:false,refusal:graphRefusalOfV1(answer.status,body)};
 }
 const json=async<T>(response:Response):Promise<T|undefined>=>{try{return await response.json() as T;}catch{return undefined;}};
 const blobTimeout=(size:number)=>t.blobMilliseconds+Math.ceil(size/t.blobBytesPerSecond*1000);
 return Object.freeze<GraphFleetClientV1>({
  settings,
  usable(){return!isOpen()||!probing();},
  open(){return isOpen();},
  breakerRemainingMilliseconds(){return isOpen()&&probing()?t.lookupMilliseconds:0;},
  claimsUsable(){return settings.upload&&!fresh(join(settings.stateDirectory,"noclaims"),b.noClaimsMilliseconds);},
  async getResult(key,signal){
   const answer=await call("GET",`${base}/ac/${key}`,t.lookupMilliseconds,{confirm:true},signal);
   if(typeof answer==="string")return answer;
   if(answer.status!==200||signal?.aborted){await answer.response.body?.cancel().catch(()=>undefined);signal?.throwIfAborted();}
   if(answer.status===404)return "miss";
   if(answer.status!==200){const fault=faultOf(answer.status);mark(fault==="unsupported"?"down":fault,answer.status);return fault==="unsupported"?"down":fault;}
   try{const bytes=new Uint8Array(await answer.response.arrayBuffer());signal?.throwIfAborted();return bytes;}catch{signal?.throwIfAborted();mark("down");return "down";}
  },
  async getBlob(hash,size,signal,onFault){
   signal?.throwIfAborted();
   if(!Number.isSafeInteger(size)||size<0||size>policy.blobMaximumBytes||(hash===EMPTY)!==(size===0)){onFault?.("blob-integrity");return undefined;}
   if(size===0)return new Uint8Array(0);
   const answer=await call("GET",`${base}/cas/${hash}`,blobTimeout(size),{},signal);
   if(typeof answer==="string"){onFault?.("transport");return undefined;}
   if(answer.status!==200||signal?.aborted){await answer.response.body?.cancel().catch(()=>undefined);signal?.throwIfAborted();onFault?.(answer.status===404?"blob-missing":faultOf(answer.status)==="denied"?"denied":"transport");return undefined;}
   let bytes:Uint8Array|undefined;
   try{bytes=await readBlobBytesV1(answer.response,size,answer.signal);}catch{signal?.throwIfAborted();onFault?.("transport");return undefined;}
   signal?.throwIfAborted();
   if(bytes!==undefined&&createHash("sha256").update(bytes).digest("hex")===hash)return bytes;
   onFault?.("blob-integrity");return undefined;
  },
  async hasBlob(hash,signal){
   signal?.throwIfAborted();
   if(hash===EMPTY)return true;
   const answer=await attempt("HEAD",`${base}/cas/${hash}`,t.headMilliseconds,{},signal);
   if("error" in answer)return undefined;
   return answer.status===200?true:answer.status===404?false:undefined;
  },
  async putBlob(hash,bytes,signal){
   signal?.throwIfAborted();
   if(hash===EMPTY)return{stored:true};
   return put("cas-put",`${base}/cas/${hash}`,blobTimeout(bytes.length),{body:body(bytes),headers:{"content-type":"application/octet-stream"}},signal);
  },
  async putResult(key,bytes,slot,expect,signal){
   return put("action-result-put",`${base}/ac/${key}`,t.claimMilliseconds*4,{body:body(bytes),headers:{"content-type":"application/octet-stream",[policy.slotHeader]:slot,...(expect===undefined?{}:{"x-semio-expect":expect})}},signal);
  },
  async claim(key,owner,ttlMilliseconds,expectedMilliseconds){
   const answer=await call("POST",`${base}/claim/ac/${key}`,t.claimMilliseconds,{body:JSON.stringify({owner,ttlMilliseconds,...(expectedMilliseconds===undefined?{}:{expectedMilliseconds})})});
   if(typeof answer==="string")return{state:"unavailable",fault:answer};
   const body=await json<Record<string,unknown>>(answer.response);
   if(answer.status===200&&body?.state==="granted")return{state:"granted",untilMilliseconds:Number(body.untilMilliseconds)};
   if(answer.status===200&&body?.state==="stored")return{state:"stored"};
   if(answer.status===409&&body?.state==="held")return{state:"held",by:String(body.by),untilMilliseconds:Number(body.untilMilliseconds),...(body.expectedMilliseconds===undefined?{}:{expectedMilliseconds:Number(body.expectedMilliseconds)})};
   if(answer.status===503&&body?.state==="full")return{state:"full"};
   const fault=faultOf(answer.status);mark(fault,answer.status);
   return{state:"unavailable",fault};
  },
  async renew(key,owner,ttlMilliseconds){
   const answer=await call("POST",`${base}/claim/ac/${key}/renew`,t.claimMilliseconds,{body:JSON.stringify({owner,ttlMilliseconds})});
   if(typeof answer==="string")return "fault";
   return answer.status===200?"granted":answer.status===409?"lost":"fault";
  },
  async release(key,owner){await call("POST",`${base}/claim/ac/${key}/release`,t.claimMilliseconds,{body:JSON.stringify({owner})});},
  async await(key,timeoutMilliseconds,signal){
   const slice=Math.min(t.awaitSliceMilliseconds,Math.max(0,Math.floor(timeoutMilliseconds)));
   const answer=await call("GET",`${base}/claim/ac/${key}/await?timeoutMilliseconds=${slice}`,slice+t.claimMilliseconds*2,{},signal);
   if(typeof answer!=="string"&&(signal?.aborted||answer.status!==200))await answer.response.body?.cancel().catch(()=>undefined);
   signal?.throwIfAborted();
   if(typeof answer==="string"||answer.status!==200)return "fault";
   const body=await json<{state?:string}>(answer.response);
   signal?.throwIfAborted();
   return body?.state==="stored"||body?.state==="lapsed"||body?.state==="timeout"?body.state:"fault";
  },
 });
}
