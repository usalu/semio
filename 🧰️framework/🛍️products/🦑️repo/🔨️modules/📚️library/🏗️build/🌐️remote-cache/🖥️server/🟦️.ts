import {remoteCacheFileBudgetOfMachineV1} from "../📏️fd-budget/🟦️.ts";
import {createHash,timingSafeEqual} from "node:crypto";
import {casEnforceTickV1,type CasGuardPortsV1} from "../../🗄️cas/🚦️guard/🟦️.ts";
import {readCasCensusV1,readCasUsageHintV1} from "../../🗄️cas/🧹️collector/🟦️.ts";
import {casTextV1} from "../../🗄️cas/🧬️schema/🟦️.ts";
import type {CasStoreV1} from "../../🗄️cas/🗃️store/🟦️.ts";
import {CAS_LEASE_HEADER_V1,parseCasLeaseHeaderV1} from "../../🗄️cas/📌️pins/🟦️.ts";
import {remoteCacheBoundV1,remoteCacheOwnHolderV1,remoteCachePressureBytesV1,type RemoteCacheUploadDemandV1} from "../⚖️pin-budget/🟦️.ts";
import {casEffectiveCapBytesV1,casKeepFreeBytesV1,casRefusalCapBytesV1,casReserveBytesV1,declareCasRoleV1,measureCasPartitionV1} from "../../🗄️cas/🌡️partition/🟦️.ts";
import {writeCasServerBoundV1} from "../../🗄️cas/✂️slice/🟦️.ts";
import {createFleetGateV1,type FleetAccessV1,type FleetGateV1} from "../🛰️fleet/🪪️identity/🛂️gate/🟦️.ts";
import {readFleetOriginPrivateV1,createFleetRegistryV1,createFleetVerifierV1,fleetContentHashV1,FLEET_CONTENT_HEADER_V1,type FleetKeyStateV1} from "../🛰️fleet/🪪️identity/🟦️.ts";
import {createFleetSignaturePoolV1} from "../🛰️fleet/🪪️identity/🧵️signature-pool/🟦️.ts";
import {CACHE_VOLUME_HEALING_V1} from "../🛰️fleet/🚧️refusal/🟦️.ts";
import {openProvenanceV1,PROVENANCE_SUPERSEDING_CLASSES_V1,PROVENANCE_VOLATILE_OUTPUTS_V1,provenanceClassV1,provenanceDifferingV1,provenanceFingerprintV1,provenanceStreamsEquivalentV1,type ConsumptionV1,type DivergenceHourV1,type DivergenceV1,type DivergenceWindowV1,type ProvenanceV1} from "../🧾️provenance/🟦️.ts";
import {createMirrorHandlerV1} from "../🪞️mirror/🟦️.ts";
import {openCounterLedgerV1,type CounterLedgerV1} from "../../📈️counter-ledger/🟦️.ts";
import {createSealedHandlerV1,exchangePrivateKeyV1,isSealedRequestV1} from "../🔐️sealed/🟦️.ts";
import {FLEET_HOP_HEADER_V1,type FleetPeerCountersV1,type FleetPeerReadThroughV1} from "../🧭️peers/🟦️.ts";
import {runtimeFileV1,runtimeServeV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌍️serve/🟦️.ts";
import {closeSync,openSync} from "node:fs";
import {mkdir,stat} from "node:fs/promises";
import {totalmem} from "node:os";
import {createRemoteCacheBufferBudgetV1,remoteCacheBufferRefusalV1,remoteCacheMemoryBoundsV1,REMOTE_CACHE_MEMORY_POLICY_V1,type RemoteCacheMemoryLevelV1} from "../🧠️memory/🟦️.ts";
import {join} from "node:path";
import {parseRemoteCacheActionResultV1,parseRemoteCacheStableResultV1,validateRemoteCacheActionResultV1,type RemoteCacheValidationV1} from "../🔬️action-result/🟦️.ts";
import {acquireRemoteCacheLockV1,renewRemoteCacheLockV1,REMOTE_CACHE_COLLECTOR_LOCK_V1,REMOTE_CACHE_SERVER_LOCK_V1} from "../🧹️collector/🟦️.ts";
import {openTreeDigestsV1,type TreeDigestsV1} from "../🏷️retention/🍂️staleness/🟦️.ts";
import {classifyRemoteCacheMissV1,REMOTE_CACHE_MISS_HEADER_V1,REMOTE_CACHE_MISS_REASONS_V1,type RemoteCacheMissReasonV1} from "../🪦️dropped-keys/🟦️.ts";
import {RemoteCacheStoreV1,REMOTE_CACHE_KINDS_V1,type RemoteCacheRetentionOptionsV1,type RemoteCacheKindV1,type RemoteCachePutModeV1,type RemoteCacheStoreEventV1} from "../💾️store/🟦️.ts";
import {isSlotIdV1,requireSlotShapeV1,SLOT_HEADER_V1,type DeclarationV1,type StalenessModeV1} from "../../🪢️slots/🟦️.ts";
import {readRemoteCacheEntryV1} from "../📂️entry/🟦️.ts";
import {inflateCasFileV1} from "../../🗄️cas/🗜️packed/🟦️.ts";
import {outdatedContractTextV1,outdatedContractV1,REMOTE_CACHE_CONTRACT_POLICY_V1} from "./📇️contract/🟦️.ts";
import {createRemoteCacheRefusalLogV1,type RemoteCacheRefusalKindV1} from "./🚨️refusals/🟦️.ts";
import {createRemoteCacheLoadProfileV1,type RemoteCacheLoadClassV1} from "./📈️load-profile/🟦️.ts";
import {createRemoteCacheAdmissionV1,REMOTE_CACHE_ADMISSION_POLICY_V1,type RemoteCacheAdmissionPolicyV1} from "./🚦️admission/🟦️.ts";
import {createRemoteCacheStallWatchV1,remoteCacheStallAnswerV1,REMOTE_CACHE_STALL_POLICY_V1,type RemoteCacheStallPolicyV1} from "./🩺️stall/🟦️.ts";
import {absentHashesV1,parseRemoteCacheLeaseRequestV1,parseRemoteCacheLeasesPathV1,REMOTE_CACHE_LEASE_POLICY_V1} from "./⏳️leases/🟦️.ts";
import {answerClaimRequestV1,CLAIM_POLICY_V1,createClaimTableV1,openClaimJournalV1,parseClaimPathV1,type ClaimSummaryV1,type ClaimTableV1} from "../🎟️claims/🟦️.ts";

import cacheStatusSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const NX_KIND=REMOTE_CACHE_KINDS_V1.nx;
const fleetStatusRequest=cacheStatusSchema.definitions.FleetStatusRequest.const;

/** 🔐️ Operator tokens: honoured from the machine itself only once the server runs with fleet identities, so they never cross the LAN. With neither token and no fleet the server is open (loopback only); a read token allows GET and HEAD, a write token allows everything. */
export type RemoteCacheTokensV1=Readonly<{read?:string|undefined;write?:string|undefined}>;

/** 🛰️ What the fleet identities of a server need: the group store whose `origins/` it trusts, the group, where it remembers pinned origin keys and which origin may sign as admin. The fleet may be several groups: `groups` and `peerStores` admit the origins of peer groups (they may read, never write; see the gate), `pinned` fixes origin keys from the topology. `networks` is the optional additional CIDR policy of the topology; without it the verified identity alone decides. */
export type RemoteCacheFleetOptionsV1=Readonly<{storeRoot:string;group:string;networks?:readonly string[]|undefined;groups?:readonly string[];peerStores?:Readonly<Record<string,string>>;pinned?:Readonly<Record<string,string>>;pinsPath?:string;adminOrigin?:string;registryTtlMilliseconds?:number;root?:string;inGroup?:"sealed"|"trusted-lan"}>;

/** 🧾️ The `fleet` part of `GET /status`: how many origins are usable, retired or in conflict and why requests were refused (counts by reason, never the identity of an attacker's key). */
export type RemoteCacheFleetStatusV1=Readonly<{origins:Readonly<Record<string,number>>;denied:Readonly<Record<string,number>>;signatures?:Readonly<{workers:number;batches:number;items:number;inline:number;largestBatch:number}>;transport?:Readonly<{crossGroup:"sealed";inGroup:"sealed"|"trusted-lan";sealedRoute:boolean}>}>;

/** 🧮️ Counts what one server did per keyspace; `stale` counts action results that were dropped on a read because their blobs had left the store; the `ac` row also counts every miss under the reason its `404` names, as `miss-<reason>` (the ledger of an older run holds misses without a reason, so their sum can be below `misses`). In `GET /status` the `counters` are cumulative over every run of the server (the persisted ledger plus this run, see `📈️counter-ledger`), `session` is this run alone. */
export type RemoteCacheCountersV1=Record<RemoteCacheKindV1,{hits:number;misses:number;puts:number;conflicts:number;rejected:number;stale:number}&Partial<Record<`miss-${RemoteCacheMissReasonV1}`|"rejected-outdated",number>>>;

/** 📏️ The CAS partition's free bytes and its hard reserve at the time of measurement. */
type RemoteCacheCasCapacityV1=Readonly<{sampledAtMs:number;freeBytes:number;reserveBytes:number}>;

/** 📊️ The JSON document `GET /status` answers. */
export type RemoteCacheServerStatusV1=Readonly<{version:1;casCapacity?:RemoteCacheCasCapacityV1;protocols:readonly ["bazel-http","nx-self-hosted"];entries:number;bytes:number;evicted?:Readonly<{entries:number;bytes:number}>;retained?:import("../🧾️ledger/🟦️.ts").RemoteCacheRetentionStatusV1;blobs?:Readonly<{referencedBytes:number|null;boundBytes:number|null;evictedBytes:number;heldSharedBytes?:number}>;reservedBytes:number;maximumBytes:number;maximumEntryBytes:number;readOnly:boolean;validation:RemoteCacheValidationV1;counters:RemoteCacheCountersV1;session?:RemoteCacheCountersV1;ledger?:Readonly<{sinceMs:number;restarts:number}>;startedAt:string;fleet?:RemoteCacheFleetStatusV1|null;divergences?:Readonly<{count:number;recent:readonly DivergenceV1[];since?:number;byClass?:Readonly<Record<string,number>>;current?:DivergenceWindowV1;lastHour?:DivergenceWindowV1;hourly?:readonly DivergenceHourV1[];advisory?:Readonly<Record<string,number>>;superseded?:Readonly<Record<string,number>>;evidence?:Readonly<{count:number;bytes:number;byClass:Readonly<Record<string,number>>}>}>;consumption?:ConsumptionV1;claims?:ClaimSummaryV1;peers?:FleetPeerCountersV1;retention?:ReturnType<RemoteCacheStoreV1["stalenessStatus"]>}>;

/** 📜️ One answered request, published after the response head is decided. */
export type RemoteCacheRequestEventV1=Readonly<{stage:"request";method:string;path:string;status:number;milliseconds:number}>;

/** 🔌️ Everything the web-standard handler needs. */
/** 🚪️ Why a write is refused before it starts: the seconds to wait and the bilingual text; the answer is a 503 that names itself (`x-semio-refusal: volume-healing`), so a client waits and asks again like it does for a held refusal. */
export type RemoteCacheWriteRefusalV1=Readonly<{retryAfterSeconds:number;text:string}>;

export type RemoteCacheHandlerOptionsV1=Readonly<{outputContract?:Readonly<{current:number}>;writeGate?:()=>RemoteCacheWriteRefusalV1|undefined;capacityDetail?:()=>string;casCapacity?:()=>RemoteCacheCasCapacityV1|undefined;onRefusal?:(kind:RemoteCacheRefusalKindV1,detail?:string)=>void;store:RemoteCacheStoreV1;tokens:RemoteCacheTokensV1;defaultInstance:string;instances?:readonly string[];readOnly?:boolean;validation?:RemoteCacheValidationV1;maximumActionResultBytes?:number;startedAt?:Date;keys?:()=>FleetKeyStateV1;claims?:ClaimTableV1;mirror?:(request:Request)=>Promise<Response|undefined>;peers?:FleetPeerReadThroughV1;gate?:FleetGateV1;provenance?:ProvenanceV1;fleetStatus?:()=>RemoteCacheFleetStatusV1;hostStore?:Pick<import("../../🗄️cas/🗃️store/🟦️.ts").CasStoreV1,"lease"|"releaseLease">;onRequest?:(event:RemoteCacheRequestEventV1)=>void;ledger?:CounterLedgerV1}>;

/** 💓️ The health answer: `ok`, or since when the keys could not be read from the store. */
export const remoteCacheHealthTextV1=(keys?:FleetKeyStateV1):string=>JSON.stringify(keys===undefined||keys.status==="ok"?{status:"ok"}:{status:keys.status,since:new Date(keys.since).toISOString(),reason:keys.reason})+"\n";
const RESERVED=new Set(["ac","cas","v1","healthz","status","evidence","claim","mirror"]),INSTANCE=/^[a-z0-9][a-z0-9._-]{0,63}$/u,DIGEST=/^[0-9a-f]{64}$/u,KEY=/^[a-z0-9_-]{1,128}$/u,TREE_BYTES=16*1048576,
 text=(status:number,message:string,headers:Record<string,string>={})=>new Response(message+"\n",{status,headers:{"content-type":"text/plain",...headers}}),
 digest=(value:string)=>createHash("sha256").update(value).digest(),
 row=()=>({hits:0,misses:0,puts:0,conflicts:0,rejected:0,stale:0}),
 resultRow=():RemoteCacheCountersV1["ac"]=>({...row(),...Object.fromEntries(REMOTE_CACHE_MISS_REASONS_V1.map(reason=>[`miss-${reason}`,0]))});

/** 🚰️ A request body read through its reader, because the runtime's stream iterator is not available for request bodies: `chunks` feeds the store and `drain` discards what is left, up to a bound, so a reply sent before the body was read is not lost to a connection reset. */
export type RemoteCacheBodyV1=Readonly<{chunks:AsyncGenerator<Uint8Array>;drain:(limit:number)=>Promise<void>}>;

/** 📡️ Wraps a request body stream. */
export function remoteCacheBodyV1(stream:ReadableStream<Uint8Array>|null):RemoteCacheBodyV1{
 if(!stream)return Object.freeze({chunks:(async function*(){})(),drain:async()=>{}});
 const reader=stream.getReader();let finished=false;
 async function* chunks():AsyncGenerator<Uint8Array>{for(;;){const {done,value}=await reader.read();if(done){finished=true;return;}yield value;}}
 const drain=async(limit:number):Promise<void>=>{
  let seen=0;
  try{while(!finished){const {done,value}=await reader.read();if(done){finished=true;return;}seen+=value.byteLength;if(seen>limit){await reader.cancel();return;}}}catch{}
 };
 return Object.freeze({chunks:chunks(),drain});
}

/** 🚿️ The content of an unpacking as a response body: one chunk per pull, so a slow client holds back the inflation; a cancelled request ends it. */
function remoteCacheStreamV1(chunks:AsyncGenerator<Uint8Array>):ReadableStream<Uint8Array>{
 return new ReadableStream<Uint8Array>({async pull(controller){const {done,value}=await chunks.next();if(done)controller.close();else controller.enqueue(value);},async cancel(){await chunks.return(undefined);}},{highWaterMark:0});
}

/** 🪪️ Compares two secrets in constant time. */
export function remoteCacheTokenMatchesV1(expected:string,presented:string):boolean{return timingSafeEqual(digest(expected),digest(presented));}

/** 🧭️ Resolves a request path to its namespace, keyspace and key, or `undefined` for every path outside the two protocols. */
export function parseRemoteCachePathV1(pathname:string,defaultInstance:string):Readonly<{namespace:string;kind:RemoteCacheKindV1;key:string}>|undefined{
 const segments=pathname.split("/").slice(1);let namespace=defaultInstance;
 if(segments.length>0&&!RESERVED.has(segments[0]!)){namespace=segments.shift()!;if(!INSTANCE.test(namespace))return undefined;}
 if((segments[0]==="ac"||segments[0]==="cas")&&segments.length===2)return DIGEST.test(segments[1]!)?{namespace,kind:segments[0],key:segments[1]!}:undefined;
 if(segments[0]==="v1"&&segments[1]==="cache"&&segments.length===3)return KEY.test(segments[2]!)?{namespace,kind:NX_KIND,key:segments[2]!}:undefined;
 return undefined;
}

/** 🔭️ Resolves `/<instance>/v1/slots/<slot>` (or `/v1/slots/<slot>`) to its namespace and slot id, or `undefined` for every other path. */
export function parseRemoteCacheSlotKeysPathV1(pathname:string,defaultInstance:string):Readonly<{namespace:string;slot:string}>|undefined{
 const segments=pathname.split("/").slice(1);let namespace=defaultInstance;
 if(segments.length===4&&!RESERVED.has(segments[0]!)){namespace=segments.shift()!;if(!INSTANCE.test(namespace))return undefined;}
 return segments.length===3&&segments[0]==="v1"&&segments[1]==="slots"&&/^[0-9a-f]{64}$/u.test(segments[2]!)?{namespace,slot:segments[2]!}:undefined;
}

/** 🪢️ Resolves `/<instance>/v1/slots` (or `/v1/slots`) to its namespace, or `undefined` for every other path. */
export function parseRemoteCacheSlotsPathV1(pathname:string,defaultInstance:string):string|undefined{
 const segments=pathname.split("/").slice(1);let namespace=defaultInstance;
 if(segments.length===3&&!RESERVED.has(segments[0]!)){namespace=segments.shift()!;if(!INSTANCE.test(namespace))return undefined;}
 return segments.length===2&&segments[0]==="v1"&&segments[1]==="slots"?namespace:undefined;
}

/** 🏗️ Builds the protocol handler as a pure web-standard function, so any HTTP host can serve it: Bazel's HTTP cache (`/ac/<sha256>`, `/cas/<sha256>`) and the Nx self-hosted cache API (`/v1/cache/<hash>`), each optionally under a `/<instance>` prefix. Blobs are verified against their digest; action results are validated (and, when complete, answered only while every blob they name is still stored); a read-only handler refuses every write. */
export function createRemoteCacheHandlerV1(options:RemoteCacheHandlerOptionsV1):(request:Request,peer?:string)=>Promise<Response>{
 const claims=options.claims??createClaimTableV1(),counters:RemoteCacheCountersV1={ac:resultRow(),cas:row(),nx:row()},validation=options.validation??"complete",readOnly=options.readOnly===true,limit=options.maximumActionResultBytes??4194304,
  startedAt=(options.startedAt??new Date()).toISOString(),gate=options.gate??createFleetGateV1({tokens:{read:options.tokens.read,write:options.tokens.write}});
 const publications=new Map<string,Promise<void>>();
 const refuseWrite=(closed:RemoteCacheWriteRefusalV1):Response=>{options.onRefusal?.("volume-healing");return text(503,closed.text,{[CACHE_VOLUME_HEALING_V1.header]:CACHE_VOLUME_HEALING_V1.value,"retry-after":String(closed.retryAfterSeconds)});};
 options.ledger?.bind(()=>({ac:counters.ac,cas:counters.cas,nx:counters.nx,...(options.peers===undefined?{}:{peers:options.peers.counters()})}));
 const cumulative=():Readonly<{counters:RemoteCacheCountersV1;peers?:FleetPeerCountersV1}>=>{
  if(options.ledger===undefined)return {counters,...(options.peers===undefined?{}:{peers:options.peers.counters()})};
  const total=options.ledger.total(),kind=(name:RemoteCacheKindV1)=>({...row(),...total[name]});
  return {counters:{ac:{...resultRow(),...total.ac},cas:kind("cas"),nx:kind(NX_KIND)},...(options.peers===undefined?{}:{peers:{...options.peers.counters(),...total.peers}})};
 };
 const writersOfKey=new Map<string,number>();
 const serializeResult=async<T>(namespace:string,key:string,operation:()=>Promise<T>):Promise<T>=>{
  const address=namespace+"/"+key,previous=publications.get(address);
  let release!:()=>void;
  const complete=new Promise<void>(done=>{release=done;});
  publications.set(address,complete);
  await previous;
  try{return await operation();}
  finally{release();if(publications.get(address)===complete)publications.delete(address);}
 };
 const bound=(access:FleetAccessV1|undefined,bytes:Uint8Array):boolean=>access===undefined||access.role==="static"||(access.content!=="-"&&fleetContentHashV1(bytes)===access.content);
 const authenticate=async(request:Request,url:URL,peer:string|undefined,write:boolean):Promise<Readonly<{denied:Response}>|Readonly<{access:FleetAccessV1|undefined}>>=>{
  const verdict=await gate.check({method:request.method,target:url.pathname+url.search,authorization:request.headers.get("authorization"),content:request.headers.get(FLEET_CONTENT_HEADER_V1),peer,sealed:isSealedRequestV1(request),roles:write?["cache-write"]:["cache-read","cache-write","admin"],tokens:write?["write"]:["read","write"],...(write?{refused:["read"]}:{})});
  return verdict.ok?{access:verdict.access}:{denied:gate.respond(verdict)};
 };
 const mode=(kind:RemoteCacheKindV1):RemoteCachePutModeV1=>kind==="ac"?"replace":kind==="cas"?"content":"keep";
 const blobs=(namespace:string)=>({has:(hash:string)=>options.store.has(namespace,"cas",hash),read:(hash:string)=>options.store.readBytes(namespace,"cas",hash,TREE_BYTES)});
 const throughPeers=async(request:Request,address:Readonly<{namespace:string;kind:RemoteCacheKindV1;key:string}>):Promise<Response|undefined>=>{
  if(options.peers===undefined||request.method!=="GET"||request.headers.get(FLEET_HOP_HEADER_V1)!==null)return undefined;
  const found=await options.peers.fetch(new URL(request.url).pathname).catch(()=>undefined);
  if(found===undefined)return undefined;
  const bytes=found.bytes,once=():AsyncIterable<Uint8Array>=>(async function*(){yield bytes;})();
  if(address.kind==="cas"){
   if(createHash("sha256").update(bytes).digest("hex")!==address.key)return undefined;
   await options.store.put(address.namespace,"cas",address.key,once(),{mode:"content",verify:true,declaredLength:bytes.byteLength}).catch(()=>undefined);
  }else if(address.kind===NX_KIND)await options.store.put(address.namespace,NX_KIND,address.key,once(),{mode:"keep",declaredLength:bytes.byteLength}).catch(()=>undefined);
  else if(validation!=="off"){try{parseRemoteCacheActionResultV1(bytes);}catch{return undefined;}}
  counters[address.kind].hits++;
  return new Response(bytes as BodyInit,{headers:{"content-type":"application/octet-stream","content-length":String(bytes.byteLength)}});
 };
 if(options.provenance!==undefined){const provenance=options.provenance,store=options.store;store.useOrigins({origin:(namespace,kind,key)=>provenance.of(namespace,kind,key)?.origin,forget:(namespace,kind,key)=>provenance.forget(namespace,kind,key)});void store.indexed().then(()=>provenance.retain((namespace,kind,key)=>store.contains(namespace,kind as RemoteCacheKindV1,key)),()=>undefined);}
 const readResult=async(namespace:string,key:string,method:string,request:Request):Promise<Response>=>{
  const counter=counters.ac;
  const missed=(blobGone:boolean):Response=>{
   const reason=classifyRemoteCacheMissV1({present:blobGone,blobGone,dropped:!blobGone&&options.store.recentlyDropped(namespace,"ac",key)});
   counter.misses++;counter[`miss-${reason}`]!++;if(blobGone)counter.stale++;return text(404,"Not found",{[REMOTE_CACHE_MISS_HEADER_V1]:reason});
  };
  if(validation!=="complete"){
   const entry=await options.store.read(namespace,"ac",key);
   if(!entry){const near=await throughPeers(request,{namespace,kind:"ac",key});if(near)return near;return missed(false);}
   const whole=method==="GET"?await readRemoteCacheEntryV1(entry.path,entry.size):null;
   if(whole===undefined)return missed(false);
   counter.hits++;return new Response(whole==="lazy"?runtimeFileV1(entry.path).body():whole,{headers:{"content-type":"application/octet-stream","content-length":String(entry.size)}});
  }
  const bytes=await options.store.readBytes(namespace,"ac",key,limit);
  if(bytes===undefined){const near=await throughPeers(request,{namespace,kind:"ac",key});if(near)return near;return missed(false);}
  try{
   const parsed=parseRemoteCacheActionResultV1(bytes);
   for(const value of[...parsed.references,...parsed.trees])if(!await options.store.has(namespace,"cas",value.hash))throw Error("blob left the store");
  }catch{
   await serializeResult(namespace,key,async()=>{
    const current=await options.store.readBytes(namespace,"ac",key,limit);
    if(current!==undefined&&Buffer.compare(current,bytes)===0)await options.store.remove(namespace,"ac",key);
   });
   return missed(true);
  }
  counter.hits++;return new Response((method==="GET"?bytes:null) as BodyInit|null,{headers:{"content-type":"application/octet-stream","content-length":String(bytes.byteLength)}});
 };
 const manifestOf=async(namespace:string,action:Uint8Array,names:readonly string[]):Promise<unknown>=>{
  try{
   const named=parseRemoteCacheStableResultV1(action,[]).named.find(row=>names.includes(row.path));if(named===undefined)return undefined;
   const bytes=await blobs(namespace).read(named.hash);if(bytes===undefined)return undefined;
   return JSON.parse(new TextDecoder().decode(bytes)) as unknown;
  }catch{return undefined;}
 };
 const declarationOf=(manifest:unknown):DeclarationV1|undefined=>{
  try{
   const value=(manifest as {retention?:unknown}|undefined)?.retention;if(value===undefined)return undefined;
   requireSlotShapeV1("Declaration",value,"declaration");return value as DeclarationV1;
  }catch{return undefined;}
 };
 const served=(namespace:string):boolean=>options.instances===undefined||options.instances.includes(namespace);
 const foreign=(namespace:string):Response=>text(421,`This cache stores only the instance ${options.instances!.join(", ")}, not ${namespace}: remove SEMIO_REMOTE_CACHE_INSTANCE from the profile of the machine. / Dieser Cache speichert nur die Instanz ${options.instances!.join(", ")}, nicht ${namespace}: SEMIO_REMOTE_CACHE_INSTANCE aus dem Profil der Maschine entfernen.`);
 const answer=async(request:Request,body:RemoteCacheBodyV1,peer:string|undefined):Promise<Response>=>{
  const url=new URL(request.url),method=request.method;
  if(options.mirror!==undefined&&url.pathname.startsWith("/mirror/")){const mirrored=await options.mirror(request);if(mirrored)return mirrored;}
  if(url.pathname==="/healthz")return method==="GET"||method==="HEAD"?new Response(method==="GET"?remoteCacheHealthTextV1(options.keys?.()):null,{headers:{"content-type":"application/json"}}):text(405,"Method not allowed",{allow:"GET, HEAD"});
  if(url.pathname===fleetStatusRequest.path){
   const guard=await authenticate(request,url,peer,false);if("denied" in guard)return guard.denied;
   const total=cumulative(),claimStatus=claims.summary(),retention=options.store.stalenessStatus();
   if(url.searchParams.get(fleetStatusRequest.parameter)===fleetStatusRequest.value){
    const status:Pick<RemoteCacheServerStatusV1,"version"|"counters"|"claims"|"retention">={version:1,counters:total.counters,claims:claimStatus,...retention===undefined?{}:{retention}};
    return Response.json(status);
   }
   const usage=options.store.usage(),capacity=options.casCapacity?.(),status:RemoteCacheServerStatusV1={version:1,...(capacity===undefined?{}:{casCapacity:capacity}),protocols:["bazel-http","nx-self-hosted"],entries:usage.entries,bytes:usage.bytes,evicted:{entries:usage.evictedEntries,bytes:usage.evictedBytes},...usage.retained===undefined?{}:{retained:usage.retained},blobs:usage.blobs,reservedBytes:usage.reservedBytes,maximumBytes:usage.maximumBytes,maximumEntryBytes:usage.maximumEntryBytes,readOnly,validation,counters:total.counters,...(options.ledger===undefined?{}:{session:counters,ledger:{sinceMs:options.ledger.sinceMs,restarts:options.ledger.restarts}}),startedAt,fleet:options.fleetStatus?.()??null,divergences:options.provenance?.summary()??{count:0,recent:[],since:0,byClass:{}},consumption:options.provenance?.consumption()??{since:0,total:0,pairs:{}},claims:claimStatus,...(total.peers===undefined?{}:{peers:total.peers}),...(retention===undefined?{}:{retention})};
   return Response.json(status);
  }
  if(url.pathname==="/evidence"||url.pathname.startsWith("/evidence/")){
   const guard=await authenticate(request,url,peer,false);if("denied" in guard)return guard.denied;
   if(method!=="GET")return text(405,"Method not allowed",{allow:"GET"});
   if(options.provenance===undefined)return text(404,"No evidence kept");
   if(url.pathname==="/evidence")return Response.json({version:1,evidence:options.provenance.evidence.list()});
   const [,,id,name]=url.pathname.split("/"),bytes=id===undefined||name===undefined?undefined:await options.provenance.evidence.read(id,name);
   return bytes===undefined?text(404,"No such evidence"):new Response(bytes,{headers:{"content-type":"application/octet-stream"}});
  }
  const claimAddress=parseClaimPathV1(url.pathname,options.defaultInstance);
  let claimAccess:FleetAccessV1|undefined;
  if(claimAddress!==undefined){const guard=await authenticate(request,url,peer,claimAddress.action!=="await");if("denied" in guard)return guard.denied;claimAccess=guard.access;}
  const claimed=await answerClaimRequestV1({request,url,table:claims,defaultInstance:options.defaultInstance,authorize:()=>undefined,...(claimAccess===undefined||claimAccess.role==="static"?{}:{scope:claimAccess.origin}),readOnly,has:(namespace,kind,key)=>options.store.has(namespace,kind,key),readBody:async limit=>{const parts:Uint8Array[]=[];let size=0;try{for await(const chunk of body.chunks){size+=chunk.byteLength;if(size>limit)return undefined;parts.push(chunk);}}catch{return undefined;}const bytes=new Uint8Array(size);let offset=0;for(const part of parts){bytes.set(part,offset);offset+=part.byteLength;}return bound(claimAccess,bytes)?bytes:undefined;}});
  if(claimed)return claimed;
  const slotKeys=method==="GET"?parseRemoteCacheSlotKeysPathV1(url.pathname,options.defaultInstance):undefined;
  if(slotKeys!==undefined){
   const guard=await authenticate(request,url,peer,false);if("denied" in guard)return guard.denied;
   if(!served(slotKeys.namespace))return foreign(slotKeys.namespace);
   return Response.json({slot:slotKeys.slot,keys:options.store.keysOfSlot(slotKeys.namespace,slotKeys.slot)});
  }
  const slots=parseRemoteCacheSlotsPathV1(url.pathname,options.defaultInstance);
  if(slots!==undefined){
   if(method!=="POST")return text(405,"Method not allowed",{allow:"POST"});
   const guard=await authenticate(request,url,peer,true);if("denied" in guard)return guard.denied;
   if(readOnly)return text(403,"Forbidden: this cache is read-only");
   if(!served(slots))return foreign(slots);
   const parts:Uint8Array[]=[];let size=0;
   try{for await(const chunk of body.chunks){size+=chunk.byteLength;if(size>1048576)return text(413,"Claim exceeds the maximum size");parts.push(chunk);}}catch{return text(499,"Client closed request");}
   if(!bound(guard.access,Buffer.concat(parts)))return text(400,"Content hash required and must match");
   let claim:{entries:{kind:Exclude<RemoteCacheKindV1,"cas">;key:string;slot:string}[]};
   try{claim=JSON.parse(new TextDecoder().decode(Buffer.concat(parts)));requireSlotShapeV1("Claim",claim,"claim");}catch(error){return text(400,`Invalid claim: ${(error as Error).message}`);}
   let claimed=0,missing=0;
   for(const entry of claim.entries){
    let outcome;try{outcome=await options.store.claim(slots,entry.kind,entry.key,entry.slot);}catch{outcome="missing" as const;}
    if(outcome==="claimed")claimed++;else missing++;
   }
   return Response.json({claimed,missing});
  }
  const leases=parseRemoteCacheLeasesPathV1(url.pathname,options.defaultInstance);
  if(leases!==undefined){
   if(method!=="POST")return text(405,"Method not allowed",{allow:"POST"});
   const guard=await authenticate(request,url,peer,true);if("denied" in guard)return guard.denied;
   if(readOnly)return text(403,"Forbidden: this cache is read-only");
   if(!served(leases))return foreign(leases);
   const closed=options.writeGate?.();if(closed!==undefined)return refuseWrite(closed);
   const parts:Uint8Array[]=[];let size=0;
   try{for await(const chunk of body.chunks){size+=chunk.byteLength;if(size>REMOTE_CACHE_LEASE_POLICY_V1.maximumBytes)return text(413,"Lease request exceeds the maximum size");parts.push(chunk);}}catch{return text(499,"Client closed request");}
   const bytes=Buffer.concat(parts);if(!bound(guard.access,bytes))return text(400,"Content hash required and must match");
   const asked=parseRemoteCacheLeaseRequestV1(bytes),lease=asked===undefined?undefined:parseCasLeaseHeaderV1(asked.lease);if(asked===undefined||lease===undefined)return text(400,"Invalid lease request");
   if(asked.end){await options.hostStore?.releaseLease(asked.hashes,lease.action).catch(()=>undefined);return Response.json({version:1,missing:[]});}
   try{await options.hostStore?.lease(asked.hashes,undefined,lease.action);}catch{return text(503,"The lease could not be taken",{"retry-after":"1"});}
   const missing=await absentHashesV1(asked.hashes,async hash=>{const present=await options.store.read(leases,"cas",hash)!==undefined;if(present)counters.cas.hits++;else counters.cas.misses++;return present;});
   return Response.json({version:1,missing});
  }
  const address=parseRemoteCachePathV1(url.pathname,options.defaultInstance);
  if(!address)return text(404,"Not found");
  if(method==="GET"||method==="HEAD"){
   const guard=await authenticate(request,url,peer,false);if("denied" in guard)return guard.denied;
   if(address.kind==="ac"){const answered=await readResult(address.namespace,address.key,method,request);if(method==="GET"&&answered.status===200)options.provenance?.consume(address.namespace,"ac",address.key,guard.access===undefined?"anonymous":guard.access.role==="static"?"static":guard.access.origin);return answered;}
   const lease=address.kind==="cas"?parseCasLeaseHeaderV1(request.headers.get(CAS_LEASE_HEADER_V1)):undefined;
   if(lease!==undefined&&method==="HEAD"){const closed=options.writeGate?.();if(closed!==undefined)return refuseWrite(closed);try{await options.hostStore?.lease([address.key],undefined,lease.action);}catch{return text(503,"The lease could not be taken",{"retry-after":"1"});}}
   const entry=await options.store.read(address.namespace,address.kind,address.key),counter=counters[address.kind];
   if(!entry){const near=await throughPeers(request,address);if(near)return near;counter.misses++;return text(404,"Not found");}
   const whole=method==="GET"?await readRemoteCacheEntryV1(entry.path,entry.size,entry.packed):null;
   if(whole===undefined){counter.misses++;return text(404,"Not found");}
   if(method==="GET"&&address.kind===NX_KIND)options.provenance?.consume(address.namespace,NX_KIND,address.key,guard.access===undefined?"anonymous":guard.access.role==="static"?"static":guard.access.origin);
   counter.hits++;const headers={"content-type":"application/octet-stream","content-length":String(entry.size)};
   return new Response(whole!=="lazy"?whole:entry.packed===true?remoteCacheStreamV1(inflateCasFileV1(entry.path)):runtimeFileV1(entry.path).body(),{headers});
  }
  if(method==="DELETE"&&address.kind==="cas"&&parseCasLeaseHeaderV1(request.headers.get(CAS_LEASE_HEADER_V1))!==undefined){
   const guard=await authenticate(request,url,peer,true);if("denied" in guard)return guard.denied;
   if(readOnly)return text(403,"Forbidden: this cache is read-only");
   const closed=options.writeGate?.();if(closed!==undefined)return refuseWrite(closed);
   await options.hostStore?.releaseLease([address.key],parseCasLeaseHeaderV1(request.headers.get(CAS_LEASE_HEADER_V1))!.action).catch(()=>undefined);return text(200,"Released");
  }
  if(method!=="PUT")return text(405,"Method not allowed",{allow:address.kind==="cas"?"GET, HEAD, PUT, DELETE":"GET, HEAD, PUT"});
  const guard=await authenticate(request,url,peer,true);if("denied" in guard)return guard.denied;
  if(!served(address.namespace))return foreign(address.namespace);
  const access=guard.access,signed=access!==undefined&&access.role!=="static";
  if(signed&&access!.content==="-")return text(400,"A signed write must carry the hash of its body");
  if(signed&&address.kind==="cas"&&access!.content!==address.key)return text(400,"The signed content hash of a blob is its digest");
  if(readOnly)return text(403,"Forbidden: this cache is read-only");
  const closed=options.writeGate?.();if(closed!==undefined)return refuseWrite(closed);
  const counter=counters[address.kind],length=request.headers.get("content-length"),slotHeader=request.headers.get(SLOT_HEADER_V1);
  if(slotHeader!==null&&!isSlotIdV1(slotHeader))return text(400,"Invalid slot id");
  if(address.kind===NX_KIND&&length===null)return text(411,"Content-Length required");
  const declared=length===null?undefined:Number(length);
  if(declared!==undefined&&!Number.isSafeInteger(declared))return text(400,"Content-Length invalid");
  let source:AsyncIterable<Uint8Array>=body.chunks,known=declared,action:Uint8Array|undefined;
  if(address.kind==="ac"&&validation!=="off"){
   if(declared!==undefined&&declared>limit){counter.rejected++;return text(413,"Action result exceeds the maximum size");}
   const parts:Uint8Array[]=[];let size=0;
   try{for await(const chunk of body.chunks){size+=chunk.byteLength;if(size>limit){counter.rejected++;return text(413,"Action result exceeds the maximum size");}parts.push(chunk);}}catch{return text(499,"Client closed request");}
   if(declared!==undefined&&size!==declared){counter.rejected++;return text(400,"Content-Length mismatch");}
   const bytes=new Uint8Array(size);let offset=0;for(const part of parts){bytes.set(part,offset);offset+=part.byteLength;}
   if(!bound(access,bytes)){counter.rejected++;return text(400,"Content hash required and must match");}
   const verdict=await validateRemoteCacheActionResultV1(bytes,validation,blobs(address.namespace));
   if(!verdict.valid){counter.rejected++;return text(400,`Invalid action result: ${verdict.reason}`);}
   action=bytes;source=(async function*(){yield bytes;})();known=size;
  }
  let nxHash:ReturnType<typeof createHash>|undefined;
  if(address.kind===NX_KIND&&signed&&access!.content!=="-"){const hash=nxHash=createHash("sha256"),chunks=body.chunks;source=(async function*(){for await(const chunk of chunks){hash.update(chunk);yield chunk;}})();}
  const commit=async()=>{
   let fingerprint:string|undefined,unitShaped=false,prior:ReturnType<ProvenanceV1["of"]>,declaration:DeclarationV1|undefined;
   const staleness=options.store.stalenessPolicy,contract=options.outputContract,manifest=action===undefined||staleness===undefined&&contract===undefined?undefined:await manifestOf(address.namespace,action,[...new Set([...staleness?.manifestNames??[],...contract===undefined?[]:REMOTE_CACHE_CONTRACT_POLICY_V1.manifestNames])]);
   if(contract!==undefined){
    const version=outdatedContractV1(manifest,contract.current);
    if(version!==undefined){
     counter.rejected++;counter["rejected-outdated"]=(counter["rejected-outdated"]??0)+1;
     options.onRefusal?.("outdated",`${access?.origin??"unknown"}: ${version} < ${contract.current}`);
     return text(422,outdatedContractTextV1(version,contract.current));
    }
   }
   if(action!==undefined&&staleness!==undefined){
    declaration=declarationOf(manifest);
    const stale=declaration===undefined?undefined:await options.store.staleOnArrival(declaration);
    if(stale!==undefined){counter.rejected++;return text(422,`stale-on-arrival: ${stale.reason} ${stale.detail}`);}
   }
   if(action!==undefined&&signed&&options.provenance!==undefined){
    const parsed=parseRemoteCacheStableResultV1(action,PROVENANCE_VOLATILE_OUTPUTS_V1);fingerprint=provenanceFingerprintV1([...parsed.stable,...parsed.trees].map(row=>row.hash));unitShaped=parsed.manifest;
    const held=await options.store.readBytes(address.namespace,"ac",address.key,limit),before=options.provenance.of(address.namespace,"ac",address.key),expect=request.headers.get("x-semio-expect");
    if(expect!==null&&held!==undefined&&expect!==createHash("sha256").update(held).digest("hex")){counter.conflicts++;return text(409,"Conflict: the head moved since it was read");}
    let old:ReturnType<typeof parseRemoteCacheStableResultV1>|undefined,superseding=false;
    if(held!==undefined)try{old=parseRemoteCacheStableResultV1(held,PROVENANCE_VOLATILE_OUTPUTS_V1);}catch{}
    const sort=provenanceClassV1([...parsed.paths,...(old?.paths??[])],parsed.manifest||old?.manifest===true);
    if(held!==undefined&&expect===null&&before?.origin!==access!.origin){
     if(sort.advisory)options.provenance.advised(sort.sort);
     else{
      const kept=old===undefined?before?.fingerprint:provenanceFingerprintV1([...old.stable,...old.trees].map(row=>row.hash));
      if(kept!==undefined&&kept!==fingerprint){
       const refusedRows=parsed.named,keptRows=old?.named??[],differing=provenanceDifferingV1(keptRows,refusedRows),reader=blobs(address.namespace);
       if(await provenanceStreamsEquivalentV1(differing,keptRows,refusedRows,hash=>reader.read(hash))){options.provenance.advised("stream-rendering");return text(200,"Stored");}
       superseding=PROVENANCE_SUPERSEDING_CLASSES_V1.includes(sort.sort);
       if(!superseding)options.provenance.diverged({namespace:address.namespace,kind:"ac",key:address.key,keptOrigin:before?.origin??"unknown",keptSha256:kept,refusedOrigin:access!.origin,refusedSha256:fingerprint,sort:sort.sort,differing});
       else options.provenance.superseded(sort.sort);
       void options.provenance.evidence.keep({outcome:superseding?"superseded":"refused",sort:sort.sort,namespace:address.namespace,key:address.key,keptOrigin:before?.origin??"unknown",refusedOrigin:access!.origin,differing,kept:held,refused:action,keptRows,refusedRows,blob:hash=>reader.read(hash)});
       if(!superseding){counter.conflicts++;return text(409,"Conflict: another origin stored a different result for this key");}
      }
     }
    }
    prior=sort.advisory||superseding?undefined:before;
   }
   const leased=address.kind==="cas"?parseCasLeaseHeaderV1(request.headers.get(CAS_LEASE_HEADER_V1)):undefined;
   if(leased!==undefined){try{await options.hostStore?.lease([address.key],undefined,leased.action);}catch{return text(503,"The lease could not be taken",{"retry-after":"1"});}}
   const outcome=await options.store.put(address.namespace,address.kind,address.key,source,{mode:mode(address.kind),verify:address.kind==="cas",declaredLength:known,...(address.kind==="cas"&&parseCasLeaseHeaderV1(request.headers.get(CAS_LEASE_HEADER_V1))!==undefined?{transient:true}:{}),...(slotHeader!==null&&address.kind!=="cas"?{slot:{slot:slotHeader,...(declaration===undefined?{}:{declaration})}}:{})});
   if(nxHash!==undefined&&(outcome==="created"||outcome==="replaced")&&nxHash.digest("hex")!==access!.content){await options.store.remove(address.namespace,NX_KIND,address.key);counter.rejected++;return text(400,"Content hash mismatch");}
   if(signed&&options.provenance!==undefined&&(outcome==="created"||outcome==="replaced")&&(prior===undefined||prior.origin===access!.origin||outcome==="created")&&options.store.contains(address.namespace,address.kind,address.key))options.provenance.record(address.namespace,address.kind,address.key,access!.origin,fingerprint,unitShaped);
   switch(outcome){
    case "created":case "replaced":counter.puts++;if(address.kind!=="cas")claims.stored(address.namespace,address.kind,address.key);return text(200,"Stored");
    case "exists":if(address.kind===NX_KIND){counter.conflicts++;return text(409,"Conflict: cannot overwrite an existing cache entry");}if(address.kind!=="cas")claims.stored(address.namespace,address.kind,address.key);return text(200,"Stored");
    case "digest-mismatch":counter.rejected++;return text(400,"Digest mismatch");
    case "length-mismatch":counter.rejected++;return text(400,"Content-Length mismatch");
    case "too-large":{
     counter.rejected++;
     const length=known===undefined?"length undeclared":`declared ${known} bytes`;
     const bound=address.kind==="cas"?options.store.blobBoundBytes:null;
     return text(413,`Entry exceeds the maximum entry size: ${length}, entry limit ${options.store.maximumEntryBytes} bytes${bound===null?"":`, CAS bound ${bound} bytes`}`);
    }
    case "capacity":{counter.rejected++;const detail=options.capacityDetail?.();options.onRefusal?.("capacity",detail);return text(507,"Insufficient storage"+(detail===undefined?"":": "+detail),{"retry-after":"5"});}
    case "unavailable":counter.rejected++;return text(503,"Cache write temporarily unavailable",{"retry-after":"5"});
    case "aborted":return text(499,"Client closed request");
   }
  };
  if(address.kind!=="ac")return commit();
  const slot=address.namespace+"/"+address.key,queued=writersOfKey.get(slot)??0;
  if(queued>=REMOTE_CACHE_ADMISSION_POLICY_V1.keyQueue){counter.rejected++;return text(503,"Cache write temporarily unavailable: other writes of this key are waiting",{"retry-after":"5"});}
  writersOfKey.set(slot,queued+1);
  try{return await serializeResult(address.namespace,address.key,commit);}
  finally{const left=(writersOfKey.get(slot)??1)-1;if(left<=0)writersOfKey.delete(slot);else writersOfKey.set(slot,left);}
 };
 return async(request,peer)=>{
  if(!gate.network(peer))return text(403,"Forbidden");
  const started=performance.now(),body=remoteCacheBodyV1(request.body),response=await answer(request,body,peer);
  await body.drain(options.store.maximumEntryBytes);
  options.onRequest?.({stage:"request",method:request.method,path:new URL(request.url).pathname,status:response.status,milliseconds:Math.round(performance.now()-started)});
  return response;
 };
}

/** 🔒️ The certificate chain and private key of an optional TLS listener, as file paths. */
export type RemoteCacheTlsV1=Readonly<{certificate:string;key:string}>;

/** ⚙️ Authors one running server: where to listen, what to store, who may use it and what it checks; `indexBytes` bounds the memory of the index of its store (default: the share of the soft memory bound of the host), and a `successor` of a hand-over listens at once and reads its index behind, like every server with `startupScan: "background"`. Only a dedicated cache server sets `cacheHost` and so declares the `cache-host` role of its `hostStore`; the loopback endpoint of the per-host service leaves the role of the machine as it is. */
export type RemoteCacheServerOptionsV1=Readonly<{outputContract?:Readonly<{current:number}>;afterMaintenance?:()=>void;signatureWorkers?:number;writeGate?:()=>RemoteCacheWriteRefusalV1|undefined;report?:(line:string)=>void;blobSharePercent?:number;blobRoom?:RemoteCacheBlobRoomV1;retention?:RemoteCacheRetentionOptionsV1;graph?:Readonly<{sharePercent:number;supersedeGraceSeconds:number}>;fileBudget?:number;maximumConcurrentRequests?:number;admission?:Readonly<Partial<RemoteCacheAdmissionPolicyV1>>;stall?:Readonly<Partial<RemoteCacheStallPolicyV1>>;bufferBytes?:number;indexBytes?:number;pressure?:()=>RemoteCacheMemoryLevelV1;reusePort?:boolean;successor?:boolean;startupScan?:"await"|"background";sliceMilliseconds?:number;closeMilliseconds?:number;stopGraceMilliseconds?:number;onActivity?:(active:number)=>void;fleet?:RemoteCacheFleetOptionsV1;peers?:FleetPeerReadThroughV1;allowWildcard?:boolean;mirror?:Readonly<{directory:string;maximumBytes?:number}>;hostStore?:import("../../🗄️cas/🗃️store/🟦️.ts").CasStoreV1;cacheHost?:boolean;relieveVolume?:CasGuardPortsV1["relieve"];directory:string;host:string;additionalHosts?:readonly string[];port:number;maximumBytes:number;maximumEntryBytes:number;maximumAgeDays:number;defaultInstance:string;instances?:readonly string[];tokens:RemoteCacheTokensV1;readOnly?:boolean;tls?:RemoteCacheTlsV1|undefined;validation?:RemoteCacheValidationV1;maximumActionResultBytes?:number;maintenanceSeconds?:number;graceMilliseconds?:number;staleness?:Readonly<{mode:StalenessModeV1;workspace:string;recheckSeconds:number;manifestNames:readonly string[];examples:number;toolchains?:()=>ReadonlySet<string>|undefined}>;claimed?:(namespace:string,kind:RemoteCacheKindV1,key:string)=>boolean;signal?:AbortSignal;onEvent?:(event:RemoteCacheStoreEventV1|RemoteCacheRequestEventV1|Readonly<{stage:"listening";url:string}>|Readonly<{stage:"stopped"}>)=>void}>;

/** 🛰️ A started server: its address, a live status and an orderly stop. */
export interface RemoteCacheServerV1{readonly url:string;readonly port:number;readonly store:RemoteCacheStoreV1;readonly claims:ClaimTableV1;readonly stopped:Promise<void>;noncesHeld():number;stop():Promise<void>}

/** 🚧️ Raised when another living server already owns the store directory. */
export class RemoteCacheDirectoryBusyV1 extends Error{readonly directory:string; constructor(directory:string){super(`Another remote cache server uses ${directory}`);this.directory=directory;}}

const LOOPBACK=new Set(["127.0.0.1","localhost","::1","[::1]"]),WILDCARD=new Set(["0.0.0.0","::","[::]"]);


/** 📐️ The bytes of blobs the entries of the store may reference: `sharePercent` of the host store's cap in force (the declared cap, bounded by the partition and by the room the host can still give, re-read from the host on every call, so the bound moves with the cap), which leaves the rest to transient offload inputs and local unit outputs. `undefined` when no share is declared. */
/** 🪟️ What the blob bound leaves to the rest of the host store (`blobRoom` of the server policy): `headroomPercent` of the cap stays free for uploads in flight and the objects the sweep has not taken yet, `floorPercent` of the cap is the least the bound ever allows (the cache keeps working when the unit caches fill the cap), and a census of the store older than `censusMaximumSeconds` is not believed. */
export type RemoteCacheBlobRoomV1=Readonly<{headroomPercent:number;floorPercent:number;censusMaximumSeconds:number}>;

/** 📐️ The bytes the blobs of the entries may use (each once): `sharePercent` of the cap in force of the host store, and never more than the cap minus what the store holds for others (the objects the unit caches hold, the pins of other holders, leased and linked ones: nothing the remote cache evicts frees them; the pins of the cache server itself are what this bound limits and are left out, see `remoteCacheBoundV1`) minus the headroom, never less than the floor (what nobody references and what expired needs no headroom: a sweep takes it at once, and most of it is what this bound itself let go, so counting it lowered the bound with every release); the cap in force already follows the free space of the partition, so near the hard reserve the bound shrinks with it and the store keeps room for the next unit of the fleet instead of refusing it with a 507 (the share alone left 56 GiB of held objects and a 34 GiB bound in a 84 GiB cap, so every upload was refused until a collection by chance).
 * @see ../📐️blob-bound/🧪️tests/🟦️.ts */
export async function remoteCacheBlobBoundV1(host:Pick<CasStoreV1,"root"|"policy">,sharePercent:number|undefined,measure:(root:string)=>ReturnType<typeof measureCasPartitionV1>=measureCasPartitionV1,room?:RemoteCacheBlobRoomV1,need?:number,upload?:RemoteCacheUploadDemandV1):Promise<number|undefined>{
 if(sharePercent===undefined)return undefined;
 const partition=measure(host.root),hint=await readCasUsageHintV1(host.root).catch(()=>undefined),capBytes=partition===undefined?host.policy.capBytes:casEffectiveCapBytesV1(host.policy,partition,hint?.bytes),census=room===undefined?undefined:await readCasCensusV1(host.root).catch(()=>undefined);
 const fresh=room===undefined||census===undefined||Date.now()-census.atMs>room.censusMaximumSeconds*1000?undefined:census;
 const pressureBytes=remoteCachePressureBytesV1({capBytes,...upload===undefined?{}:{upload},...hint===undefined?{}:{usedBytes:hint.bytes},...partition===undefined?{}:{freeBytes:partition.freeBytes,reserveBytes:casReserveBytesV1(host.policy,partition)}});
 return remoteCacheBoundV1({capBytes,sharePercent,needBytes:need??0,...pressureBytes>0?{pressureBytes}:{},...room===undefined||fresh===undefined?{}:{room,census:{pinnedBytes:fresh.classes.pinned.bytes,ownPinnedBytes:fresh.holders.filter(row=>row.kind==="pin"&&remoteCacheOwnHolderV1(row.holder)).reduce((sum,row)=>sum+row.bytes,0),heldBytes:fresh.classes.held.bytes,leasedBytes:fresh.classes.leased.bytes,linkedBytes:fresh.classes.linked.bytes,transientBytes:fresh.classes.young.bytes}}});
}

const readCasCapacityV1=(host:Pick<CasStoreV1,"root"|"policy">):RemoteCacheCasCapacityV1|undefined=>{
 const partition=measureCasPartitionV1(host.root);
 if(partition===undefined)return undefined;
 return {
  sampledAtMs:Date.now(),
  freeBytes:partition.freeBytes,
  reserveBytes:casReserveBytesV1(host.policy,partition),
 };
};

/** 🧾️ Names the bound behind a 507 in one line, English and German: the bytes the host store holds, the cap in force for its role and the free room of its partition, and the three largest holders of the census the last complete scan of the store left (read at most once a minute, so a refusal never waits for a scan). */
export function remoteCacheCapacityDetailV1(host:Pick<CasStoreV1,"root"|"policy">):()=>string{
 let holders="",used:number|undefined,measuredAt=0,running=false;
 const measure=():void=>{
  const at=Date.now();if(running||at-measuredAt<60000)return;running=true;
  void Promise.all([readCasCensusV1(host.root),readCasUsageHintV1(host.root)]).then(([census,hint])=>{
   used=census?.bytes??hint?.bytes;holders=[...census?.holders??[],...census?[{kind:"inputs",label:"transient-inputs",bytes:census.classes.leased.bytes}]:[]].sort((left,right)=>right.bytes-left.bytes).slice(0,3).map(row=>`${row.kind} ${row.label} ${Math.round(row.bytes/1073741824*100)/100} GiB`).join("; ");measuredAt=Date.now();
  }).catch(()=>undefined).finally(()=>{running=false;});
 };
 return ()=>{
  measure();
  const partition=measureCasPartitionV1(host.root),hint=used,gib=(bytes:number|undefined):number=>bytes===undefined?0:Math.round(bytes/1073741824*100)/100;
  const keep=partition===undefined?0:casKeepFreeBytesV1(host.policy,partition),refusal=partition===undefined?host.policy.capBytes:casRefusalCapBytesV1(host.policy,partition,hint),kept=keep?{keepGib:gib(keep),refusalGib:gib(refusal)}:undefined;
  const values={usedGib:gib(hint),capGib:gib(partition===undefined?host.policy.capBytes:casEffectiveCapBytesV1(host.policy,partition,hint)),role:partition?.role??host.policy.sizing.defaultRole,freeGib:gib(partition?.freeBytes),reserveGib:gib(partition===undefined?undefined:casReserveBytesV1(host.policy,partition)),holders:holders===""?"being measured":holders};
  const line=(language:"en"|"de"):string=>casTextV1("capRefusedDetail",language,values)+(kept?" "+casTextV1("statusKeepFree",language,kept):"");
  return line("en")+" / "+line("de");
 };
}

/** 🫴️ The empty file a running server keeps open in its directory. */
export const REMOTE_CACHE_HOLDER_FILE_V1=".server.open";

/** 🫴️ Opens the holder file of a server directory and keeps it open until the answer is called: the server writes and closes everything else, so between two writes nobody could see that the directory is in use. Every guard that asks for open files (`partitionUseV1`, the disk emergency of the mesh) sees the server by it. The file stays, empty; the operating system closes it when the process ends in any way.
 * @see ./🧪️tests/🫴️holder/🟦️.ts */
export function holdRemoteCacheDirectoryV1(root:string):()=>void{let file:number|undefined=openSync(join(root,REMOTE_CACHE_HOLDER_FILE_V1),"a",0o600);return()=>{if(file!==undefined){const open=file;file=undefined;closeSync(open);}};}

/** 🚀️ Opens the store and serves the handler through the runtime interface, over TLS when a certificate is given; refuses to listen beyond loopback without a token, refuses a directory another server owns, keeps the store in step with outside collectors, and stops when `signal` aborts. */
export async function startRemoteCacheServerV1(options:RemoteCacheServerOptionsV1):Promise<RemoteCacheServerV1>{
 const registry=options.fleet===undefined?undefined:createFleetRegistryV1({storeRoot:options.fleet.storeRoot,group:options.fleet.group,...(options.fleet.groups===undefined?{}:{groups:options.fleet.groups}),...(options.fleet.peerStores===undefined?{}:{peerStores:options.fleet.peerStores}),...(options.fleet.pinned===undefined?{}:{pinned:options.fleet.pinned}),...(options.fleet.registryTtlMilliseconds===undefined?{}:{ttlMilliseconds:options.fleet.registryTtlMilliseconds}),pinsPath:options.fleet.pinsPath??join(options.directory,"fleet","pins.json")});
 const signatures=registry===undefined||options.fleet===undefined?undefined:createFleetSignaturePoolV1(options.signatureWorkers===undefined?{}:{workers:options.signatureWorkers});
 const verifier=registry===undefined||options.fleet===undefined?undefined:createFleetVerifierV1({registry,audience:"cache",...signatures===undefined?{}:{signatures},adminOrigin:options.fleet.adminOrigin??`${options.fleet.group}-server`});
 const gate=createFleetGateV1({verifier,networks:options.fleet?.networks,home:options.fleet?.group,...(options.fleet?.inGroup===undefined?{}:{inGroup:options.fleet.inGroup}),tokens:{read:options.tokens.read,write:options.tokens.write}});
 const hosts=[...new Set([options.host,...(options.additionalHosts??[])])];
 if(hosts.some(host=>!LOOPBACK.has(host))&&gate.open)throw Error("A token is required to listen beyond loopback (or fleet identities)");
 if(hosts.some(host=>WILDCARD.has(host))&&options.fleet!==undefined&&options.allowWildcard!==true)throw Error("Listen on the fleet interface, not on a wildcard address");
 if(!INSTANCE.test(options.defaultInstance)||RESERVED.has(options.defaultInstance))throw Error("Valid default instance required");
 if(options.tls){for(const path of[options.tls.certificate,options.tls.key])if(!(await stat(path).catch(()=>undefined))?.isFile())throw refuseBuildV1("invalid","remote-cache.tls-file-required",{path:String(path)});}
 const root=join(options.directory,"v1");await mkdir(root,{recursive:true});
 let owner=await acquireRemoteCacheLockV1(root,REMOTE_CACHE_SERVER_LOCK_V1),closed=false;
 if(owner.held&&options.successor!==true)throw new RemoteCacheDirectoryBusyV1(options.directory);
 let letGo:()=>void;try{letGo=holdRemoteCacheDirectoryV1(root);}catch(error){if(!owner.held)await owner.release();throw error;}
 const release=async():Promise<void>=>{letGo();if(!owner.held)await owner.release();};
 const listeners:Awaited<ReturnType<typeof runtimeServeV1>>[]=[];
 let store:RemoteCacheStoreV1|undefined,adoptTimer:ReturnType<typeof setInterval>|undefined,stallTimer:ReturnType<typeof setInterval>|undefined,timer:ReturnType<typeof setInterval>|undefined,enforceTimer:ReturnType<typeof setInterval>|undefined,beatTimer:ReturnType<typeof setInterval>|undefined;
 const tree:TreeDigestsV1|undefined=options.staleness===undefined||options.staleness.mode==="off"?undefined:await openTreeDigestsV1(options.staleness.workspace,join(root,".retention","digests.jsonl"));
 const table=createClaimTableV1({journal:openClaimJournalV1(join(root,CLAIM_POLICY_V1.journalFile))});
 const provenance=await openProvenanceV1(options.directory);
 const ledger=openCounterLedgerV1({path:join(root,"counters.json"),name:"remote-cache"});
 await registry?.refresh(true);
 const originPrivate=options.fleet?.root===undefined?undefined:readFleetOriginPrivateV1(options.fleet.root),exchangeKey=originPrivate===undefined?undefined:exchangePrivateKeyV1(originPrivate);
 const fleetStatus=():RemoteCacheFleetStatusV1=>{const origins:Record<string,number>={};for(const row of Object.values(registry?.origins()??{}))origins[row.status]=(origins[row.status]??0)+1;return {origins,denied:verifier?.denied()??{},...signatures===undefined?{}:{signatures:signatures.stats()},transport:{crossGroup:"sealed",inGroup:options.fleet?.inGroup??"trusted-lan",sealedRoute:exchangeKey!==undefined}};};
 try{
  store=await RemoteCacheStoreV1.open({...options.afterMaintenance===undefined?{}:{afterCollection:options.afterMaintenance},directory:options.directory,...options.fileBudget===undefined?{}:{fileBudget:options.fileBudget},...options.startupScan===undefined?{}:{startupScan:options.startupScan},...(options.hostStore?{host:options.hostStore,blobBoundBytes:async upload=>{const bound=await remoteCacheBlobBoundV1(options.hostStore!,options.blobSharePercent,undefined,options.blobRoom,(store as RemoteCacheStoreV1|undefined)?.retentionNeedBytes(),upload);if(bound!==undefined&&upload===undefined)await writeCasServerBoundV1(options.hostStore!.root,bound,Date.now());return bound;},...options.graph===undefined?{}:{graph:{sharePercent:options.graph.sharePercent,supersedeGraceMilliseconds:options.graph.supersedeGraceSeconds*1000}}}:{}),...options.retention===undefined?{}:{retention:options.retention},maximumBytes:options.maximumBytes,maximumEntryBytes:options.maximumEntryBytes,indexBytes:options.indexBytes??remoteCacheMemoryBoundsV1(totalmem()).indexBytes,maximumAgeMilliseconds:options.maximumAgeDays*86400000,...options.sliceMilliseconds===undefined?{}:{sliceMilliseconds:options.sliceMilliseconds},...options.closeMilliseconds===undefined?{}:{closeMilliseconds:options.closeMilliseconds},...(tree===undefined||options.staleness===undefined?{}:{staleness:{mode:options.staleness.mode,tree,examples:options.staleness.examples,recheckMilliseconds:options.staleness.recheckSeconds*1000,manifestNames:options.staleness.manifestNames,...options.staleness.toolchains===undefined?{}:{toolchains:options.staleness.toolchains}}}),...(options.graceMilliseconds===undefined?{}:{graceMilliseconds:options.graceMilliseconds}),claimed:(namespace,kind,key)=>kind!=="cas"&&(table.claimed(namespace,kind,key)||options.claimed?.(namespace,kind,key)===true),...(options.signal?{signal:options.signal}:{}),...(options.onEvent?{onEvent:options.onEvent}:{})});
  const opened=store,refusals=options.report===undefined?undefined:createRemoteCacheRefusalLogV1({report:options.report,intervalMilliseconds:60000}),handler=createRemoteCacheHandlerV1({...options.outputContract===undefined?{}:{outputContract:options.outputContract},store:opened,ledger,...refusals===undefined?{}:{onRefusal:(kind,detail)=>{refusals.record(kind,detail);}},...options.writeGate===undefined?{}:{writeGate:options.writeGate},...registry===undefined?{}:{keys:()=>registry.keys()},...(options.hostStore===undefined?{}:{capacityDetail:remoteCacheCapacityDetailV1(options.hostStore),casCapacity:()=>readCasCapacityV1(options.hostStore!)}),claims:table,gate,provenance,...(options.hostStore===undefined?{}:{hostStore:options.hostStore}),...(options.peers===undefined?{}:{peers:options.peers}),...(registry===undefined?{}:{fleetStatus}),...(options.mirror?{mirror:createMirrorHandlerV1(options.mirror)}:{}),tokens:options.tokens,...(options.instances===undefined?{}:{instances:options.instances}),defaultInstance:options.defaultInstance,...(options.readOnly===undefined?{}:{readOnly:options.readOnly}),...(options.validation===undefined?{}:{validation:options.validation}),...(options.maximumActionResultBytes===undefined?{}:{maximumActionResultBytes:options.maximumActionResultBytes}),...(options.onEvent?{onRequest:options.onEvent}:{})});
  const buffers=createRemoteCacheBufferBudgetV1({bytes:options.bufferBytes??remoteCacheMemoryBoundsV1(totalmem()).bufferBytes,...options.pressure===undefined?{}:{level:options.pressure}}),sealed=exchangeKey===undefined||options.fleet===undefined?undefined:createSealedHandlerV1({privateKey:exchangeKey,group:options.fleet.group,maximumBytes:options.maximumEntryBytes,handle:handler,streamBytes:REMOTE_CACHE_MEMORY_POLICY_V1.streamBytes,budget:buffers,busy:()=>{refusals?.record("memory");return remoteCacheBufferRefusalV1(buffers);}}),answer=async(request:Request,peer?:string):Promise<Response>=>{if(sealed!==undefined&&!gate.network(peer))return new Response("Forbidden\n",{status:403});return (await sealed?.(request,peer))??handler(request,peer);};
  const ceiling=options.maximumConcurrentRequests??Math.max(16,Math.floor((options.fileBudget??remoteCacheFileBudgetOfMachineV1())/4)),rules:RemoteCacheAdmissionPolicyV1={...REMOTE_CACHE_ADMISSION_POLICY_V1,...options.admission},admission=createRemoteCacheAdmissionV1({ceiling,policy:rules}),bulkBytes=rules.bulkBytes;
  const stallRules={...REMOTE_CACHE_STALL_POLICY_V1,...options.stall},stall=createRemoteCacheStallWatchV1({ceiling,writeCeiling:admission.limits.write,policy:stallRules,...options.report===undefined?{}:{report:options.report}});
  stallTimer=setInterval(()=>{stall.tick();},stallRules.tickMilliseconds);stallTimer.unref();
  const profile=options.report===undefined?undefined:createRemoteCacheLoadProfileV1({report:options.report});
  const classOf=(request:Request,path:string):RemoteCacheLoadClassV1|"sealed"=>path==="/healthz"?"health":isSealedRequestV1(request)?"sealed":request.method==="GET"||request.method==="HEAD"?"read":"write";
  const entry=async(request:Request,peer?:string):Promise<Response>=>{
   const began=performance.now(),path=new URL(request.url).pathname,klass=classOf(request,path);
   const seen=(response:Response,waited:number):Response=>{if(profile!==undefined){const state=admission.state();profile.observe({klass,milliseconds:performance.now()-began,waitedMilliseconds:waited,status:response.status,active:state.active,queued:state.queued});}return response;};
   if((request.method==="GET"||request.method==="HEAD")&&path==="/healthz")return seen(await answer(request,peer),0);
   const declared=request.headers.get("content-length"),carries=request.method==="PUT"||request.method==="POST",bulk=carries&&(declared===null?request.body!==null:!(Number(declared)<bulkBytes)),write=klass!=="sealed"&&request.method!=="GET"&&(carries||request.method==="DELETE"||request.headers.has(CAS_LEASE_HEADER_V1)),slot=await admission.enter({peer,bulk,write,status:request.method==="GET"&&path===fleetStatusRequest.path});
   if(!slot.admitted){
    refusals?.record(slot.reason==="ceiling"?"busy":slot.reason,undefined,peer);
    if(carries)await remoteCacheBodyV1(request.body).drain(options.maximumEntryBytes);
    return seen(new Response(`${slot.text.en} / ${slot.text.de}\n`,{status:503,headers:{"content-type":"text/plain","retry-after":String(slot.retryAfterSeconds)}}),performance.now()-began);
   }
   const held=stall.hold({method:request.method,path,peer:peer??"",write});
   try{
    options.onActivity?.(admission.state().active);
    const answered=answer(request,peer);answered.catch(()=>undefined);
    const released=held.evicted.then(()=>new Response(remoteCacheStallAnswerV1(stallRules.retryAfterSeconds)+"\n",{status:503,headers:{"content-type":"text/plain","retry-after":String(stallRules.retryAfterSeconds)}}));
    const response=await Promise.race([answered,released]);
    if(response.status===401){const header=request.headers.get("authorization");refusals?.record("unauthorized",`${request.method} ${path.replace(/[0-9a-f]{16,}/gu,"*")} (${header===null?"no authorization header":header.startsWith("Bearer ")?"bearer token":"signature refused"})`,peer);}
    return seen(response,slot.waitedMilliseconds);
   }
   finally{held.done();slot.release();options.onActivity?.(admission.state().active);}
  };
  for(const hostname of hosts)listeners.push(await runtimeServeV1({hostname,port:listeners[0]?.port??options.port,idleTimeoutSeconds:60,maximumRequestBodyBytes:options.maximumEntryBytes*2,...options.reusePort===true||options.successor===true?{reusePort:true}:{},...(options.tls?{tls:{certificate:options.tls.certificate,key:options.tls.key}}:{}),fetch:(request,peer)=>entry(request,peer)}));
  const host=options.host.includes(":")&&!options.host.startsWith("[")?`[${options.host}]`:options.host,port=listeners[0]!.port,url=`${options.tls?"https":"http"}://${host}:${port}`;
  let finish!:()=>void;const stopped=new Promise<void>(resolve=>{finish=resolve;});let closing:Promise<void>|undefined;
  const stop=():Promise<void>=>closing??=(async()=>{if(timer)clearInterval(timer);if(adoptTimer)clearInterval(adoptTimer);if(enforceTimer)clearInterval(enforceTimer);if(beatTimer)clearInterval(beatTimer);if(stallTimer)clearInterval(stallTimer);refusals?.flush();profile?.flush();table.close();await table.flush();const graceful=Promise.all(listeners.map(listener=>listener.stop(false))),limit=options.stopGraceMilliseconds??20000;await Promise.race([graceful,new Promise<void>(done=>{const wait=setTimeout(done,limit);wait.unref();})]);await Promise.all(listeners.map(listener=>listener.stop(true)));closed=true;await opened.close();await signatures?.close();ledger.close();await provenance.flush();await release();options.onEvent?.({stage:"stopped"});finish();})();
  if(owner.held)void(async()=>{while(!closed){await new Promise<void>(done=>{const wait=setTimeout(done,500);wait.unref();});if(closed)return;const next=await acquireRemoteCacheLockV1(root,REMOTE_CACHE_SERVER_LOCK_V1).catch(()=>undefined);if(next!==undefined&&!next.held){if(closed)await next.release();else owner=next;return;}}})();
  if(options.successor===true){let adopting=false;adoptTimer=setInterval(()=>{if(adopting||closed||!owner.held)return;adopting=true;void opened.adoptPeers().catch(()=>0).finally(()=>{adopting=false;});},2000);adoptTimer.unref();}
  beatTimer=setInterval(()=>{if(!owner.held)void renewRemoteCacheLockV1(root,REMOTE_CACHE_SERVER_LOCK_V1).catch(()=>{});},60000);beatTimer.unref();
  const maintenance=(options.maintenanceSeconds??0)*1000;
  if(maintenance>0){
   let running=false;
   timer=setInterval(()=>{
    if(running)return;running=true;
    void(async()=>{const lock=await acquireRemoteCacheLockV1(root,REMOTE_CACHE_COLLECTOR_LOCK_V1);if(lock.held)return;try{await opened.refresh();}finally{await lock.release();}})().catch(()=>{}).finally(()=>{running=false;});
   },maintenance);
   timer.unref();
  }
  if(options.hostStore!==undefined){
   const host=options.hostStore;let enforcing=false,declaredAt=0,generation=0;
   const declare=():void=>{const at=Date.now();if(options.cacheHost!==true||at-declaredAt<host.policy.holderRenewMs)return;declaredAt=at;try{declareCasRoleV1(host.root,"cache-host",host.policy,at);}catch{}};
   declare();
   enforceTimer=setInterval(()=>{
    if(enforcing)return;enforcing=true;declare();
    const mine=++generation,deadline=new AbortController(),limit=setTimeout(()=>{deadline.abort(new Error("stalled"));if(generation===mine)enforcing=false;},host.policy.watermarkStallMs);limit.unref?.();
    void casEnforceTickV1({root:host.root,policy:host.policy,signal:deadline.signal,...options.relieveVolume===undefined?{}:{relieve:options.relieveVolume}}).catch(()=>{}).finally(()=>{clearTimeout(limit);if(generation===mine)enforcing=false;});
   },host.policy.enforceTickMilliseconds);
   enforceTimer.unref();
  }
  if(options.signal){if(options.signal.aborted)await stop();else options.signal.addEventListener("abort",()=>{void stop();},{once:true});}
  options.onEvent?.({stage:"listening",url});
  return Object.freeze({url,port,store:opened,claims:table,stopped,noncesHeld:()=>verifier?.nonces()??0,stop});
 }catch(error){
  if(stallTimer)clearInterval(stallTimer);await Promise.allSettled(listeners.map(listener=>listener.stop(true)));
  closed=true;await signatures?.close();ledger.close();await store?.close().catch(()=>{});await release();throw error;
 }
}
