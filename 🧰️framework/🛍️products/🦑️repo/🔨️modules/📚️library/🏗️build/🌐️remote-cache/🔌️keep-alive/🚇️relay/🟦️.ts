import {createHash} from "node:crypto";
import {chmodSync,existsSync,mkdirSync,rmSync} from "node:fs";
import {createServer,type IncomingMessage,type Server,type ServerResponse} from "node:http";
import {tmpdir,userInfo} from "node:os";
import {dirname,join} from "node:path";
import {Readable} from "node:stream";
import {createKeepAliveFetchV1,KEEP_ALIVE_POLICY_V1,sharedKeepAliveFetchV1,type KeepAliveFetchV1} from "../🟦️.ts";

const relayPolicy=KEEP_ALIVE_POLICY_V1.relay;
type Environment=Readonly<Record<string,string|undefined>>;

/** 🚇️ The name of the local socket of the relay of one workspace on this machine: a Unix domain socket in the temporary folder (a path the operating system accepts, the workspace path itself is too long for `sun_path`) or a named pipe on Windows, derived from the user and the workspace root so two users and two checkouts never meet.
 * @see ./🧪️tests/🟦️.ts */
export function cacheRelaySocketPathV1(root:string,world:Readonly<{platform?:NodeJS.Platform;temporary?:string;user?:string}>={}):string{
 const platform=world.platform??process.platform,user=world.user??(typeof process.getuid==="function"?String(process.getuid()):userInfo().username);
 const digest=createHash("sha256").update(user+"\n"+root).digest("hex").slice(0,relayPolicy.digestCharacters),name=`${relayPolicy.namePrefix}-${digest}`;
 if(platform==="win32")return relayPolicy.windowsPrefix+name;
 const first=join(world.temporary??tmpdir(),name+".sock");
 return first.length<=relayPolicy.maximumPosixPathCharacters?first:join(relayPolicy.posixFallbackDirectory,name+".sock");
}

/** 📊️ What a relay did: requests forwarded, requests refused for an origin it does not serve, and upstream failures (the client's connection is closed, as a direct call would fail). */
export type CacheRelayStatsV1=Readonly<{forwarded:number;refused:number;failed:number;upstream:Readonly<ReturnType<KeepAliveFetchV1["stats"]>>}>;

/** 🚇️ A running relay: where it listens and how it ends. */
export interface CacheRelayV1{
 readonly path:string;
 stats():CacheRelayStatsV1;
 stop():Promise<void>;
}

const hopByHop=new Set<string>(relayPolicy.hopByHopHeaders);
const forwardedHeaders=(source:Headers):Headers=>{const out=new Headers();source.forEach((value,name)=>{if(!hopByHop.has(name))out.append(name,value);});return out;};
const requestHeaders=(request:IncomingMessage):Headers=>{const out=new Headers();for(let index=0;index+1<request.rawHeaders.length;index+=2)try{out.append(request.rawHeaders[index]!,request.rawHeaders[index+1]!);}catch{}return forwardedHeaders(out);};

/** 🚇️ Serves the relay of this host on a local socket: the short-lived processes (one per compiler call) send their request, already signed by themselves, to it, and the relay sends it on to the cache over its one pool, so the cache sees a bounded number of connections from this host however many processes run. It forwards the signed bytes untouched (the signature binds method, path and body, never the connection), streams bodies in both directions, serves only the origins `upstreams()` names (anything else is answered 421), listens for the owner of the socket only and binds again within `rebindMilliseconds` when the socket file vanished (a predecessor that stopped removes the file of its successor).
 * @see ../🟦️.ts */
export async function startCacheRelayV1(options:Readonly<{path:string;upstreams:()=>readonly string[];pool?:KeepAliveFetchV1}>):Promise<CacheRelayV1>{
 const pool=options.pool??createKeepAliveFetchV1({maximumSockets:relayPolicy.upstreamSockets}),counters={forwarded:0,refused:0,failed:0};
 const handle=(request:IncomingMessage,response:ServerResponse):void=>{
  if(request.url===relayPolicy.healthPath){response.writeHead(200,{"content-type":"text/plain"}).end("ok\n");return;}
  const origin=options.upstreams().map(address=>{try{return new URL(address);}catch{return undefined;}}).find(url=>url!==undefined&&url.protocol==="http:"&&url.host===request.headers.host);
  if(origin===undefined||request.url===undefined||!request.url.startsWith("/")){counters.refused++;request.resume();response.writeHead(421,{"content-type":"text/plain"}).end("Origin not served by this relay\n");return;}
  const method=request.method??"GET",abort=new AbortController(),body=method==="GET"||method==="HEAD"||(request.headers["content-length"]==="0"&&request.headers["transfer-encoding"]===undefined)?undefined:Readable.toWeb(request) as unknown as ReadableStream<Uint8Array>;
  response.once("close",()=>{if(!response.writableFinished)abort.abort();});
  void pool(origin.origin+request.url,{method,headers:requestHeaders(request),signal:abort.signal,...body===undefined?{}:{body}}).then(answer=>{
   const headers:string[]=[];forwardedHeaders(answer.headers).forEach((value,name)=>{headers.push(name,value);});
   response.writeHead(answer.status,answer.statusText,headers);
   counters.forwarded++;
   if(answer.body===null){response.end();return;}
   const source=Readable.fromWeb(answer.body as never);
   source.once("error",()=>request.socket.destroy());
   source.pipe(response);
  },()=>{counters.failed++;request.socket.destroy();});
 };
 const posix=!options.path.startsWith("\\\\");
 let server:Server|undefined,stopped=false;
 const bind=():Promise<Server>=>new Promise((resolve,reject)=>{
  if(posix){mkdirSync(dirname(options.path),{recursive:true});rmSync(options.path,{force:true});}
  const next=createServer(handle);
  next.keepAliveTimeout=relayPolicy.downMilliseconds*6;
  next.once("error",reject);
  next.listen(options.path,()=>{if(posix)try{chmodSync(options.path,0o600);}catch{}next.off("error",reject);next.on("error",()=>{});resolve(next);});
 });
 server=await bind();
 const watch=posix?setInterval(()=>{if(stopped||existsSync(options.path))return;void bind().then(next=>{if(stopped)next.close();else server=next;},()=>{});},relayPolicy.rebindMilliseconds):undefined;
 watch?.unref();
 return Object.freeze({
  path:options.path,
  stats:()=>({...counters,upstream:pool.stats()}),
  stop:async()=>{stopped=true;if(watch!==undefined)clearInterval(watch);pool.close();await new Promise<void>(done=>{if(server===undefined)done();else{server.close(()=>done());server.closeAllConnections();}});},
 });
}

const CONNECT_REFUSALS=/ENOENT|ECONNREFUSED|EACCES|EPERM|ENOTSOCK|ConnectionRefused|FailedToOpenSocket|Unable to connect|no such file/iu;

/** 🚇️ A `fetch` that sends through the local relay while one answers and through `direct` when none does (no socket, refused connection, or an origin the relay does not serve): the same request, the same signature, only the first hop differs. A relay that failed is not asked again for `downMilliseconds`, a request whose connection to the relay never opened is sent directly at once. */
export function createRelayFetchV1(options:Readonly<{path:string;direct:typeof fetch;clientSockets?:number;now?:()=>number;exists?:(path:string)=>boolean}>):typeof fetch{
 const link=createKeepAliveFetchV1({socketPath:options.path,maximumSockets:options.clientSockets??relayPolicy.clientSockets,fallback:options.direct}),clock=options.now??Date.now,there=options.exists??existsSync,posix=!options.path.startsWith("\\\\");
 let downUntil=0;
 const origins=new Map<string,number>();
 return (async(input:RequestInfo|URL,init?:RequestInit):Promise<Response>=>{
  const url=new URL(typeof input==="string"||input instanceof URL?String(input):input.url),now=clock();
  if(url.protocol!=="http:"||now<downUntil||(origins.get(url.host)??0)>now||(posix&&!there(options.path)))return options.direct(input,init);
  const replayable=init?.body===undefined||init.body===null||typeof init.body==="string"||init.body instanceof Uint8Array||init.body instanceof ArrayBuffer;
  try{
   const answer=await link(input,init);
   if(answer.status===421&&answer.headers.get("content-type")==="text/plain"){
    origins.set(url.host,now+relayPolicy.downMilliseconds);
    if(replayable){await answer.body?.cancel();return options.direct(input,init);}
   }
   return answer;
  }catch(error){
   if(init?.signal?.aborted===true)throw error;
   if(CONNECT_REFUSALS.test(String((error as {code?:string})?.code)+" "+String((error as Error)?.message))){downUntil=clock()+relayPolicy.downMilliseconds;if(replayable)return options.direct(input,init);}
   throw error;
  }
 }) as typeof fetch;
}

let hosting=false;

/** 🚇️ Marks this process as the one that serves the relay of its host: its own cache calls go straight to the cache instead of through itself. */
export function markCacheRelayHostV1():void{hosting=true;}

/** 🔌️ The transport a cache client of this process uses when it was not given one: the shared pool of the process; a short-lived process (`shortLived`: one compiler call, one wrapper) goes through the relay of its host while one runs and through the same pool otherwise. `SEMIO_CACHE_RELAY=off` turns the relay off. */
export function cacheTransportV1(environment:Environment,options:Readonly<{root?:string;shortLived?:boolean}>={}):typeof fetch{
 const pool=sharedKeepAliveFetchV1();
 if(options.shortLived!==true||hosting||options.root===undefined||environment[relayPolicy.environment]===relayPolicy.off)return pool;
 return relayTransports(options.root,pool);
}

const relays=new Map<string,typeof fetch>();
function relayTransports(root:string,direct:typeof fetch):typeof fetch{
 const path=cacheRelaySocketPathV1(root);let found=relays.get(path);
 if(found===undefined){found=createRelayFetchV1({path,direct});relays.set(path,found);}
 return found;
}
