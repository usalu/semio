import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{countEventV1,readEventCountsV1}from"../../../📈️counter-ledger/🟦️.ts";

/** 🧮️ What the remote cache looked like from this machine: one count file per kind (`ac`, `cas`, `nx`) and outcome, appended by every client of the machine through the one fetch that signs the requests, so a hit, miss, put, conflict or refusal is counted where it was seen and never lost on a restart. */
export type RemoteCacheKindV1="ac"|"cas"|"nx";
export type RemoteCacheOutcomeV1="hits"|"misses"|"puts"|"conflicts"|"refused";
export type RemoteCacheRefusalReasonV1="unauthorized"|"forbidden"|"throttled"|"busy"|"full"|"gateway"|"timeout"|"unreachable";
export const REMOTE_CACHE_CLIENT_KINDS_V1:readonly RemoteCacheKindV1[]=["ac","cas","nx"];
export const REMOTE_CACHE_CLIENT_OUTCOMES_V1:readonly RemoteCacheOutcomeV1[]=["hits","misses","puts","conflicts","refused"];

/** 🚫️ Why a request was refused, the closed list: `unauthorized` (401), `forbidden` (403: the origin is retired or lacks the role), `throttled` (429), `busy` (503: the server holds its ceiling, a peer's share or restarts), `full` (507), `gateway` (502, 504), `timeout` (no answer within the deadline) and `unreachable` (no connection). Every id is a metric `cache.refused.<reason>` of the metrics catalogue, which carries the English and German text.
 * @see ../../../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json */
export const REMOTE_CACHE_REFUSAL_REASONS_V1:readonly RemoteCacheRefusalReasonV1[]=["unauthorized","forbidden","throttled","busy","full","gateway","timeout","unreachable"];

/** 📁️ Where the client counts of a worktree live. */
export const remoteCacheClientDirectoryV1=(root:string):string=>machinePathV1(root,".cache","f","remote-cache-client");

/** 🚫️ The answers that count as a refusal: no right (401, 403), asked to slow down (429), a server that is busy (503), full (507) or not reachable through its gateway (502, 504), and `0` for a request that got no answer at all (the connection failed). 503 and 507 were left out until 12/06, so the server's 9.9 million busy answers of 9 hours showed as 200 refusals in 24 hours.
 * @see ./🧪️tests/🐍️.py */
export const REFUSING_STATUSES_V1:ReadonlySet<number>=new Set([0,401,403,429,502,503,504,507]);

/** 🔎️ Names why an answer refused: its status, or for no answer (`0`) whether the deadline passed (`timeout`) or the connection failed (`unreachable`). */
export function refusalReasonV1(status:number,failure?:string):RemoteCacheRefusalReasonV1|undefined{
 switch(status){
  case 0:return failure==="TimeoutError"?"timeout":"unreachable";
  case 401:return "unauthorized";
  case 403:return "forbidden";
  case 429:return "throttled";
  case 503:return "busy";
  case 507:return "full";
  case 502:case 504:return "gateway";
  default:return undefined;
 }
}

/** 🔎️ Names what a request to the cache server was: Bazel's `/<instance>?/ac/<digest>` and `/cas/<digest>`, Nx's `/<instance>?/v1/cache/<hash>`; anything else (status, claims, slots, execution) is not a cache access. */
export function classifyRemoteCacheRequestV1(url:string,method:string,status:number,failure?:string):Readonly<{kind:RemoteCacheKindV1;outcome:RemoteCacheOutcomeV1;reason?:RemoteCacheRefusalReasonV1}>|undefined{
 let segments:string[];try{segments=new URL(url).pathname.split("/").slice(1);}catch{return undefined;}
 let kind:RemoteCacheKindV1|undefined;
 for(let at=0;at<=Math.min(1,segments.length-1)&&kind===undefined;at++){
  const [head,second,third]=[segments[at],segments[at+1],segments[at+2]];
  if((head==="ac"||head==="cas")&&second!==undefined&&third===undefined&&segments.length===at+2)kind=head;
  else if(head==="v1"&&second==="cache"&&third!==undefined&&segments.length===at+3)kind="nx";
 }
 if(kind===undefined)return undefined;
 const read=method==="GET"||method==="HEAD",write=method==="PUT"||method==="POST";
 if(REFUSING_STATUSES_V1.has(status))return {kind,outcome:"refused",reason:refusalReasonV1(status,failure)!};
 if(read&&status>=200&&status<300)return {kind,outcome:"hits"};
 if(read&&status===404)return {kind,outcome:"misses"};
 if(write&&status===409)return {kind,outcome:"conflicts"};
 if(write&&status>=200&&status<300)return {kind,outcome:"puts"};
 return undefined;
}

/** ➕️ Counts one answer of the cache server; never throws and never waits. */
export function countRemoteCacheClientV1(root:string|undefined,url:string,method:string,status:number,failure?:string):void{
 if(root===undefined)return;
 try{
  const found=classifyRemoteCacheRequestV1(url,method.toUpperCase(),status,failure);if(found===undefined)return;
  const directory=remoteCacheClientDirectoryV1(root);countEventV1(directory,`${found.kind}-${found.outcome}`);
  if(found.reason!==undefined)countEventV1(directory,`refused-${found.reason}`);
 }catch{}
}

/** 📖️ The refusals of this machine by reason (every reason of the closed list, `0` when none), over all kinds of requests; the sum equals the `refused` counts of the groups. */
export function readRemoteCacheRefusalReasonsV1(root:string):Readonly<Record<RemoteCacheRefusalReasonV1,number>>{
 const read=readEventCountsV1(remoteCacheClientDirectoryV1(root),REMOTE_CACHE_REFUSAL_REASONS_V1.map(reason=>`refused-${reason}`)).counts;
 return Object.freeze(Object.fromEntries(REMOTE_CACHE_REFUSAL_REASONS_V1.map(reason=>[reason,read[`refused-${reason}`]??0]))) as Readonly<Record<RemoteCacheRefusalReasonV1,number>>;
}

/** 📖️ The client counts of this machine grouped the way the cache server's own ledger groups its counters (`ac.hits`, `cas.misses`, ...). */
export function readRemoteCacheClientGroupsV1(root:string):Readonly<Record<string,Readonly<Record<string,number>>>>{
 const names=REMOTE_CACHE_CLIENT_KINDS_V1.flatMap(kind=>REMOTE_CACHE_CLIENT_OUTCOMES_V1.map(outcome=>`${kind}-${outcome}`)),read=readEventCountsV1(remoteCacheClientDirectoryV1(root),names).counts;
 return Object.freeze(Object.fromEntries(REMOTE_CACHE_CLIENT_KINDS_V1.map(kind=>[kind,Object.freeze(Object.fromEntries(REMOTE_CACHE_CLIENT_OUTCOMES_V1.map(outcome=>[outcome,read[`${kind}-${outcome}`]??0])))])));
}
