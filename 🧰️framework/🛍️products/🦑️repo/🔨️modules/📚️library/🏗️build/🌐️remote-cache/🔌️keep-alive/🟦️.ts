import {Agent as HttpAgent,request as httpRequest,type ClientRequest,type IncomingMessage,type OutgoingHttpHeaders} from "node:http";
import {Agent as HttpsAgent,request as httpsRequest} from "node:https";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔌️ The numbers of the pool and of the relay, as authored in `./🧬️schema/🔣️.json`. */
export const KEEP_ALIVE_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 📊️ What one pool did: requests started, distinct sockets they used (fewer than requests means reuse), requests running now, requests waiting for a socket now and the most that ever waited. */
export type KeepAliveStatsV1=Readonly<{requests:number;sockets:number;active:number;queued:number;maximumQueued:number;retried:number}>;

/** 🔌️ A runtime-neutral `fetch` that keeps its connections: the signature every cache client already takes, plus the counters and an orderly end of the pool. Redirects are not followed (the cache routes never redirect; a 3xx is the answer). */
export type KeepAliveFetchV1=typeof fetch&Readonly<{stats():KeepAliveStatsV1;close():void}>;

/** ⚙️ What one pool is told: `socketPath` sends every request to one local socket (Unix domain socket or named pipe) and keeps the request's own `Host`, `maximumSockets` bounds the requests in flight per origin, `idleMilliseconds` is how long an unused socket is kept, `fallback` serves what the pool cannot send (a form body). */
export type KeepAliveOptionsV1=Readonly<{socketPath?:string;maximumSockets?:number;idleMilliseconds?:number;fallback?:typeof fetch}>;

const SAFE=new Set<string>(KEEP_ALIVE_POLICY_V1.staleRetryMethods),NO_BODY=new Set([204,205,304]);
const abortError=(signal:AbortSignal):unknown=>signal.reason??new DOMException("The operation was aborted.","AbortError");
const staleCode=(error:unknown):boolean=>{const {code,message}=error as {code?:string;message?:string};return code==="ECONNRESET"||code==="EPIPE"||code==="ECONNABORTED"||/socket hang up|connection closed|ConnectionClosed|ECONNRESET/iu.test(message??"");};

type Waiter={go:(release:()=>void)=>void;fail:(error:unknown)=>void};
class Gate{
 active=0;
 readonly waiting:Waiter[]=[];
 maximumQueued=0;
 readonly limit:number;
 constructor(limit:number){this.limit=limit;}
 acquire(signal:AbortSignal|undefined):Promise<()=>void>{
  signal?.throwIfAborted();
  if(this.active<this.limit){this.active++;return Promise.resolve(this.releaser());}
  return new Promise((resolve,reject)=>{
   const waiter:Waiter={go:release=>{signal?.removeEventListener("abort",abort);resolve(release);},fail:reject};
   const abort=()=>{const at=this.waiting.indexOf(waiter);if(at>=0)this.waiting.splice(at,1);reject(abortError(signal!));};
   signal?.addEventListener("abort",abort,{once:true});
   this.waiting.push(waiter);this.maximumQueued=Math.max(this.maximumQueued,this.waiting.length);
  });
 }
 private releaser():()=>void{
  let done=false;
  return ()=>{if(done)return;done=true;const next=this.waiting.shift();if(next===undefined)this.active--;else next.go(this.releaser());};
 }
}

const headerObject=(headers:Headers,socketPath:string|undefined,url:URL):OutgoingHttpHeaders=>{
 const out:OutgoingHttpHeaders={};
 headers.forEach((value,name)=>{out[name]=value;});
 if(socketPath!==undefined&&out.host===undefined)out.host=url.host;
 return out;
};

type SendBody={kind:"none"}|{kind:"bytes";bytes:Uint8Array;type?:string}|{kind:"stream";stream:ReadableStream<Uint8Array>;length?:number;type?:string};
type Body=SendBody|{kind:"unsupported"};
const bodyOf=(body:unknown):Body=>{
 if(body===undefined||body===null)return {kind:"none"};
 if(typeof body==="string")return {kind:"bytes",bytes:new TextEncoder().encode(body),type:"text/plain;charset=UTF-8"};
 if(body instanceof Uint8Array)return {kind:"bytes",bytes:body};
 if(body instanceof ArrayBuffer)return {kind:"bytes",bytes:new Uint8Array(body)};
 if(ArrayBuffer.isView(body))return {kind:"bytes",bytes:new Uint8Array(body.buffer,body.byteOffset,body.byteLength)};
 if(body instanceof URLSearchParams)return {kind:"bytes",bytes:new TextEncoder().encode(body.toString()),type:"application/x-www-form-urlencoded;charset=UTF-8"};
 if(body instanceof Blob)return {kind:"stream",stream:body.stream() as ReadableStream<Uint8Array>,length:body.size,...body.type===""?{}:{type:body.type}};
 if(body instanceof ReadableStream)return {kind:"stream",stream:body as ReadableStream<Uint8Array>};
 return {kind:"unsupported"};
};

/** 🔌️ Creates one pool: a `fetch` over `node:http`/`node:https` keep-alive sockets (Bun and Node, no dependency). Each origin (scheme, host, port) admits `maximumSockets` requests at once and queues the rest first come first served. A local relay socket uses only that queue, so the HTTP agent cannot reconnect a request from its own queue after a failed socket open. A request waiting for a socket is aborted by its signal; the socket of a finished request goes back to the pool, an unread small body is drained first so it can be reused (`drainBodyBytes`), a larger one or an aborted request closes it. A request whose reused socket was closed by the server meanwhile is sent once more when its method is idempotent and its body can be replayed.
 * @see ./🧪️tests/🟦️.ts
 * @see ./🧪️tests/🐍️.py */
export function createKeepAliveFetchV1(options:KeepAliveOptionsV1={}):KeepAliveFetchV1{
 const limit=options.maximumSockets??KEEP_ALIVE_POLICY_V1.maximumSocketsPerOrigin,idle=options.idleMilliseconds??KEEP_ALIVE_POLICY_V1.idleSocketMilliseconds,fallback=options.fallback;
 const agentOptions={keepAlive:true,maxFreeSockets:limit,timeout:idle,scheduling:"lifo" as const,...options.socketPath===undefined?{maxSockets:limit}:{}};
 const agents={"http:":new HttpAgent(agentOptions),"https:":new HttpsAgent(agentOptions)};
 const gates=new Map<string,Gate>(),seen=new WeakSet<object>();
 let requests=0,sockets=0,retried=0,closed=false;
 const gate=(key:string):Gate=>{let found=gates.get(key);if(found===undefined){found=new Gate(limit);gates.set(key,found);}return found;};
 const attempt=(url:URL,method:string,headers:Headers,body:SendBody,signal:AbortSignal|undefined,release:()=>void):Promise<Response>=>new Promise((resolve,reject)=>{
  const secure=url.protocol==="https:";
  const out=headerObject(headers,options.socketPath,url);
  if(body.kind==="bytes"&&out["content-length"]===undefined)out["content-length"]=String(body.bytes.length);
  if(body.kind==="stream"&&body.length!==undefined&&out["content-length"]===undefined)out["content-length"]=String(body.length);
  if(body.kind!=="none"&&body.type!==undefined&&out["content-type"]===undefined)out["content-type"]=body.type;
  if(url.username!==""&&out.authorization===undefined)out.authorization="Basic "+Buffer.from(decodeURIComponent(url.username)+":"+decodeURIComponent(url.password)).toString("base64");
  let finished=false,request:ClientRequest|undefined,response:IncomingMessage|undefined,unlink=()=>{};
  const end=(error?:unknown):void=>{if(finished)return;finished=true;unlink();release();if(error!==undefined&&response===undefined)reject(error);};
  const onAbort=()=>{const reason=abortError(signal!);request?.destroy(reason instanceof Error?reason:undefined);response?.destroy();stream?.error(reason);end(reason);};
  let stream:ReadableStreamDefaultController<Uint8Array>|undefined;
  if(signal!==undefined){if(signal.aborted){onAbort();return;}signal.addEventListener("abort",onAbort,{once:true});unlink=()=>signal.removeEventListener("abort",onAbort);}
  const common={method,path:url.pathname+url.search,headers:out,agent:agents[secure?"https:":"http:"],...options.socketPath===undefined?{host:url.hostname.replace(/^\[|\]$/gu,""),port:url.port===""?secure?443:80:Number(url.port)}:{socketPath:options.socketPath}};
  request=(secure?httpsRequest:httpRequest)(common,message=>{
   response=message;
   const headersOut=new Headers();
   for(let index=0;index+1<message.rawHeaders.length;index+=2)try{headersOut.append(message.rawHeaders[index]!,message.rawHeaders[index+1]!);}catch{}
   const status=message.statusCode??502,declared=Number(message.headers["content-length"]),hasBody=method!=="HEAD"&&!NO_BODY.has(status);
   if(!hasBody){message.resume();message.once("end",()=>end());message.once("close",()=>end());resolve(new Response(null,{status,statusText:message.statusMessage??"",headers:headersOut}));return;}
   let received=0,draining=false;
   const body=new ReadableStream<Uint8Array>({
    start(controller){
     stream=controller;
     message.on("data",(chunk:Buffer)=>{if(draining){received+=chunk.length;if(received>KEEP_ALIVE_POLICY_V1.drainBodyBytes)message.destroy();return;}controller.enqueue(new Uint8Array(chunk.buffer,chunk.byteOffset,chunk.byteLength));if((controller.desiredSize??1)<=0)message.pause();});
     message.once("end",()=>{if(!draining)try{controller.close();}catch{}end();});
     message.once("error",error=>{if(!draining)try{controller.error(error);}catch{}end();});
     message.once("close",()=>{if(!message.complete&&!draining)try{controller.error(new Error("The connection closed before the whole body arrived"));}catch{}end();});
    },
    pull(){message.resume();},
    cancel(){
     draining=true;
     if(message.complete){end();return;}
     if(Number.isFinite(declared)&&declared>KEEP_ALIVE_POLICY_V1.drainBodyBytes){message.destroy();end();return;}
     message.resume();
    },
   },new ByteLengthQueuingStrategy({highWaterMark:262144}));
   resolve(new Response(body,{status,statusText:message.statusMessage??"",headers:headersOut}));
  });
  let reused=false;
  request.once("socket",socket=>{reused=seen.has(socket);if(!reused){seen.add(socket);sockets++;}});
  request.once("error",error=>{if(response===undefined)end(Object.assign(error,{keepAliveReused:reused}));});
  if(body.kind==="none")request.end();
  else if(body.kind==="bytes")request.end(body.bytes);
  else{
   const reader=body.stream.getReader();
   void(async()=>{
    try{
     for(;;){
      const {done,value}=await reader.read();
      if(done)break;
      if(finished||request!.destroyed)return;
      if(!request!.write(value))await new Promise<void>(resume=>{const wake=()=>{request!.off("drain",wake);request!.off("close",wake);resume();};request!.once("drain",wake);request!.once("close",wake);});
     }
     request!.end();
    }catch(error){request!.destroy(error instanceof Error?error:undefined);end(error);}
   })();
  }
 });
 const send=async(input:RequestInfo|URL,init?:RequestInit):Promise<Response>=>{
  if(closed)throw new Error("The keep-alive client is closed");
  const request=typeof input==="string"||input instanceof URL?undefined:input,url=new URL(request===undefined?String(input):request.url);
  const method=(init?.method??request?.method??"GET").toUpperCase(),signal=init?.signal??request?.signal??undefined,headers=new Headers(init?.headers??request?.headers);
  let body=bodyOf(init?.body);
  if(init?.body===undefined&&request!==undefined&&request.body!==null)body={kind:"bytes",bytes:new Uint8Array(await request.arrayBuffer())};
  if(url.protocol!=="http:"&&url.protocol!=="https:"||body.kind==="unsupported"){
   if(fallback===undefined)throw new TypeError("The keep-alive client sends http and https requests with text, bytes, blob and stream bodies only");
   return fallback(input,init);
  }
  requests++;
  const sendable:SendBody=body;
  const key=options.socketPath??url.origin,slots=gate(key);
  const release=await slots.acquire(signal);
  try{
   try{return await attempt(url,method,headers,sendable,signal,release);}
   catch(error){
    if(signal?.aborted===true||body.kind==="stream"||!SAFE.has(method)||!staleCode(error)||(error as {keepAliveReused?:boolean}).keepAliveReused!==true)throw error;
    retried++;
    return await new Promise<Response>((resolve,reject)=>{void slots.acquire(signal).then(again=>attempt(url,method,headers,sendable,signal,again).then(resolve,reject),reject);});
   }
  }catch(error){release();throw error;}
 };
 const pool=send as unknown as {stats:()=>KeepAliveStatsV1;close:()=>void};
 pool.stats=()=>{let active=0,queued=0,maximumQueued=0;for(const slots of gates.values()){active+=slots.active;queued+=slots.waiting.length;maximumQueued=Math.max(maximumQueued,slots.maximumQueued);}return Object.freeze({requests,sockets,active,queued,maximumQueued,retried});};
 pool.close=()=>{closed=true;for(const agent of Object.values(agents))agent.destroy();};
 return pool as unknown as KeepAliveFetchV1;
}

let shared:KeepAliveFetchV1|undefined;

/** 🔌️ The pool of this process: every cache client that is not given a transport takes it, so one process opens at most `maximumSocketsPerOrigin` connections per cache however many clients and requests it runs. */
export function sharedKeepAliveFetchV1():KeepAliveFetchV1{
 return shared??=createKeepAliveFetchV1();
}
