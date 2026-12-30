import {withDeadline} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {STORE_REACH_POLICY_V1,storeReachableV1} from "../🛜️store-reach/🟦️.ts";
import {existsSync,readFileSync} from "node:fs";
import {mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {randomUUID} from "node:crypto";
import {dirname,isAbsolute,join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readRemoteCachePolicyV1,readRemoteCacheTokenV1,resolveRemoteCacheContractV1,type RemoteCacheContractV1,type RemoteCachePolicyV1} from "../🟦️.ts";
import {fleetRoleAudienceV1,fleetSignedFetchV1,loadFleetSignerV1,readFleetOriginKeyV1,syncFleetIdentityV1} from "./🪪️identity/🟦️.ts";
import {cacheTransportV1} from "../🔌️keep-alive/🚇️relay/🟦️.ts";
import {countRemoteCacheClientV1} from "./🧮️client-counters/🟦️.ts";
import {REMOTE_CACHE_MISS_HEADER_V1} from "../🪦️dropped-keys/🟦️.ts";
import {CACHE_VOLUME_HEALING_V1,cacheRefusalStampV1,cacheVolumeHealingWaitV1,cacheRefusalKeyV1,classifyCacheRefusalV1,cacheOutageKeyV1,createCacheRefusalHoldsV1,heldCacheRefusalResponseV1} from "./🚧️refusal/🟦️.ts";
import {createSealedFetchV1} from "../🔐️sealed/🟦️.ts";
import {fleetEndpointCandidatesV1,fleetTcpProbeV1,readFleetAddressMirrorV1,readFleetAddressSetV1,readFleetLastGoodV1,resolveFleetEndpointV1,type FleetAddressLanguageV1,type FleetResolutionPathV1} from "../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🛰️ The facts of one fleet group, shaped by `🧬️schema/🔣️.json` (`Facts`): where its cache answers, under which namespace, with which fleet-scope credential, and (reserved) where its execution scheduler listens. */
export type FleetCacheFactsV1=Readonly<{version:1;group:string;generation:number;publishedAtMs:number;publisher:Readonly<{origin:string;directory:string;port:number}>;cache:Readonly<{instance:string;access:"read-write";protocols:readonly ["bazel-http","nx-self-hosted"];protocolVersion:1;transport?:"sealed"|"trusted-lan"}>;auth:Readonly<{scheme:"semio-fleet-v1";roles:readonly ["cache-read","cache-write","submit","worker","admin"]}>;execution?:Readonly<{origin:string;port:number;protocolVersion:number}>}>;

/** 🗃️ The last known copy of the facts on one machine, shaped by `LocalCopy`: when it was fetched and last checked, and which endpoint answered; `candidates` are the cache endpoints that the published addresses of its origin give and `selectedExecution` the scheduler endpoint that answered, both found by the resolver of `🧭️addresses` and never published. */
export type FleetCacheLocalCopyV1=Readonly<{version:1;fetchedAtMs:number;checkedAtMs:number;selectedEndpoint:string|null;candidates:readonly string[];selectedExecution:string|null;facts:FleetCacheFactsV1}>;

/** 🧾️ How one refresh ended: the copy is `fresh` (checked within the TTL, store not read), `checked` (store read, nothing new), `updated` (new facts stored), `stale` (store unreadable or slow, last known copy kept) or `absent` (nothing known). */
export type FleetCacheRefreshV1=Readonly<{state:"fresh"|"checked"|"updated"|"stale"|"absent";copy:FleetCacheLocalCopyV1|undefined;error?:string;via?:FleetResolutionPathV1}>;

/** 🧮️ The resolved remote cache of one process: the contract, the token (never printed), the input environment completed with the resolved values, and where endpoint and token came from. */
export type RemoteCacheResolutionV1=Readonly<{contract:RemoteCacheContractV1;token:string|undefined;environment:Readonly<Record<string,string|undefined>>;endpointFrom:"environment"|"fleet-facts";tokenFrom:"environment"|"fleet-identity"|"none";generation:number|null;instanceFrom:"environment"|"fleet-facts"|"policy";instanceRefused:string|null}>;

/** ⚙️ What `resolveRemoteCacheV1` may be told: the worktree root whose `.cache/f` holds the local copy, a ready-made copy (tests), and the policy. */
export type RemoteCacheResolutionOptionsV1=Readonly<{root?:string;copy?:FleetCacheLocalCopyV1;policy?:RemoteCachePolicyV1}>;

/** ⏱️ What `refreshFleetCacheFactsV1` may be told. */
export type FleetCacheRefreshOptionsV1=Readonly<{root:string;force?:boolean;ttlMilliseconds?:number;timeoutMilliseconds?:number;probeMilliseconds?:number;now?:number;fetch?:typeof fetch;report?:(line:string)=>void;language?:FleetAddressLanguageV1}>;

const TTL=30000,TIMEOUT=1500,PROBE=700,KEPT=7*86400000,pending=new Map<string,Promise<FleetCacheRefreshV1>>();

/** 🛡️ Validates one value against a named definition of the fleet schema and names the first problem. */
export function requireFleetCacheShapeV1(definition:"Facts"|"LocalCopy",value:unknown,message:string):void{
 const errors=validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema);
 if(errors.length)throw Error(`${message}: ${errors[0]}`);
}

/** 📍️ Where a group store keeps the facts: `<store>/v1/fleet/cache.json`. */
export function fleetCacheFactsPathV1(storeRoot:string):string{return join(storeRoot,"v1","fleet","cache.json");}

/** 📍️ Where a machine keeps its local copy: `<worktree>/.cache/f/cache-facts.json`. */
export function fleetCacheLocalPathV1(root:string):string{return machinePathV1(root,".cache","f","cache-facts.json");}

/** 📖️ Reads and validates the text of a facts file. */
export function parseFleetCacheFactsV1(text:string):FleetCacheFactsV1{
 const value=JSON.parse(text) as unknown;requireFleetCacheShapeV1("Facts",value,"Closed fleet cache facts required");return value as FleetCacheFactsV1;
}

/** 🏠️ The worktree root of this process, `SEMIO_WORKSPACE_ROOT` (every `repo` build sets it); `undefined` without it, so a test or a tool outside a build never reads the facts of the machine it happens to run on. */
export function fleetCacheRootV1(environment:Readonly<Record<string,string|undefined>>=process.env):string|undefined{
 const named=environment.SEMIO_WORKSPACE_ROOT;
 return named!==undefined&&named!==""&&isAbsolute(named)?named:undefined;
}

/** 🗂️ The store root that `.cache/f/machine.json` of a worktree names, or `undefined`. */
export function fleetStoreRootV1(root:string):string|undefined{
 if(process.env.SEMIO_FLEET_STORE_ROOT===STORE_REACH_POLICY_V1.unreachableRoot)return undefined;
 try{const value=(JSON.parse(readFileSync(machinePathV1(root,".cache","f","machine.json"),"utf8")) as {storeRoot?:unknown}).storeRoot;return typeof value==="string"&&value!==""?value:undefined;}catch{return undefined;}
}

/** 🗃️ Reads the local copy synchronously and never touches the store; `undefined` when it is absent, invalid or older than seven days. */
export function readLocalFleetCacheFactsV1(root:string,now:number=Date.now()):FleetCacheLocalCopyV1|undefined{
 try{
  const value=JSON.parse(readFileSync(fleetCacheLocalPathV1(root),"utf8")) as FleetCacheLocalCopyV1;
  requireFleetCacheShapeV1("LocalCopy",value,"Closed fleet cache copy required");
  return now-value.fetchedAtMs>KEPT?undefined:value;
 }catch{return undefined;}
}

const filled=(environment:Readonly<Record<string,string|undefined>>,name:string):string|undefined=>{const value=environment[name];return value===undefined||value===""?undefined:value;};
const origin=(endpoint:string):string=>{try{return new URL(endpoint).origin;}catch{return endpoint;}};

/** 🧷️ The name of the variable that makes an endpoint pointer of the environment win over healthy fleet facts: set to any value, `SEMIO_REMOTE_CACHE_ENDPOINT` is the operator's explicit choice. */
export const FLEET_POINTER_OVERRIDE_ENVIRONMENT_V1="SEMIO_REMOTE_CACHE_ENDPOINT_OVERRIDE";

/** 🪢️ Whether the endpoint pointer of the environment is a leftover that the fleet facts supersede: the fleet copy is present and healthy (its published addresses give at least one endpoint), the pointer names none of them, and the operator did not set the override variable. Machines provisioned before the facts existed carry such a pointer in their profile files; the facts are the source of truth. */
export function pointerSupersededV1(environment:Readonly<Record<string,string|undefined>>,endpointName:string,candidates:readonly string[]|undefined):boolean{
 const pointer=filled(environment,endpointName);
 return pointer!==undefined&&candidates!==undefined&&candidates.length>0&&filled(environment,FLEET_POINTER_OVERRIDE_ENVIRONMENT_V1)===undefined&&!candidates.some(endpoint=>origin(endpoint)===origin(pointer));
}

/** 🪢️ The instance (namespace) of the environment that the healthy fleet facts contradict: it is a leftover of an older provisioning and the facts, the single source of truth that the cache server publishes, win, unless the operator set the override variable; `undefined` when nothing contradicts. A leftover wrote entries into a namespace that no reader of the fleet looks into. */
export function instanceRefusedV1(environment:Readonly<Record<string,string|undefined>>,instanceName:string,facts:Readonly<{cache:Readonly<{instance:string}>}>|undefined):string|undefined{
 const value=filled(environment,instanceName);
 return value!==undefined&&facts!==undefined&&value!==facts.cache.instance&&filled(environment,FLEET_POINTER_OVERRIDE_ENVIRONMENT_V1)===undefined?value:undefined;
}

/** 🧭️ THE resolver of every client of the remote cache: the environment first, field by field, then the fleet facts of the local copy. The credential of a joined machine is its own signing identity (`tokenFrom: fleet-identity`, no secret in any variable or file that others read) and is only ever used for an endpoint the facts name, so an explicitly foreign endpoint never sees even a signature; an operator token from the environment (`tokenFrom: environment`) is sent as before. Synchronous and local: a stalled store cannot stall a caller; keep the copy fresh with `refreshFleetCacheFactsV1`. `undefined` means the remote cache is off. */
export function resolveRemoteCacheV1(environment:Readonly<Record<string,string|undefined>>,options:RemoteCacheResolutionOptionsV1={}):RemoteCacheResolutionV1|undefined{
 const policy=options.policy??readRemoteCachePolicyV1(),names=policy.environment,root=options.root??fleetCacheRootV1(environment),copy=options.copy??(root===undefined?undefined:readLocalFleetCacheFactsV1(root)),facts=copy?.facts;
 const overlay:Record<string,string|undefined>={...environment},pointer=filled(environment,names.endpoint),superseded=pointerSupersededV1(environment,names.endpoint,copy?.candidates),explicit=superseded?undefined:pointer,tokenName=filled(environment,names.tokenEnvironment)??policy.defaults.tokenEnvironment,own=filled(environment,tokenName);
 let endpointFrom:RemoteCacheResolutionV1["endpointFrom"]="environment",named=false;
 const instanceRefused=instanceRefusedV1(environment,names.instance,facts),instanceFrom:RemoteCacheResolutionV1["instanceFrom"]=facts!==undefined&&copy!==undefined&&(filled(environment,names.instance)===undefined||instanceRefused!==undefined)?"fleet-facts":filled(environment,names.instance)===undefined?"policy":"environment";
 if(facts!==undefined&&copy!==undefined){
  if(explicit===undefined){overlay[names.endpoint]=copy.selectedEndpoint??copy.candidates[0];endpointFrom="fleet-facts";}
  if(filled(environment,names.instance)===undefined||instanceRefused!==undefined)overlay[names.instance]=facts.cache.instance;
  if(filled(environment,names.access)===undefined)overlay[names.access]=facts.cache.access;
  named=copy.candidates.some(endpoint=>origin(endpoint)===origin(overlay[names.endpoint]??""));
 }
 const contract=resolveRemoteCacheContractV1(overlay,policy);
 if(contract===undefined)return undefined;
 const token=readRemoteCacheTokenV1(contract,overlay),tokenFrom:RemoteCacheResolutionV1["tokenFrom"]=token!==undefined?"environment":named&&root!==undefined&&loadFleetSignerV1(root,"cache-read")!==undefined?"fleet-identity":"none";
 if(tokenFrom==="fleet-identity")overlay.SEMIO_REMOTE_CACHE_SIGNED="1";
 return Object.freeze({contract,token,environment:Object.freeze(overlay),endpointFrom,tokenFrom,generation:facts?.generation??null,instanceFrom,instanceRefused:instanceRefused??null});
}

const copies=new Map<string,{at:number;copy:FleetCacheLocalCopyV1|undefined}>();
const facted=(root:string):FleetCacheLocalCopyV1|undefined=>{const known=copies.get(root),now=Date.now();if(known!==undefined&&now-known.at<5000)return known.copy;const copy=readLocalFleetCacheFactsV1(root);copies.set(root,{at:now,copy});return copy;};

/** 🔁️ How long a refused request waits before its one retry against the same endpoint: a restarting or briefly busy cache server answers again within this time, and the request counts as refused only if the second answer refuses too. */
export const REMOTE_CACHE_RETRY_DELAY_MILLISECONDS_V1=250;
const RETRYABLE_STATUSES_V1:ReadonlySet<number>=new Set([429,502,503,504]);
const replayable=(input:RequestInfo|URL,init?:RequestInit):boolean=>(typeof input==="string"||input instanceof URL)&&(init?.body===undefined||init.body===null||typeof init.body==="string"||init.body instanceof Uint8Array||init.body instanceof ArrayBuffer);
async function retryRefusedOnceV1(send:typeof fetch,input:RequestInfo|URL,init?:RequestInit):Promise<Response>{
 if(!replayable(input,init)||init?.signal?.aborted===true)return send(input,init);
 let first:Response;
 try{first=await send(input,init);}catch(error){
  const name=(error as {name?:string}|null)?.name;
  if(name==="AbortError"||name==="TimeoutError"||init?.signal?.aborted)throw error;
  await new Promise(resolve=>setTimeout(resolve,REMOTE_CACHE_RETRY_DELAY_MILLISECONDS_V1));
  return send(input,init);
 }
 let current=first;
 for(let attempt=0;attempt<CACHE_VOLUME_HEALING_V1.maximumRetries;attempt++){
  const healing=cacheVolumeHealingWaitV1(current);
  if(healing===undefined||init?.signal?.aborted)break;
  await current.body?.cancel().catch(()=>{});
  await new Promise(resolve=>setTimeout(resolve,Math.max(REMOTE_CACHE_RETRY_DELAY_MILLISECONDS_V1,healing)));
  current=await send(input,init);
 }
 if(current!==first||!RETRYABLE_STATUSES_V1.has(current.status))return current;
 await first.body?.cancel().catch(()=>{});
 await new Promise(resolve=>setTimeout(resolve,REMOTE_CACHE_RETRY_DELAY_MILLISECONDS_V1));
 return send(input,init);
}

const demanding=new Set<string>();let saidUnsigned=false;
/** 🏠️ The checkout that holds `start`: the nearest directory at or above it with `.cache/f/machine.json`; `undefined` outside any checkout. */
export function fleetCheckoutRootV1(start:string):string|undefined{
 for(let at=start;;at=dirname(at)){if(existsSync(join(at,".cache","f","machine.json")))return at;if(dirname(at)===at)return undefined;}
}
/** 🙊️ The answer for a request that was not sent because it would have gone without a signature to a cache that demands one. */
const unsentResponseV1=(where:string):Response=>{
 const text=`Not sent: ${where} demands a fleet signature and this process has no identity for it (set SEMIO_WORKSPACE_ROOT to the checkout). / Nicht gesendet: ${where} verlangt eine Flotten-Signatur und dieser Prozess hat dafür keine Identität (SEMIO_WORKSPACE_ROOT auf die Arbeitskopie setzen).`;
 if(!saidUnsigned){saidUnsigned=true;console.error(text);}
 return new Response(text+"\n",{status:401,headers:{"content-type":"text/plain","x-semio-refusal":"unsigned"}});
};

/** 🪝️ The fleet transport applies endpoint-scoped bearer or role credentials. Observation requires credentials and skips client counters, refusal holds and identity refresh. */
export function remoteCacheFetchV1(environment:Readonly<Record<string,string|undefined>>,options:Readonly<{root?:string;base?:typeof fetch;shortLived?:boolean;retryRefused?:boolean;observeOnly?:boolean;audience?:"cache"|"execution";maximumResponseBytes?:number;checkoutStarts?:readonly string[];roleOf?:(method:string,pathname:string)=>import("./🪪️identity/🟦️.ts").FleetRoleV1}>={}):typeof fetch{
 const policy=readRemoteCachePolicyV1(),root=options.root??fleetCacheRootV1(environment),base=options.base??cacheTransportV1(environment,{...root===undefined?{}:{root},...options.shortLived===undefined?{}:{shortLived:options.shortLived}}),tokenName=filled(environment,policy.environment.tokenEnvironment)??policy.defaults.tokenEnvironment,token=filled(environment,tokenName),audience=options.audience??"cache";
 const signed=root===undefined?undefined:fleetSignedFetchV1({root,audience,...(options.roleOf===undefined?{}:{roleOf:options.roleOf}),fetch:base});
 const named=(url:string):boolean=>{if(root===undefined)return false;const copy=facted(root);if(copy===undefined)return false;const where=origin(url);return copy.candidates.some(endpoint=>origin(endpoint)===where)||(copy.selectedExecution!==null&&(origin(copy.selectedExecution)===where||sameHost(copy.selectedExecution,url)))||(copy.facts.execution!==undefined&&copy.candidates.some(endpoint=>sameHost(endpoint,url)));};
 const pointer=filled(environment,policy.environment.endpoint),explicitNow=():string|undefined=>pointer===undefined||pointerSupersededV1(environment,policy.environment.endpoint,root===undefined?undefined:facted(root)?.candidates)?undefined:pointer;
 const lateSigned=(url:string,method:string,input:RequestInfo|URL,init:RequestInit|undefined):Promise<Response>|undefined=>{
  const role=options.roleOf?.(method,new URL(url).pathname)??(method==="GET"||method==="HEAD"?"cache-read":"cache-write");
  if(!fleetRoleAudienceV1(role,audience))return undefined;
  for(const start of options.checkoutStarts??[process.cwd(),import.meta.dir]){
   const found=fleetCheckoutRootV1(start);
   if(found!==undefined&&facted(found)?.candidates.some(endpoint=>origin(endpoint)===origin(url))===true&&loadFleetSignerV1(found,role)!==undefined)return fleetSignedFetchV1({root:found,audience,roleOf:()=>role,fetch:base})(input,init);
  }
  return undefined;
 };
 const bare=async(url:string,method:string,input:RequestInfo|URL,init:RequestInit|undefined):Promise<Response>=>{
  const where=origin(url);
  if(new URL(url).pathname==="/healthz"||new Headers(init?.headers).has("authorization"))return base(input,init);
  if(environment.SEMIO_REMOTE_CACHE_SIGNED==="1"||demanding.has(where))return lateSigned(url,method,input,init)??unsentResponseV1(where);
  const response=await base(input,init);
  if(response.status!==401||response.headers.get("www-authenticate")!=="Semio-Fleet")return response;
  demanding.add(where);
  const again=replayable(input,init)?lateSigned(url,method,input,init):undefined;
  if(again===undefined)return response;
  await response.body?.cancel().catch(()=>{});
  return again;
 };
 const send=((input:RequestInfo|URL,init?:RequestInit)=>{
  const url=typeof input==="string"||input instanceof URL?String(input):input.url,isNamed=named(url),method=(init?.method??(typeof input==="object"&&!(input instanceof URL)?input.method:"GET")).toUpperCase();
  const role=isNamed?(options.roleOf?.(method,new URL(url).pathname)??(method==="GET"||method==="HEAD"?"cache-read":"cache-write")):undefined;
  const canSign=role!==undefined&&root!==undefined&&fleetRoleAudienceV1(role,audience)&&loadFleetSignerV1(root,role)!==undefined;
  const canUseToken=token!==undefined&&(isNamed||(explicit=>explicit!==undefined&&origin(url)===origin(explicit))(explicitNow()));
  if(options.observeOnly){
   if(method!=="GET")return Promise.reject(new Error("Only GET can observe the fleet"));
   if(!canSign&&!canUseToken)return Promise.reject(new Error("Fleet observation credentials unavailable"));
  }
  const copied=root===undefined||!isNamed?undefined:facted(root),facts=copied?.facts;
  if(canSign&&facts!==undefined&&facts.cache.transport==="sealed"&&copied?.candidates.some(endpoint=>origin(endpoint)===origin(url))===true&&root!==undefined)return sealedSignedV1(root,facts.group,audience,base,role!,options.maximumResponseBytes)(input,init);
  if(canSign&&signed!==undefined)return signed(input,init);
  if(canUseToken){const headers=new Headers(init?.headers);headers.set("authorization",`Bearer ${token}`);return base(input,{...init,headers});}
  return bare(url,method,input,init);
 }) as typeof fetch;
 if(options.observeOnly)return send;
 const counted=(input:RequestInfo|URL,init?:RequestInit):Promise<Response>=>{
  const pending=options.retryRefused===false?send(input,init):retryRefusedOnceV1(send,input,init);
  if(root===undefined)return pending;
  const target=typeof input==="string"||input instanceof URL?String(input):input.url,method=init?.method??(typeof input==="object"&&!(input instanceof URL)?input.method:undefined)??"GET";return pending.then(response=>{countRemoteCacheClientV1(root,target,method,response.status,undefined,{miss:response.headers.get(REMOTE_CACHE_MISS_HEADER_V1),refusal:response.headers.get(CACHE_VOLUME_HEALING_V1.header)});return response;},error=>{const name=(error as {name?:string}|null)?.name;if(name!=="AbortError")countRemoteCacheClientV1(root,target,method,0,name);throw error;});
 };
 if(root===undefined)return counted as typeof fetch;
 const credentialed=(url:string):boolean=>named(url)||(token!==undefined&&(explicit=>explicit!==undefined&&origin(url)===origin(explicit))(explicitNow())),holds=createCacheRefusalHoldsV1({root,policy:policy.refusal,...token===undefined?{}:{token}}),refreshed=new Set<string>(),refusing=(status:number):boolean=>status===401||status===403;
 return ((input:RequestInfo|URL,init?:RequestInit)=>{
  const target=typeof input==="string"||input instanceof URL?String(input):input.url;
  if(!credentialed(target))return counted(input,init);
  const kind=cacheRefusalKeyV1(init?.method??(typeof input==="object"&&!(input instanceof URL)?input.method:undefined)??"GET",target),outage=cacheOutageKeyV1(target),down=holds.held(outage);
  if(down!==undefined)return Promise.resolve(heldCacheRefusalResponseV1(down));
  const held=holds.held(kind);
  if(held!==undefined)return Promise.resolve(heldCacheRefusalResponseV1(held));
  const stamp=holds.stamp(),sent=Date.now();
  return counted(input,init).then(async response=>{
   holds.clear(outage);
   if(response.headers.get("x-semio-refusal")==="unsigned")return response;
   if(!refusing(response.status)){if(response.status<500)holds.clear(kind);return response;}
   if(replayable(input,init)&&!refreshed.has(stamp)){
    if(refreshed.size>=8)refreshed.clear();
    refreshed.add(stamp);
    const fresh=await refreshFleetCredentialV1(root,token);
    if(fresh!==stamp){
     await response.body?.cancel().catch(()=>{});
     const again=Date.now(),second=await counted(input,init);
     if(refusing(second.status))holds.refuse(kind,fresh,classifyCacheRefusalV1(root),again);else if(second.status<500)holds.clear(kind);
     return second;
    }
   }
   holds.refuse(kind,stamp,classifyCacheRefusalV1(root),sent);
   return response;
  },error=>{const name=(error as {name?:string}|null)?.name;if(name!=="AbortError"&&name!=="TimeoutError")holds.refuse(outage,stamp,"unreachable",sent);throw error;});
 }) as typeof fetch;
}
/** 🔁️ Asks again for everything a refused credential depends on: forgets the server key and the fleet facts this process holds, makes sure the identity of this machine exists and its registration is published to the group store, and names the credential afterwards (`cacheRefusalStampV1`), so the caller retries once only when it has changed. Never throws. */
export async function refreshFleetCredentialV1(root:string,token?:string):Promise<string>{
 sealedFetchers.clear();copies.delete(root);
 await syncFleetIdentityV1({root,timeoutMilliseconds:1500});
 return cacheRefusalStampV1(root,token);
}
const sealedFetchers=new Map<string,typeof fetch>();
const sealedSignedV1=(root:string,group:string,audience:"cache"|"execution",base:typeof fetch,role:import("./🪪️identity/🟦️.ts").FleetRoleV1,maximumBytes?:number):typeof fetch=>{
 const key=`${root}\0${group}\0${audience}\0${role}\0${maximumBytes??"standard"}`;
 let found=sealedFetchers.get(key);
 if(found===undefined){
  let held:{key:string;at:number}|undefined;
   const serverKey=async(_url:URL,signal?:AbortSignal):Promise<string|undefined>=>{
    signal?.throwIfAborted();
   if(held!==undefined&&Date.now()-held.at<60000)return held.key;
    const store=fleetStoreRootV1(root),read=store===undefined?undefined:await readFleetOriginKeyV1([store],`${group}-server`,signal);
   if(read!==undefined)held={key:read,at:Date.now()};
   return read;
  };
  found=fleetSignedFetchV1({root,audience,roleOf:()=>role,fetch:createSealedFetchV1({group,serverKey,fetch:base,...maximumBytes===undefined?{}:{maximumBytes}})});
  if(sealedFetchers.size>64)sealedFetchers.clear();
  sealedFetchers.set(key,found);
 }
 return found;
};
const sameHost=(left:string,right:string):boolean=>{try{return new URL(left).hostname===new URL(right).hostname;}catch{return false;}};

/** 🔭️ The execution scheduler of the group from the local copy (the endpoint that answered at the last refresh), or `undefined` while none is published or none answers. */
export function readFleetExecutionV1(environment:Readonly<Record<string,string|undefined>>=process.env,options:Readonly<{root?:string;copy?:FleetCacheLocalCopyV1}>={}):Readonly<{endpoint:string;protocolVersion:number}>|undefined{
 const root=options.root??fleetCacheRootV1(environment),copy=options.copy??(root===undefined?undefined:readLocalFleetCacheFactsV1(root));
 return copy?.selectedExecution!==null&&copy?.selectedExecution!==undefined&&copy.facts.execution!==undefined?{endpoint:copy.selectedExecution,protocolVersion:copy.facts.execution.protocolVersion}:undefined;
}

async function bounded<T>(work:Promise<T>,milliseconds:number,what:string):Promise<T>{
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{return await Promise.race([work,new Promise<never>((_,reject)=>{timer=setTimeout(()=>reject(refuseBuildV1("failed","remote-cache.took-longer-than-ms",{what:String(what),milliseconds:String(milliseconds)})),milliseconds);})]);}
 finally{if(timer)clearTimeout(timer);work.catch(()=>{});}
}

async function answers(endpoint:string,signal:AbortSignal,ask:typeof fetch):Promise<boolean>{
 try{const response=await ask(`${endpoint}/healthz`,{signal});await response.body?.cancel();return response.status===200;}catch{return false;}
}

/** 🪟️ Renames a staged file over its target; on Windows a reader that holds the target open (every compiler wrapper reads this copy) makes the rename fail with `EPERM`, `EBUSY` or `EACCES` for a moment, so it is retried a few times with a short pause before the error counts. */
export async function renameOverReadersV1(from:string,to:string,platform:NodeJS.Platform=process.platform,pause:(milliseconds:number)=>Promise<void>=milliseconds=>new Promise(done=>setTimeout(done,milliseconds)),rename_:typeof rename=rename):Promise<number>{
 for(let attempt=0;;attempt++){
  try{await rename_(from,to);return attempt;}
  catch(error){const code=(error as NodeJS.ErrnoException).code;if(platform!=="win32"||attempt>=5||(code!=="EPERM"&&code!=="EBUSY"&&code!=="EACCES"))throw error;await pause(20*(attempt+1));}
 }
}

async function store(root:string,copy:FleetCacheLocalCopyV1):Promise<void>{
 const path=fleetCacheLocalPathV1(root),temporary=`${path}.${process.pid}-${randomUUID()}.tmp`;
 await mkdir(dirname(path),{recursive:true});
 try{await writeFile(temporary,JSON.stringify(copy)+"\n",{mode:0o600});await renameOverReadersV1(temporary,path);}catch(error){await rm(temporary,{force:true}).catch(()=>{});throw error;}
}

const FLEET_STORE_MOUNTS=new Set(["/Volumes/semio-store","/mnt/semio-store","S:\\","S:/"]);

/** 🆔️ The group id that `.cache/f/machine.json` of a worktree names, or `undefined`. */
export function fleetGroupIdV1(root:string):string|undefined{
 try{const value=(JSON.parse(readFileSync(machinePathV1(root,".cache","f","machine.json"),"utf8")) as {groupId?:unknown}).groupId;return typeof value==="string"&&value!==""?value:undefined;}catch{return undefined;}
}

async function ensureMountedStoreReachable(root:string,storeRoot:string,milliseconds:number):Promise<void>{
 const group=fleetGroupIdV1(root);
 if(!await storeReachableV1(storeRoot))throw refuseBuildV1("failed","remote-cache.fleet-store-server-server-2049-is-unreachable",{group:String(group)});
 if(group===undefined||!FLEET_STORE_MOUNTS.has(storeRoot)||await readFleetAddressMirrorV1(root,`${group}-server`)===undefined)return;
 if(await resolveFleetEndpointV1({root,origin:`${group}-server`,service:"store",port:2049,probe:fleetTcpProbeV1,timeoutMs:Math.min(milliseconds,500)})===undefined)throw refuseBuildV1("failed","remote-cache.fleet-store-server-server-2049-is-unreachable",{group:String(group)});
}

async function refresh(options:FleetCacheRefreshOptionsV1):Promise<FleetCacheRefreshV1>{
 const now=options.now??Date.now(),local=readLocalFleetCacheFactsV1(options.root,now);
 if(options.force!==true&&local!==undefined&&now-local.checkedAtMs<(options.ttlMilliseconds??TTL))return {state:"fresh",copy:local};
 try{
  const storeRoot=fleetStoreRootV1(options.root);
  if(storeRoot===undefined)throw refuseBuildV1("failed","remote-cache.no-store-root-in-cache-f-machine");
  await ensureMountedStoreReachable(options.root,storeRoot,options.timeoutMilliseconds??TIMEOUT);
  await syncFleetIdentityV1({root:options.root,...(options.timeoutMilliseconds===undefined?{}:{timeoutMilliseconds:options.timeoutMilliseconds})});
  const text=await bounded(readFile(fleetCacheFactsPathV1(storeRoot),"utf8"),options.timeoutMilliseconds??TIMEOUT,"reading the fleet cache facts"),facts=parseFleetCacheFactsV1(text),unchanged=local!==undefined&&JSON.stringify(local.facts)===JSON.stringify(facts);
  const probeMilliseconds=options.probeMilliseconds??PROBE,ask=options.fetch??fetch,common={root:options.root,storeRoot,timeoutMs:probeMilliseconds,...options.now===undefined?{}:{now:options.now},...options.report===undefined||options.language===undefined?{}:{report:options.report,language:options.language}};
  const found=await resolveFleetEndpointV1({...common,origin:facts.publisher.origin,service:"cache",port:facts.publisher.port,probe:(endpoint,signal)=>answers(endpoint,signal,ask)}),selectedEndpoint=found?.endpoint??null;
  if(selectedEndpoint===null&&local!==undefined&&!unchanged&&local.selectedEndpoint!==null)return {state:"stale",copy:local,error:"no endpoint of the published facts answers; the previous good copy is kept"};
  const execution=facts.execution,foundExecution=execution===undefined?undefined:await resolveFleetEndpointV1({...common,origin:execution.origin,service:"execution",port:execution.port,probe:fleetTcpProbeV1}),published=await readFleetAddressSetV1(storeRoot,facts.publisher.origin,options.now);
  const remembered=await readFleetLastGoodV1(options.root,`${facts.publisher.origin}/cache`),candidates=[...new Set([...selectedEndpoint===null?(remembered===undefined?[]:[remembered]):[selectedEndpoint],...fleetEndpointCandidatesV1({set:published?.set,local:[],port:facts.publisher.port})])];
  const keptExecution=foundExecution===undefined&&execution!==undefined&&local?.selectedExecution!=null&&local.facts.execution?.origin===execution.origin&&local.facts.execution.port===execution.port?local.selectedExecution:null;
  const copy:FleetCacheLocalCopyV1={version:1,fetchedAtMs:unchanged?local.fetchedAtMs:now,checkedAtMs:now,selectedEndpoint,candidates,selectedExecution:foundExecution?.endpoint??keptExecution,facts};
  await store(options.root,copy);
  return {state:unchanged?"checked":"updated",copy,...found===undefined?{}:{via:found.via}};
 }catch(error){
  return {state:local===undefined?"absent":"stale",copy:local,error:String((error as Error)?.message??error).slice(0,200)};
 }
}

/** 🔄️ Brings the local copy up to date from the group store: skipped within the TTL (30 s), otherwise `<store>/v1/fleet/cache.json` is read through the store root of `.cache/f/machine.json` within the timeout (1.5 s), the endpoints are probed on `/healthz` (700 ms each, the last answering one first) and the copy is replaced atomically with mode 0600. A stalled or missing store keeps the last known copy (`stale`), and with none the caller stays local (`absent`); this never throws. `force` ignores the TTL, which is what a caller does after a 401, because the credential may have rotated. Concurrent calls of one process for one root share one run. */
export function refreshFleetCacheFactsV1(options:FleetCacheRefreshOptionsV1):Promise<FleetCacheRefreshV1>{
 const key=`${resolve(options.root)}\0${options.force===true}`,running=pending.get(key);
 if(running!==undefined)return running;
 const started=refresh(options).finally(()=>{pending.delete(key);});pending.set(key,started);return started;
}

/** 🩺️ What `resolveAuthorisedRemoteCacheV1` found: the resolution (`undefined` = off), how the facts refresh ended, the status the probe route answered (`null` = unreachable) and whether it counts as authorised (200 or 404). */
export type AuthorisedRemoteCacheV1=Readonly<{resolution:RemoteCacheResolutionV1|undefined;refresh:FleetCacheRefreshV1|undefined;status:number|null;authorised:boolean}>;

/** 🔐️ Resolves the remote cache the way a build needs it: refresh the facts (TTL, timeout; this also registers the identity of the machine in the group store), resolve, probe the Nx archive route once. A 401 or an unreachable endpoint with fleet facts at hand forces a refresh (a new identity may not be known to the server yet, another endpoint may answer) and tries once more. Never throws and never waits longer than a few probes, so a dead cache degrades to local. */
export async function resolveAuthorisedRemoteCacheV1(environment:Readonly<Record<string,string|undefined>>,options:Readonly<{root?:string;probeMilliseconds?:number;timeoutMilliseconds?:number;fetch?:typeof fetch;now?:number;maximumResponseBytes?:number;signal?:AbortSignal}>={}):Promise<AuthorisedRemoteCacheV1>{
 const root=options.root??fleetCacheRootV1(environment),ask=options.fetch??fetch,refreshOptions=(force:boolean)=>({root:root!,force,...(options.timeoutMilliseconds===undefined?{}:{timeoutMilliseconds:options.timeoutMilliseconds}),...(options.probeMilliseconds===undefined?{}:{probeMilliseconds:options.probeMilliseconds}),...(options.fetch===undefined?{}:{fetch:options.fetch}),...(options.now===undefined?{}:{now:options.now})});
 const probe=async(resolution:RemoteCacheResolutionV1):Promise<number|null>=>{
  try{
   return await withDeadline(options.probeMilliseconds??1500,options.signal,async signal=>{
    const response=await remoteCacheFetchV1({...environment,...resolution.environment},{...(root===undefined?{}:{root}),base:ask,...options.maximumResponseBytes===undefined?{}:{maximumResponseBytes:options.maximumResponseBytes}})(`${resolution.contract.endpoint}/${resolution.contract.instance}/v1/cache/semio-probe`,{signal});
    await response.body?.cancel();return response.status;
   });
  }catch{options.signal?.throwIfAborted();return null;}
 };
 const accepted=(status:number|null):boolean=>status===200||status===404;
 options.signal?.throwIfAborted();
 let refresh=root===undefined?undefined:await refreshFleetCacheFactsV1(refreshOptions(false));
 options.signal?.throwIfAborted();
 let resolution=resolveRemoteCacheV1(environment,root===undefined?{}:{root});
 if(resolution===undefined)return {resolution,refresh,status:null,authorised:false};
 let status=await probe(resolution);
 if(!accepted(status)&&root!==undefined&&refresh?.copy!==undefined&&(status===401||status===403||status===null)){
  refresh=await refreshFleetCacheFactsV1(refreshOptions(true));
  options.signal?.throwIfAborted();
  const again=resolveRemoteCacheV1(environment,{root});
  if(again!==undefined&&(again.contract.endpoint!==resolution.contract.endpoint||again.token!==resolution.token||again.tokenFrom!==resolution.tokenFrom)){resolution=again;status=await probe(again);}
 }
 return {resolution,refresh,status,authorised:accepted(status)};
}
