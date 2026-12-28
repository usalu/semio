import type {RemoteExecutionDigestV1} from "../🟦️.ts";
import {sharedKeepAliveFetchV1} from "../../🌐️remote-cache/🔌️keep-alive/🟦️.ts";
import {GRPC_CODES_V1} from "../📡️wire/🚪️grpc/🟦️.ts";
import {parseRemoteCacheLeaseAnswerV1,REMOTE_CACHE_LEASE_POLICY_V1} from "../../🌐️remote-cache/🖥️server/⏳️leases/🟦️.ts";
import {CAS_LEASE_HEADER_V1} from "../../🗄️cas/📌️pins/🟦️.ts";
import { runtimeSleepV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
import { followAbort, openDeadline, sleepUnlessAborted } from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 📥️ Why a blob is asked for or sent: `input` marks a blob that only feeds one action, which the store leases for the time of the action instead of keeping it like a published output; `input:<action>` names the action that holds the lease, so the lease of one action can end (`release`) while another action still uses the blob. */
export type RemoteExecutionContentIntentV1="input"|`input:${string}`;

/** 🗄️ Where the protocol's blobs and action results live: the shared content-addressed store. Scheduler and workers use this interface only, so a store can be swapped without touching either. */
export interface RemoteExecutionContentV1{
 has(instance:string,hash:string,signal?:AbortSignal,intent?:RemoteExecutionContentIntentV1):Promise<boolean>;
 missing(instance:string,digests:readonly RemoteExecutionDigestV1[],signal?:AbortSignal,intent?:RemoteExecutionContentIntentV1):Promise<RemoteExecutionDigestV1[]>;
 read(instance:string,digest:RemoteExecutionDigestV1,signal?:AbortSignal):Promise<Uint8Array|undefined>;
 stream(instance:string,digest:RemoteExecutionDigestV1,signal?:AbortSignal):Promise<AsyncGenerator<Uint8Array>|undefined>;
 write(instance:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>,signal?:AbortSignal,intent?:RemoteExecutionContentIntentV1):Promise<void>;
 readActionResult(instance:string,hash:string,signal?:AbortSignal):Promise<Uint8Array|undefined>;
 writeActionResult(instance:string,hash:string,bytes:Uint8Array,signal?:AbortSignal):Promise<void>;
 release?(instance:string,hashes:readonly string[],intent:RemoteExecutionContentIntentV1,signal?:AbortSignal):Promise<void>;
}

/** 🚧️ The store refused or could not take the request. `code` is a gRPC status code and `missingOutput` names a blob explicitly rejected during action-result validation. */
export class RemoteExecutionContentErrorV1 extends Error{
 readonly code:number;
 readonly missingOutput?:string|undefined;
 readonly status?:number|undefined;
 readonly refusal?:Readonly<{address:string;reason:string}>|undefined;
 constructor(code:number,message:string,missingOutput?:string,status?:number,refusal?:Readonly<{address:string;reason:string}>){
  super(message);
  this.code=code;
  this.missingOutput=missingOutput;
  this.status=status;
  this.refusal=refusal;
 }
}

/** ⚙️ How to reach the shared store over its HTTP protocol (`/<instance>/cas/<sha256>`, `/<instance>/ac/<sha256>`, bearer token). */
export type RemoteExecutionHttpContentOptionsV1=Readonly<{endpoint:string;onWriteRefused?:(instance:string)=>void;token?:string|undefined;fetch?:typeof fetch;concurrency?:number;timeoutSeconds?:number;retries?:number;retryAfterCapMilliseconds?:number;retryWindowMilliseconds?:number;busyMilliseconds?:number;now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;random?:()=>number}>;

const CONTENT_REFUSAL_CODES=new Map<number,number>([
 [400,GRPC_CODES_V1.INVALID_ARGUMENT],[401,GRPC_CODES_V1.UNAUTHENTICATED],[403,GRPC_CODES_V1.PERMISSION_DENIED],
 [413,GRPC_CODES_V1.OUT_OF_RANGE],[507,GRPC_CODES_V1.RESOURCE_EXHAUSTED],
]);
const EMPTY="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",INSTANCE=/^[a-z0-9][a-z0-9._-]{0,63}$/u,TRANSIENT=new Set([408,429,500,502,503,504]);

async function pauseV1(milliseconds:number,signal:AbortSignal|undefined,sleep:(milliseconds:number)=>Promise<void>=runtimeSleepV1):Promise<void>{
 if(!signal)await sleep(milliseconds);
 else if(sleep===runtimeSleepV1)await sleepUnlessAborted(milliseconds,signal);
 else await new Promise<void>((resolve,reject)=>{
  const abort=()=>{signal.removeEventListener("abort",abort);reject(signal.reason);};
  if(signal.aborted){abort();return;}
  signal.addEventListener("abort",abort,{once:true});
  void sleep(milliseconds).then(()=>{signal.removeEventListener("abort",abort);resolve();},error=>{signal.removeEventListener("abort",abort);reject(error);});
 });
 signal?.throwIfAborted();
}

function chunksOf(body:ReadableStream<Uint8Array>,signal:AbortSignal,release:()=>void,parent?:AbortSignal):AsyncGenerator<Uint8Array>{
 const reader=body.getReader(),check=()=>{if(signal.aborted){parent?.throwIfAborted();throw new RemoteExecutionContentErrorV1(14,"Content stream deadline expired");}};
 let finished=false;
 const finish=()=>{
  if(finished)return;
  finished=true;
  signal.removeEventListener("abort",finish);
  void reader.cancel().catch(()=>{});
  reader.releaseLock();
  release();
 };
 if(signal.aborted)finish();
 else signal.addEventListener("abort",finish,{once:true});
 const chunks=(async function*(){
  try{
   for(;;){check();let part:Awaited<ReturnType<typeof reader.read>>;try{part=await reader.read();}catch(error){check();throw new RemoteExecutionContentErrorV1(14,`Content stream interrupted: ${error instanceof Error?error.message:String(error)}`);}check();if(part.done)return;yield part.value;}
  }finally{finish();}
 })();
 const close=chunks.return.bind(chunks);
 chunks.return=value=>{finish();return close(value);};
 return chunks;
}

async function refusalPreview(response:Response,signal?:AbortSignal):Promise<{text:string;complete:boolean}>{
 signal?.throwIfAborted();
 if(!response.body)return {text:"",complete:true};
 const reader=response.body.getReader(),decoder=new TextDecoder(),limit=response.status===507?512:200;
 let remaining=8192,text="",space=false,complete=false;
 const cancel=()=>{void reader.cancel().catch(()=>{});};
 signal?.addEventListener("abort",cancel,{once:true});
 try{
  while(remaining>0&&text.length<limit){
   const {done,value}=await reader.read();
   signal?.throwIfAborted();
   const bytes=value?.subarray(0,remaining);
   const chunk=decoder.decode(bytes,{stream:!done});
   remaining-=bytes?.length??0;
   for(const character of chunk){
    if(/\s/u.test(character)){space=text.length>0;continue;}
    if(space){text+=" ";space=false;}
    text+=character;
    if(text.length>=limit)break;
   }
   if(done){complete=true;break;}
  }
  return {text:text.slice(0,limit),complete};
 }catch{
  signal?.throwIfAborted();
  return {text:"",complete:false};
 }finally{
  signal?.removeEventListener("abort",cancel);
  if(!complete)cancel();
  reader.releaseLock();
 }
}

/** 🫷️ How one client meets a store that sheds load (503 with `retry-after`): every request of the client shares the pause, which starts at the named time and doubles up to the cap, only one of them asks again when it ends, and after `busyMilliseconds` (never less than the retry window of the client) of nothing but such answers requests fail at once (one asks again per pause), so a busy store is neither hammered nor waited for past that bound.
 * @see ../🧪️tests/🫷️busy-store/🟦️.ts */
function busyGateV1(base:string,options:RemoteExecutionHttpContentOptionsV1,cap:number){
 const busy=options.busyMilliseconds??Math.max(10000,options.retryWindowMilliseconds??0),now=options.now??(()=>performance.now()),random=options.random??Math.random;
 let since:number|undefined,resume=0,streak=0,probe:Promise<void>|undefined;
 const clear=():void=>{since=undefined;resume=0;streak=0;},spent=():boolean=>since!==undefined&&now()-since>=busy;
 const refusal=(what:string)=>new RemoteExecutionContentErrorV1(GRPC_CODES_V1.UNAVAILABLE,`Content store busy for more than ${Math.round(busy/1000)} s: ${base}`,undefined,503,{address:what,reason:"busy"});
 return{
  async enter(what:string,signal:AbortSignal|undefined):Promise<()=>void>{
   for(;;){
    signal?.throwIfAborted();
    if(since!==undefined&&now()-resume>busy)clear();
    if(since===undefined)return ()=>{};
    if(spent()&&(probe!==undefined||now()<resume))throw refusal(what);
    if(probe!==undefined){await probe;continue;}
    let done!:()=>void;
    probe=new Promise<void>(resolve=>{done=resolve;});
    const leave=():void=>{probe=undefined;done();};
    try{if(now()<resume)await pauseV1(resume-now(),signal,options.sleep);}catch(error){leave();throw error;}
    return leave;
   }
  },
  answered(what:string,response:Response):boolean{
   const hint=Number(response.headers.get("retry-after"));
   if(response.status!==503||!Number.isFinite(hint)||hint<=0){clear();return false;}
   since??=now();
   if(now()>=resume)resume=now()+Math.min(cap,hint*1000*2**streak++)*(1+random()/2);
   if(spent())throw refusal(what);
   return true;
  },
 };
}

/** 🌐️ The store of the repository's own cache server (and any server speaking Bazel's HTTP cache protocol), as `RemoteExecutionContentV1`. Retries transient failures (each wait is the doubling pause or the server's `retry-after` plus up to half of it at random, so the workers that were refused together do not come back together), bounds parallel existence checks, sends the declared length of every blob and streams large blobs in both directions. */
export function httpRemoteExecutionContentV1(options:RemoteExecutionHttpContentOptionsV1):RemoteExecutionContentV1{
 const base=options.endpoint.replace(/\/+$/u,""),limit=options.concurrency??32,retries=options.retries??3,retryAfterCap=options.retryAfterCapMilliseconds??5000,timeout=(options.timeoutSeconds??60)*1000,headers=(extra:Record<string,string>={}):Record<string,string>=>({...(options.token?{authorization:`Bearer ${options.token}`}:{}),...extra});
 const root=(instance:string):string=>{
  if(instance!==""&&!INSTANCE.test(instance))throw new RemoteExecutionContentErrorV1(3,`Valid instance name required: ${instance}`);
  return base+(instance===""?"":"/"+instance);
 },url=(instance:string,kind:"ac"|"cas",hash:string):string=>`${root(instance)}/${kind}/${hash}`;
 const gate=busyGateV1(base,options,retryAfterCap);
 const send=async(method:string,target:string,signal:AbortSignal|undefined,init:Partial<RequestInit>={},retry=true)=>{
  const maximum=retry?retries:0,window=retry?options.retryWindowMilliseconds??0:0,began=performance.now();
  let last:unknown;
  const what=target.slice(base.length+1);
  for(let attempt=0;;attempt++){
   const leave=await gate.enter(what,signal),deadline=openDeadline(timeout,signal);
   let wait=Math.min(50*2**Math.min(attempt,10),Math.max(50,retryAfterCap)),handedOff=false,shed=false,response:Response|undefined;
   const more=():boolean=>attempt<maximum||(window>0&&performance.now()-began+wait*1.5<window);
   try{
    response=await(options.fetch??sharedKeepAliveFetchV1())(target,{method,...init,headers:{...headers(),...(init.headers as Record<string,string>|undefined)},signal:deadline.signal});
    const hint=Number(response.headers.get("retry-after"));
    if(Number.isFinite(hint)&&hint>0)wait=Math.max(wait,Math.min(hint*1000,retryAfterCap));
    try{shed=gate.answered(what,response);}catch(error){await response.body?.cancel();throw error;}
    if(!TRANSIENT.has(response.status)||!more()){handedOff=true;return {...deadline,response};}
    await response.body?.cancel();
   }catch(error){
    if(signal?.aborted||error instanceof RemoteExecutionContentErrorV1)throw error;
    last=error;
    if(!more()){deadline.release();break;}
   }finally{if(!handedOff)deadline.release();leave();}
   if(!shed)await pauseV1(Math.round(wait*(1+Math.random()/2)),signal);
  }
  throw new RemoteExecutionContentErrorV1(14,`Content store unreachable: ${base}: ${last instanceof Error?last.message:String(last)}`);
 };
 const consume=async<T>(request:ReturnType<typeof send>,use:(response:Response,signal:AbortSignal)=>Promise<T>):Promise<T>=>{
  const {response,signal,release}=await request;
  try{return await use(response,signal);}
  finally{release();}
 };
 const settle=async(instance:string,response:Response,what:string,signal?:AbortSignal):Promise<void>=>{
  if(response.status===507)options.onWriteRefused?.(instance);
  if(response.status===200){await response.body?.cancel();return;}
  const preview=await refusalPreview(response,signal);
  refuse(response,what,preview.text,preview.complete);
 };
 const refuse=(response:Response,what:string,reason="",complete=true):never=>{
  const code=CONTENT_REFUSAL_CODES.get(response.status)??GRPC_CODES_V1.UNAVAILABLE;
  const missingOutput=complete&&response.status===400&&what.startsWith("ac/")?/^Invalid action result: (?:blob|tree) ([0-9a-f]{64})(?: of tree [0-9a-f]{64})? is not in the content store$/u.exec(reason)?.[1]:undefined;
  throw new RemoteExecutionContentErrorV1(code,`Content store answered ${response.status} for ${what}${reason===""?"":": "+reason}`,missingOutput,response.status,{address:what,reason});
 };
 const download=async(response:Response,what:string):Promise<Uint8Array|undefined>=>{
  if(response.status===200)return new Uint8Array(await response.arrayBuffer());
  await response.body?.cancel();
  if(response.status!==404)return refuse(response,what);
 };
 const leased=async(instance:string,hashes:readonly string[],lease:RemoteExecutionContentIntentV1,end:boolean,signal?:AbortSignal):Promise<ReadonlySet<string>>=>{
  const target=root(instance)+"/"+REMOTE_CACHE_LEASE_POLICY_V1.segments.join("/"),named=[...new Set(hashes)].filter(hash=>hash!==EMPTY),absent=new Set<string>();
  for(let from=0;from<named.length;from+=REMOTE_CACHE_LEASE_POLICY_V1.maximumHashes){
   const body=new TextEncoder().encode(JSON.stringify({version:1,lease,end,hashes:named.slice(from,from+REMOTE_CACHE_LEASE_POLICY_V1.maximumHashes)}));
   await consume(send("POST",target,signal,{body:body as unknown as BodyInit,headers:{"content-length":String(body.length),"content-type":"application/json"}}),async(response,bounded)=>{
    if(response.status!==200)return settle(instance,response,REMOTE_CACHE_LEASE_POLICY_V1.segments.join("/"),bounded);
    const missing=parseRemoteCacheLeaseAnswerV1(await response.json().catch(()=>undefined));
    if(missing===undefined)throw new RemoteExecutionContentErrorV1(GRPC_CODES_V1.UNAVAILABLE,"Content store gave an invalid lease answer");
    for(const hash of missing)absent.add(hash);
   });
  }
  return absent;
 };
 const content:RemoteExecutionContentV1={
  async has(instance,hash,signal,intent){
   if(hash===EMPTY)return true;
   return consume(send("HEAD",url(instance,"cas",hash),signal,intent===undefined?{}:{headers:{[CAS_LEASE_HEADER_V1]:intent}}),async response=>{
    await response.body?.cancel();
    if(response.status===200)return true;
    if(response.status===404)return false;
    return refuse(response,`cas/${hash}`);
   });
  },
  async missing(instance,digests,signal,intent){
   if(intent!==undefined){const absent=await leased(instance,digests.map(digest=>digest.hash),intent,false,signal);return digests.filter(digest=>absent.has(digest.hash));}
   const out:RemoteExecutionDigestV1[]=new Array(digests.length),found:boolean[]=new Array(digests.length);
   const siblings=new AbortController(),shared=siblings.signal,unlink=followAbort(siblings,signal);
   let next=0,failed=false,firstError:unknown;
   try{await Promise.allSettled(Array.from({length:Math.min(limit,digests.length)},async()=>{
    try{
     for(;;){
      shared.throwIfAborted();
      const index=next++;
      if(index>=digests.length)return;
      found[index]=await content.has(instance,digests[index]!.hash,shared);
     }
    }catch(error){
     if(!failed){failed=true;firstError=error;siblings.abort();}
     throw error;
    }
   }));}finally{unlink();}
   if(failed)throw firstError;
   let count=0;
   digests.forEach((digest,index)=>{if(!found[index])out[count++]=digest;});
   return out.slice(0,count);
  },
  async read(instance,digest,signal){
   if(digest.size===0&&digest.hash===EMPTY)return new Uint8Array(0);
   return consume(send("GET",url(instance,"cas",digest.hash),signal),response=>download(response,`cas/${digest.hash}`));
  },
  async stream(instance,digest,signal){
   if(digest.size===0&&digest.hash===EMPTY)return (async function*(){})();
   const transfer=await send("GET",url(instance,"cas",digest.hash),signal),{response}=transfer;
   if(response.status===200&&response.body!==null)return chunksOf(response.body,transfer.signal,transfer.release,signal);
   try{
    await response.body?.cancel();
    if(response.status===404)return undefined;
    if(response.status!==200)return refuse(response,`cas/${digest.hash}`);
    return (async function*(){})();
   }finally{transfer.release();}
  },
  async write(instance,digest,source,signal,intent){
   if(digest.size===0&&digest.hash===EMPTY)return;
   const target=url(instance,"cas",digest.hash),request={"content-length":String(digest.size),"content-type":"application/octet-stream",...intent===undefined?{}:{[CAS_LEASE_HEADER_V1]:intent}};
   if(source instanceof Uint8Array)return consume(send("PUT",target,signal,{body:source as unknown as BodyInit,headers:request}),(response,bounded)=>settle(instance,response,`cas/${digest.hash}`,bounded));
   const iterator=source[Symbol.asyncIterator](),body=new ReadableStream<Uint8Array>({async pull(controller){const next=await iterator.next();if(next.done)controller.close();else controller.enqueue(next.value);},cancel(){void iterator.return?.();}});
   return consume(send("PUT",target,signal,{body,headers:request,duplex:"half"} as RequestInit,false),(response,bounded)=>settle(instance,response,`cas/${digest.hash}`,bounded));
  },
  async readActionResult(instance,hash,signal){
   return consume(send("GET",url(instance,"ac",hash),signal),response=>download(response,`ac/${hash}`));
  },
  async release(instance,hashes,intent,signal){
   await leased(instance,hashes,intent,true,signal);
  },
  async writeActionResult(instance,hash,bytes,signal){
   return consume(send("PUT",url(instance,"ac",hash),signal,{body:bytes as unknown as BodyInit,headers:{"content-length":String(bytes.length),"content-type":"application/octet-stream"}}),(response,bounded)=>settle(instance,response,`ac/${hash}`,bounded));
  },
 };
 return Object.freeze(content);
}

/** ⏳️ How long a transfer waits for a store outage; fresh optional uploads can decline a full or busy store while durable transfers retain the default retry. */
export type RemoteExecutionContentOutageV1=Readonly<{seconds:number;initialMilliseconds:number;maximumMilliseconds:number;retryStoreFull?:boolean;retryBusy?:boolean}>;

const retryableStatusV1=(error:RemoteExecutionContentErrorV1):boolean=>error.status===507||(error.code===14&&(error.status===undefined||error.status>=500||error.status===408||error.status===429));

/** 🔁️ Runs `operation` again while the store is unreachable (gRPC code 14 from {@link RemoteExecutionContentErrorV1}) or answers 507 Insufficient storage (the store collects room meanwhile) with a pause that doubles from the outage's initial to its maximum, for at most its seconds from the first failure, so the work already done on a finished action survives a restart of the store; any other failure, an abort and an expired outage end it at once with the last error. The operation builds its source anew per attempt.
 * @see ../🧪️tests/🔁️content-retry/🟦️.ts */
export async function retryRemoteExecutionContentOutageV1<T>(operation:()=>Promise<T>,outage:RemoteExecutionContentOutageV1,signal?:AbortSignal,sleep:(milliseconds:number)=>Promise<void>=runtimeSleepV1,now:()=>number=Date.now):Promise<T>{
 let began:number|undefined,pause=outage.initialMilliseconds;
 for(;;){
  try{return await operation();}
  catch(error){
   if(!(error instanceof RemoteExecutionContentErrorV1)||!retryableStatusV1(error)||(outage.retryStoreFull===false&&error.status===507)||(outage.retryBusy===false&&error.refusal?.reason==="busy")||signal?.aborted===true)throw error;
   began??=now();
   const left=outage.seconds*1000-(now()-began);
   if(left<=0)throw error;
   await pauseV1(Math.min(pause,left),signal,sleep);pause=Math.min(pause*2,outage.maximumMilliseconds);
  }
 }
}

/** 🛟️ The store of `content` that waits out an outage on every transfer whose input can be replayed: existence checks, reads and byte writes; a stream is handed through (its owner retries by building a new source with {@link retryRemoteExecutionContentOutageV1}). */
export function outageTolerantRemoteExecutionContentV1(content:RemoteExecutionContentV1,outage:RemoteExecutionContentOutageV1,sleep?:(milliseconds:number)=>Promise<void>):RemoteExecutionContentV1{
 const again=<T>(operation:()=>Promise<T>,signal?:AbortSignal):Promise<T>=>retryRemoteExecutionContentOutageV1(operation,outage,signal,sleep);
 return Object.freeze<RemoteExecutionContentV1>({
  has:(instance,hash,signal,intent)=>again(()=>content.has(instance,hash,signal,intent),signal),
  missing:(instance,digests,signal,intent)=>again(()=>content.missing(instance,digests,signal,intent),signal),
  read:(instance,digest,signal)=>again(()=>content.read(instance,digest,signal),signal),
  stream:(instance,digest,signal)=>content.stream(instance,digest,signal),
  write:(instance,digest,source,signal,intent)=>source instanceof Uint8Array?again(()=>content.write(instance,digest,source,signal,intent),signal):content.write(instance,digest,source,signal,intent),
  readActionResult:(instance,hash,signal)=>again(()=>content.readActionResult(instance,hash,signal),signal),
  writeActionResult:(instance,hash,bytes,signal)=>again(()=>content.writeActionResult(instance,hash,bytes,signal),signal),
  ...content.release===undefined?{}:{release:(instance:string,hashes:readonly string[],intent:RemoteExecutionContentIntentV1,signal?:AbortSignal)=>content.release!(instance,hashes,intent,signal)},
 });
}
