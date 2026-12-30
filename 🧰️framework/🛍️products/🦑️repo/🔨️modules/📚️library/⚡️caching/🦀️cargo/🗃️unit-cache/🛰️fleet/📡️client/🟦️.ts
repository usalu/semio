import {AsyncLocalStorage} from "node:async_hooks";
import {createHash} from "node:crypto";
import {appendFileSync,mkdirSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {isAbsolute,join} from "node:path";
import {sleepUnlessAborted,withDeadline} from "../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {FLEET_POLICY_V1} from "../🪪️identity/🟦️.ts";
import {createFleetOutageCheckV1} from "./🧯️outage/🟦️.ts";
import {createFleetProbeGateV1} from "./🪜️ladder/🟦️.ts";
import {createFleetSlowGateV1,fleetLookupBudgetV1} from "./🐢️slow/🟦️.ts";
import {createFleetSilenceV1} from "./🔇️silence/🟦️.ts";
import {sharedKeepAliveFetchV1} from "../../../../../🏗️build/🌐️remote-cache/🔌️keep-alive/🟦️.ts";
import {cacheTransportV1} from "../../../../../🏗️build/🌐️remote-cache/🔌️keep-alive/🚇️relay/🟦️.ts";
import {fleetCacheRootV1,instanceRefusedV1,readLocalFleetCacheFactsV1} from "../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";

const fleet=FLEET_POLICY_V1,EMPTY=createHash("sha256").digest("hex");
type Environment=Readonly<Record<string,string|undefined>>;

/** ⚙️ Where the fleet cache is and what this machine may do there; `timeoutMilliseconds` (`SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS`) caps the time of every call and `retries` (`SEMIO_REMOTE_CACHE_RETRIES`) the ride-through attempts after a failed one, both from the remote cache contract (absent: the fleet policy alone decides). */
export type FleetSettingsV1=Readonly<{endpoint:string;instance:string;token:string|undefined;upload:boolean;timeoutMilliseconds:number|undefined;retries:number|undefined;stateDirectory:string;signedRoot:string|undefined;identity:string}>;

const whole=(value:string|undefined,minimum:number):number|undefined=>{const number=value===undefined||!/^\d{1,6}$/u.test(value)?NaN:Number(value);return Number.isInteger(number)&&number>=minimum?number:undefined;};

/** 🔑️ The access the fleet facts of this machine grant, for a process whose environment names the endpoint but not the access (an empty value counts as not named): the same answer the one resolver of the remote cache gives, so such a process is no longer read-only by accident. */
function accessOfFactsV1(environment:Environment):string|undefined{
 try{const root=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment);return root===undefined?undefined:readLocalFleetCacheFactsV1(root)?.facts.cache.access;}catch{return undefined;}
}

/** 🧬️ The instance (namespace) this machine writes to: the fleet facts' when the environment names another one without the operator's override (a leftover of an older provisioning would write entries that no reader of the fleet looks into), else the environment's, else the policy default. */
function instanceOfV1(environment:Environment):string{
 const named=environment.SEMIO_REMOTE_CACHE_INSTANCE||undefined;
 try{const root=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment),facts=root===undefined?undefined:readLocalFleetCacheFactsV1(root)?.facts;if(facts!==undefined&&(named===undefined||instanceRefusedV1(environment,"SEMIO_REMOTE_CACHE_INSTANCE",facts)!==undefined))return facts.cache.instance;}catch{}
 return named??"main";
}

/** ⚙️ Reads the fleet tier's settings from the environment the launcher exports (`SEMIO_REMOTE_CACHE_*`, the variables of the remote cache contract); `undefined` when the tier is off: a state root that is not absolute (the state directory `fl` would land in the working directory, the source tree), no endpoint, `SEMIO_UNIT_CACHE_REMOTE=off`, or a read-only access that never claims or uploads still downloads, so only the endpoint decides. */
export function readFleetSettingsV1(root:string,environment:Environment):FleetSettingsV1|undefined{
 const endpoint=environment.SEMIO_REMOTE_CACHE_ENDPOINT;
 if(!isAbsolute(root))return undefined;
 if(!endpoint||environment.SEMIO_UNIT_CACHE_REMOTE==="off"||environment.SEMIO_UNIT_CACHE==="off")return undefined;
 const access=environment.SEMIO_REMOTE_CACHE_ACCESS||accessOfFactsV1(environment)||"read-only",identity=endpoint+"|"+(environment.SEMIO_REMOTE_CACHE_GENERATION??"")+"|"+(environment.SEMIO_REMOTE_CACHE_TOKEN?createHash("sha256").update(environment.SEMIO_REMOTE_CACHE_TOKEN).digest("hex").slice(0,8):""),denied=join(root,fleet.layout.state,fleet.layout.denied);
 let refused=false;try{refused=fresh(denied,fleet.breaker.deniedMilliseconds)&&readFileSync(denied,"utf8")===identity;}catch{}
 return Object.freeze({endpoint:endpoint.replace(/\/+$/u,""),instance:instanceOfV1(environment),token:environment.SEMIO_REMOTE_CACHE_TOKEN||undefined,upload:access==="read-write"&&environment.SEMIO_REMOTE_CACHE_UPLOAD!=="false"&&!refused,timeoutMilliseconds:whole(environment.SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS,1)===undefined?undefined:whole(environment.SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS,1)!*1000,retries:whole(environment.SEMIO_REMOTE_CACHE_RETRIES,0),stateDirectory:join(root,fleet.layout.state),signedRoot:environment.SEMIO_REMOTE_CACHE_SIGNED==="1"?environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||undefined:undefined,identity});
}

/** 🚦️ Why a request did not give an answer: the server is unreachable or failing, refuses the credential, or does not know the route. */
export type FleetFaultV1="down"|"denied"|"unsupported";
type FleetFaultCategoryV1="transport"|"timeout"|"http"|"denied"|"unsupported";
type FleetFaultObservationV1=Readonly<{category:FleetFaultCategoryV1|"unknown"|"shared-unknown";observedAtMs:number}>;
type FleetFaultCaptureV1<T>=Readonly<{value:T;fault?:FleetFaultObservationV1;busy?:true;silent?:true}>;

/** 🔎 Attaches only the closed fault observation to the existing journal reason. */
export function fleetFaultReasonV1(reason:string,observation:FleetFaultObservationV1={category:"unknown",observedAtMs:Date.now()}):string{
 const {category,observedAtMs}=observation;
 return reason+" [fleet-fault] "+JSON.stringify({category,observedAtMs});
}
/** 📮️ What the server answered to a write: `stored`; `capacity` (507, its store is full: retry after it evicted); `busy` (any other refusal that can pass: 5xx, 429, 401, 403); `refused` (400 or 413: the bytes will never be taken); `down` (no answer); `diverged` and `stale` for an action result only. */
export type FleetVerdictV1="stored"|"capacity"|"busy"|"refused"|"down"|"diverged"|"stale";
/** 🎟️ The server's answer to a claim, or the fault that makes the caller compute locally. */
export type FleetClaimV1={state:"granted";untilMilliseconds:number}|{state:"held";by:string;untilMilliseconds:number;expectedMilliseconds?:number}|{state:"stored"}|{state:"full"}|{state:"unavailable";fault:FleetFaultV1};

/** 📤️ The bytes or blob uploaded to the fleet cache. */
export type UploadBlobV1=Uint8Array|Blob;

/** 📡️ The fleet cache as the unit cache uses it. A busy server (429, 503) is not a fault of the server: the lookup is a miss and the claim is unavailable for this unit, nothing is written to the down record, so a server that refuses 770 requests a second is not declared down for 15 seconds by its own clients after two refusals each (12/06: that turned every busy second into a fleet-wide pause of the cache and the unit builds fell back to local compiles). Every call is bounded by a timeout and never throws, and a server that was reachable a moment ago and is not now (a restart takes a few seconds) is retried with jittered back-off for `rideThroughMilliseconds` before the call counts as a fault: a fault is an answer, and the client remembers it beside the cache so the next processes skip the tier for a while instead of each paying the timeout. */
export interface FleetClientV1{
 readonly settings:FleetSettingsV1;
 usable():boolean;
 state():"ok"|"down"|"denied";
 observeFault?<T>(work:()=>Promise<T>):Promise<FleetFaultCaptureV1<T>>;
 within?<T>(untilMs:number,work:()=>Promise<T>):Promise<T>;
 claimsUsable():boolean;
 getResult(key:string,signal?:AbortSignal,unit?:Readonly<{costMs:number|undefined}>):Promise<Uint8Array|"miss"|FleetFaultV1>;
 hasResult(key:string,signal?:AbortSignal):Promise<boolean|undefined>;
 slotKeys?(slot:string):Promise<readonly Readonly<{key:string;storedAtMs:number}>[]|undefined>;
 getBlob(hash:string,size:number,signal?:AbortSignal):Promise<Uint8Array|undefined>;
  hasBlob(hash:string,signal?:AbortSignal):Promise<boolean|undefined>;
 putBlob(hash:string,bytes:UploadBlobV1):Promise<boolean>;
  storeBlob(hash:string,bytes:UploadBlobV1,signal?:AbortSignal):Promise<FleetVerdictV1>;
 putResult(key:string,bytes:Uint8Array,slot:string,signal?:AbortSignal):Promise<boolean|"diverged"|"stale">;
  storeResult(key:string,bytes:Uint8Array,slot:string,signal?:AbortSignal):Promise<FleetVerdictV1>;
 claim(key:string,owner:string,ttlMilliseconds:number,expectedMilliseconds?:number):Promise<FleetClaimV1>;
  renew(key:string,owner:string,ttlMilliseconds:number,signal?:AbortSignal):Promise<"granted"|"lost"|"fault">;
 release(key:string,owner:string,signal?:AbortSignal):Promise<void>;
 claimSlot(key:string,slot:string):Promise<boolean>;
 await(key:string,timeoutMilliseconds:number):Promise<"stored"|"lapsed"|"timeout"|"fault">;
}

const sendable=(bytes:UploadBlobV1):Uint8Array<ArrayBuffer>|Blob=>!(bytes instanceof Uint8Array)?bytes:bytes.buffer instanceof ArrayBuffer?new Uint8Array(bytes.buffer,bytes.byteOffset,bytes.byteLength):new Uint8Array(bytes);
function fresh(path:string,windowMs:number):boolean{try{return Date.now()-statSync(path).mtimeMs<windowMs;}catch{return false;}}
function stamp(directory:string,name:string,identity=""):void{try{mkdirSync(directory,{recursive:true});const path=join(directory,name);writeFileSync(path,identity);const now=new Date();utimesSync(path,now,now);}catch{}}

/** 📡️ The one HTTP call the fleet client needs: a request and its answer, nothing of the platform's `fetch` surface beyond that. */
export type FleetRequestV1=(input:RequestInfo|URL,init?:RequestInit)=>Promise<Response>;
/** ⏳️ Bounds both response headers and body consumption, even for a transport that ignores abort. */
async function readFleetResponseV1(request:FleetRequestV1,url:string,init:RequestInit,signal:AbortSignal):Promise<{status:number;body:Uint8Array}>{
 signal.throwIfAborted();
 let reader:ReadableStreamDefaultReader<Uint8Array>|undefined;
 const read=async()=>{
  const response=await request(url,{...init,signal}),body=response.body;
  if(signal.aborted){if(body)void body.cancel(signal.reason).catch(()=>{});signal.throwIfAborted();}
  if(!body||init.method==="HEAD")return {status:response.status,body:new Uint8Array(0)};
  reader=body.getReader();
  try{
   const chunks:Uint8Array[]=[];let size=0;
   for(;;){
    const row=await reader.read();
    signal.throwIfAborted();
    if(row.done)return {status:response.status,body:Buffer.concat(chunks,size)};
    chunks.push(row.value);size+=row.value.byteLength;
   }
  }catch(error){reader.releaseLock();throw error;}
 };
 return new Promise((resolve,reject)=>{
  const cleanup=()=>signal.removeEventListener("abort",abort);
  const abort=()=>{
   cleanup();reject(signal.reason);
   if(reader)void reader.cancel(signal.reason).catch(()=>{});
  };
  signal.addEventListener("abort",abort,{once:true});
  void read().then(value=>{cleanup();resolve(value);},error=>{cleanup();reject(error);});
 });
}

/** 📡️ Creates the client of one process. */
export function createFleetClientV1(settings:FleetSettingsV1,world:Readonly<{fetch?:FleetRequestV1}>={}):FleetClientV1{
 let signing:Promise<typeof fetch>|undefined;
 const signedFetch=(): Promise<typeof fetch>=>signing??=import("../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts").then(module=>module.fleetSignedFetchV1({root:settings.signedRoot!,audience:"cache",fetch:cacheTransportV1(process.env,{root:settings.signedRoot!,shortLived:true})}));
 const request:FleetRequestV1=world.fetch??(settings.signedRoot===undefined?sharedKeepAliveFetchV1():((input:RequestInfo|URL,init?:RequestInit)=>signedFetch().then(send=>send(input,init)))),base=`${settings.endpoint}/${settings.instance}`,headers=(extra:Record<string,string>={}):Record<string,string>=>({...(settings.token?{authorization:"Bearer "+settings.token}:{}),...extra});
 const bounded=(milliseconds:number):number=>settings.timeoutMilliseconds===undefined?milliseconds:Math.min(milliseconds,settings.timeoutMilliseconds);
 const downNow=createFleetOutageCheckV1(join(settings.stateDirectory,fleet.layout.down),fleet.breaker.downFaults,fleet.breaker.downMilliseconds);
 const gate=createFleetProbeGateV1(settings.stateDirectory,fleet.layout.episode,fleet.layout.probe,fleet.breaker);
 const deniedNow=():boolean=>{const path=join(settings.stateDirectory,fleet.layout.denied);if(!fresh(path,fleet.breaker.deniedMilliseconds))return false;try{return readFileSync(path,"utf8")===settings.identity;}catch{return false;}};
 let observations:AsyncLocalStorage<{fault?:FleetFaultObservationV1;busy?:true;silent?:true}>|undefined;
 const deadlines=new AsyncLocalStorage<number>();
 const observe=(category:FleetFaultCategoryV1)=>{
  const capture=observations?.getStore();
  if(capture!==undefined)capture.fault??={category,observedAtMs:Date.now()};
 };
 const mark=(fault:FleetFaultV1,category:FleetFaultCategoryV1=fault==="down"?"http":fault)=>{
  observe(category);
  if(fault==="down"){gate.fault();try{mkdirSync(settings.stateDirectory,{recursive:true});appendFileSync(join(settings.stateDirectory,fleet.layout.down),Date.now()+"\n");}catch{}}
  else if(fault==="denied")stamp(settings.stateDirectory,fleet.layout.denied,settings.identity);
  else stamp(settings.stateDirectory,fleet.layout.noClaims);
 };
 const busyNow=(status:number):boolean=>status===429||status===503;
 const faultOf=(status:number):FleetFaultV1=>status===401||status===403?"denied":status===404||status===405?"unsupported":"down";
 const reachablePath=join(settings.stateDirectory,fleet.layout.reachable);
 const reachableNow=():boolean=>fresh(reachablePath,fleet.breaker.reachableMilliseconds);
 let stampedAt=0;
 const reachable=():void=>{const at=Date.now();if(at-stampedAt<5000)return;stampedAt=at;stamp(settings.stateDirectory,fleet.layout.reachable);gate.success();};
 const slow=createFleetSlowGateV1(settings.stateDirectory,fleet.layout.slow,fleet.layout.turns,fleet.lookup);
 const silence=createFleetSilenceV1(settings.stateDirectory,{episode:fleet.layout.silent,run:fleet.layout.silentRun,probe:fleet.layout.silentProbe},{...fleet.lookup,forgetMilliseconds:fleet.breaker.episodeForgetMilliseconds});
 const healthy=async(signal?:AbortSignal):Promise<boolean>=>{
  if(fresh(join(settings.stateDirectory,fleet.layout.healthy),fleet.lookup.healthFreshMilliseconds))return true;
  try{const answered=await withDeadline(bounded(fleet.lookup.healthMilliseconds),signal,async deadline=>{const response=await readFleetResponseV1(request,`${settings.endpoint}/healthz`,{method:"GET",headers:headers()},deadline);return response.status>=200&&response.status<300;});if(answered)stamp(settings.stateDirectory,fleet.layout.healthy);return answered;}catch{return false;}
 };
 /** 📞️ One request with ride-through: the answer is the status and the whole body, read under the same deadline as the request ({@link withDeadline}: one timer and one listener on `signal`, both gone when the call returns, so a worker that makes thousands of calls on its long-lived signal keeps nothing per call, and no unread body holds a connection). A request sent `once` is not repeated after its deadline. A deadline that passes while the server answers its health check leaves the server up. Inside `within` no attempt and no pause outlasts the common deadline (plus `extra`, the time the bytes of a download need), unless the request is `uncapped` because a later caller takes it over. */
 async function call(method:string,url:string,timeout:number,init:{body?:BodyInit;headers?:Record<string,string>;transfer?:boolean;once?:boolean;uncapped?:boolean;extra?:number}={},signal?:AbortSignal):Promise<{status:number;body:Uint8Array}|FleetFaultV1>{
  const started=Date.now(),budget=reachableNow()?fleet.timeouts.rideThroughMilliseconds:0,common=init.uncapped?undefined:deadlines.getStore(),until=common===undefined?Infinity:common+(init.extra??0);
  for(let attempt=0;;attempt++){
   if(signal?.aborted)return "down";
   const room=until-Date.now();
   if(room<=0){observe("timeout");return "down";}
   let deadlineSignal:AbortSignal|undefined;
   try{
    const answer=await withDeadline(Math.min(init.transfer?timeout:bounded(timeout),room),signal,async deadline=>{deadlineSignal=deadline;return readFleetResponseV1(request,url,{method,headers:headers(init.headers),...(init.body===undefined?{}:{body:init.body})},deadline);});
    if(signal?.aborted)return "down";
    reachable();
    if(answer.status===401||method==="PUT"&&answer.status===403)mark("denied");
    return answer;
   }catch{
    if(signal?.aborted)return "down";
    const wait=Math.min(fleet.timeouts.rideThroughMaximumMilliseconds,fleet.timeouts.rideThroughInitialMilliseconds*2**attempt)*(0.5+Math.random());
    const timedOut=deadlineSignal?.aborted===true&&deadlineSignal.reason instanceof DOMException&&deadlineSignal.reason.name==="TimeoutError";
    if(timedOut&&init.once||attempt>=(settings.retries??Infinity)||Date.now()-started+wait>budget||Date.now()+wait>=until){
     const up=timedOut&&await healthy(signal);
     if(signal?.aborted)return "down";
     if(up){observe("timeout");slow.note(started);return "down";}
     try{rmSync(reachablePath,{force:true});}catch{}mark("down",timedOut?"timeout":"transport");return "down";
    }
    await sleepUnlessAborted(wait,signal);if(signal?.aborted)return "down";
   }
  }
 }
 const late=new Map<string,Promise<{status:number;body:Uint8Array}|FleetFaultV1>>();
 const within=async<T>(work:Promise<T>,milliseconds:number,signal?:AbortSignal):Promise<T|undefined>=>{
  const done=new AbortController();
  try{return await Promise.race([work,sleepUnlessAborted(milliseconds,signal===undefined?done.signal:AbortSignal.any([signal,done.signal])).then(()=>undefined)]);}finally{done.abort();}
 };
 const unanswered=(signal?:AbortSignal):FleetFaultV1=>{if(!signal?.aborted)observe("timeout");return "down";};
 /** 🛎️ One action lookup: it takes one of the machine's turns first, sends one request and waits `wait` milliseconds for it. A caller that will ask again keeps the running request past its wait, and the repeat takes it over. */
 async function lookup(url:string,wait:number,keep:boolean,signal?:AbortSignal):Promise<{status:number;body:Uint8Array}|FleetFaultV1>{
  const floor=fleet.timeouts.lookupMilliseconds,running=late.get(url);
  if(running!==undefined)return await within(running,bounded(floor),signal)??unanswered(signal);
  const started=Date.now(),budget=bounded(wait),{skip,probe}=silence.admit(started);
  if(skip){const capture=observations?.getStore();if(capture!==undefined)capture.silent=true;return "down";}
  const turn=slow.take()??await slow.turn(started+budget/2,signal);
  if(turn===undefined){probe?.release();return unanswered(signal);}
  const witness=probe!==undefined,left=budget-(Date.now()-started);
  const asked=call("GET",url,keep||witness?fleet.lookup.ceilingMilliseconds:left,{once:true,uncapped:keep||witness},signal).then(answer=>{if(typeof answer!=="string"){silence.answered();if(Date.now()-started<=floor)slow.quick();}return answer;}).finally(()=>{turn.release();probe?.release();});
  const answer=keep&&!witness?await within(asked,left,signal):await asked;
  if(answer===undefined&&!signal?.aborted){late.set(url,asked);slow.note(started);}
  if((answer===undefined||typeof answer==="string")&&!signal?.aborted)silence.unanswered(witness,Date.now());
  return answer??unanswered(signal);
 }
 const verdictOf=(answer:{status:number}|FleetFaultV1):FleetVerdictV1=>{
  if(typeof answer==="string")return "down";
  const status=answer.status;
  return status===200?"stored":status===507?"capacity":status===409?"diverged":status===422?"stale":status===400||status===413?"refused":"busy";
 };
 const storeBlob=async(hash:string,bytes:UploadBlobV1,signal?:AbortSignal):Promise<FleetVerdictV1>=>{
  if(hash===EMPTY)return "stored";
  return verdictOf(await call("PUT",`${base}/cas/${hash}`,blobTimeout(bytes instanceof Uint8Array?bytes.byteLength:bytes.size),{body:sendable(bytes),headers:{"content-type":"application/octet-stream"},transfer:true},signal));
 };
 const storeResult=async(key:string,bytes:Uint8Array,slot:string,signal?:AbortSignal):Promise<FleetVerdictV1>=>verdictOf(await call("PUT",`${base}/ac/${key}`,fleet.timeouts.claimMilliseconds*4,{body:sendable(bytes),headers:{"content-type":"application/octet-stream",[fleet.slotHeader]:slot}},signal));
 const json=<T>(body:Uint8Array):T|undefined=>{try{return JSON.parse(new TextDecoder().decode(body)) as T;}catch{return undefined;}};
 const blobTimeout=(size:number)=>bounded(fleet.timeouts.blobMilliseconds)+Math.ceil(size/fleet.timeouts.blobBytesPerSecond*1000);
 return Object.freeze<FleetClientV1>({
  settings,
  state(){return downNow()||gate.open()?"down":deniedNow()?"denied":"ok";},
  async observeFault<T>(work:()=>Promise<T>):Promise<FleetFaultCaptureV1<T>>{
   const capture:{fault?:FleetFaultObservationV1;busy?:true;silent?:true}={};
   const value=await (observations??=new AsyncLocalStorage<{fault?:FleetFaultObservationV1;busy?:true;silent?:true}>()).run(capture,work);
   return {value,...capture.fault===undefined?{}:{fault:capture.fault},...capture.busy?{busy:capture.busy}:{},...capture.silent?{silent:capture.silent}:{}};
  },
  within(untilMs,work){return deadlines.run(Math.min(untilMs,deadlines.getStore()??untilMs),work);},
  usable(){return!downNow()&&!deniedNow()&&gate.usable();},
  claimsUsable(){return settings.upload&&!fresh(join(settings.stateDirectory,fleet.layout.noClaims),fleet.breaker.noClaimsMilliseconds);},
  async getResult(key,signal,unit){
   const floor=fleet.timeouts.lookupMilliseconds,wait=unit===undefined?floor:fleetLookupBudgetV1(unit.costMs,floor,fleet.lookup);
   const answer=await lookup(`${base}/ac/${key}`,wait,(unit?.costMs??0)>=fleet.lookup.askAgainMilliseconds,signal);
   if(typeof answer==="string")return answer;
   if(answer.status===404)return "miss";
   if(busyNow(answer.status)){const capture=observations?.getStore();if(capture!==undefined&&unit!==undefined)capture.busy=true;return "miss";}
   if(answer.status!==200){const fault=faultOf(answer.status);mark(fault==="unsupported"?"down":fault,fault==="down"?"http":fault);return fault==="unsupported"?"down":fault;}
   return answer.body;
  },
  async hasResult(key,signal){
   const answer=await call("HEAD",`${base}/ac/${key}`,fleet.timeouts.lookupMilliseconds,{},signal);
   if(typeof answer==="string")return undefined;
   return answer.status===200?true:answer.status===404?false:undefined;
  },
  async slotKeys(slot){
   const answer=await call("GET",`${base}/v1/slots/${slot}`,fleet.timeouts.lookupMilliseconds);
   if(typeof answer==="string"||answer.status!==200)return undefined;
   const body=json<{slot?:string;keys?:{key?:unknown;storedAtMs?:unknown}[]}>(answer.body);
   return body?.slot===slot&&Array.isArray(body.keys)?body.keys.filter((row):row is {key:string;storedAtMs:number}=>typeof row.key==="string"&&/^[a-f0-9]{64}$/u.test(row.key)&&typeof row.storedAtMs==="number"):undefined;
  },
  async getBlob(hash,size,signal){
   if(signal?.aborted)return undefined;
   if(hash===EMPTY)return new Uint8Array(0);
   const answer=await call("GET",`${base}/cas/${hash}`,blobTimeout(size),{transfer:true,extra:Math.ceil(size/fleet.timeouts.blobBytesPerSecond*1000)},signal);
   if(typeof answer==="string"||answer.status!==200)return undefined;
   const bytes=answer.body;
   return bytes.length===size&&createHash("sha256").update(bytes).digest("hex")===hash?bytes:undefined;
  },
  async hasBlob(hash,signal){
   if(hash===EMPTY)return true;
   const answer=await call("HEAD",`${base}/cas/${hash}`,fleet.timeouts.headMilliseconds,{},signal);
   if(typeof answer==="string")return undefined;
   return answer.status===200?true:answer.status===404?false:undefined;
  },
  storeBlob,
  async putBlob(hash,bytes){return await storeBlob(hash,bytes)==="stored";},
  storeResult,
  async putResult(key,bytes,slot,signal){
   const verdict=await storeResult(key,bytes,slot,signal);
   return verdict==="diverged"||verdict==="stale"?verdict:verdict==="stored";
  },
  async claim(key,owner,ttlMilliseconds,expectedMilliseconds){
   const answer=await call("POST",`${base}/claim/ac/${key}`,fleet.timeouts.claimMilliseconds,{body:JSON.stringify({owner,ttlMilliseconds,...(expectedMilliseconds===undefined?{}:{expectedMilliseconds})}),once:true});
   if(typeof answer==="string")return {state:"unavailable",fault:answer};
   const body=json<FleetClaimV1 & {untilMilliseconds?:number}>(answer.body);
   if(answer.status===200&&body?.state==="granted")return {state:"granted",untilMilliseconds:Number(body.untilMilliseconds)};
   if(answer.status===200&&body?.state==="stored")return {state:"stored"};
   if(answer.status===409&&body?.state==="held")return {state:"held",by:String((body as {by?:string}).by),untilMilliseconds:Number(body.untilMilliseconds),...((body as {expectedMilliseconds?:number}).expectedMilliseconds===undefined?{}:{expectedMilliseconds:Number((body as {expectedMilliseconds?:number}).expectedMilliseconds)})};
   if(answer.status===503&&body?.state==="full")return {state:"full"};
   if(busyNow(answer.status))return {state:"unavailable",fault:"down"};
   const fault=faultOf(answer.status);mark(fault);
   return {state:"unavailable",fault};
  },
  async renew(key,owner,ttlMilliseconds,signal){
   const answer=await call("POST",`${base}/claim/ac/${key}/renew`,fleet.timeouts.claimMilliseconds,{body:JSON.stringify({owner,ttlMilliseconds})},signal);
   if(typeof answer==="string")return "fault";
   return answer.status===200?"granted":answer.status===409?"lost":"fault";
  },
  async claimSlot(key,slot){
   if(!settings.upload)return false;
   const answer=await call("POST",`${base}/v1/slots`,fleet.timeouts.claimMilliseconds,{body:JSON.stringify({entries:[{kind:"ac",key,slot}]}),headers:{"content-type":"application/json"}});
   return typeof answer!=="string"&&answer.status===200;
  },
  async release(key,owner,signal){await call("POST",`${base}/claim/ac/${key}/release`,fleet.timeouts.claimMilliseconds,{body:JSON.stringify({owner})},signal);},
  async await(key,timeoutMilliseconds){
   const slice=Math.min(fleet.timeouts.awaitSliceMilliseconds,Math.max(0,Math.floor(timeoutMilliseconds)));
   const answer=await call("GET",`${base}/claim/ac/${key}/await?timeoutMilliseconds=${slice}`,slice+fleet.timeouts.claimMilliseconds*2);
   if(typeof answer==="string"||answer.status!==200)return "fault";
   const body=json<{state?:string}>(answer.body);
   return body?.state==="stored"||body?.state==="lapsed"||body?.state==="timeout"?body.state:"fault";
  },
 });
}
