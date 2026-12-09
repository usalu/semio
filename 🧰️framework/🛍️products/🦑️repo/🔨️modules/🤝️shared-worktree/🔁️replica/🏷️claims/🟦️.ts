import{basename,dirname}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{claimDirectoriesAsyncV1,claimPathsOverlapV1,foldClaimEventsV1,normalizeClaimPathV1,readClaimEventsAsyncV1,readClaimEventsV1,type ClaimEventMemoV1,type ClaimEventV1}from"../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🏷️ How the replica reports a file that another live agent claimed: the refresh interval of the claims it reads and the limits of one report.
 * @see ./🧬️schema/🔣️.json */
export const REPLICA_CLAIMS_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual texts of the replica claim notices. */
export const REPLICA_CLAIMS_TEXTS_V1=bindCatalogV1("replica-claims",schema.definitions.Messages.const);
export type ReplicaClaimDirectionV1=(typeof REPLICA_CLAIMS_POLICY_V1.directions)[number];
export type ReplicaLiveClaimV1=Readonly<{origin:string;agent:string;path:string}>;
export type ReplicaClaimNoticeV1=Readonly<{path:string;holder:string;heldPath:string;origin:string}>;
export type ReplicaClaimNoticesV1=Readonly<{notices:readonly ReplicaClaimNoticeV1[];more:number}>;

/** 🔎️ The claims a path set runs into: with `applied` (a change of another machine reaches this disk) the live claims of agents of this machine, with `published` (this machine's change leaves for the others) the live claims of agents of other machines; a folder claim holds every path below it and a folder path meets every claim inside it. Paths a claim cannot name are skipped; at most `maximum` notices, the rest only counted.
 * @see ./🧪️tests/🟦️.ts */
export function replicaClaimNoticesV1(input:Readonly<{direction:ReplicaClaimDirectionV1;ownOrigin:string;claims:readonly ReplicaLiveClaimV1[];paths:readonly string[];maximum?:number}>):ReplicaClaimNoticesV1{
 const relevant=input.claims.filter(claim=>input.direction==="applied"?claim.origin===input.ownOrigin:claim.origin!==input.ownOrigin),maximum=input.maximum??REPLICA_CLAIMS_POLICY_V1.maximumNotices,notices:ReplicaClaimNoticeV1[]=[];
 let more=0;
 if(relevant.length===0)return Object.freeze({notices:Object.freeze(notices),more});
 for(const raw of input.paths.slice(0,REPLICA_CLAIMS_POLICY_V1.maximumPaths)){
  const path=normalizeClaimPathV1(raw);
  if(path===undefined)continue;
  const held=relevant.find(claim=>claimPathsOverlapV1(claim.path,path));
  if(held===undefined)continue;
  if(notices.length<maximum)notices.push({path,holder:held.agent,heldPath:held.path,origin:held.origin});else more++;
 }
 return Object.freeze({notices:Object.freeze(notices),more});
}

/** 🧾️ The sentence of one notice in both languages joined by ` / ` (the daemon assumes no language). */
export function replicaClaimNoticeTextV1(direction:ReplicaClaimDirectionV1,notice:ReplicaClaimNoticeV1):string{
 return(["en","de"]as const).map(language=>handleTextV1(REPLICA_CLAIMS_TEXTS_V1,"notice."+direction,language,{path:notice.path,holder:notice.holder,heldPath:notice.heldPath,...direction==="published"?{origin:notice.origin}:{}})).join(" / ");
}

const foldLiveClaims=(perOrigin:readonly Readonly<{origin:string;events:readonly ClaimEventV1[]}>[],nowMs:number):readonly ReplicaLiveClaimV1[]=>{
 const all:ClaimEventV1[]=perOrigin.flatMap(row=>[...row.events]);
 return Object.freeze(foldClaimEventsV1(all,nowMs).claims.map(claim=>{
  let origin="",newest=-1;
  for(const row of perOrigin)for(const event of row.events)if(event.kind==="claimed"&&event.agent===claim.agent&&event.path===claim.path&&event.atMs>newest){newest=event.atMs;origin=row.origin;}
  return{origin,agent:claim.agent,path:claim.path};
 }));
};

/** 🗺️ The live claims of every origin, each with the origin whose newest claim event names it: the events of every folder are folded together (the first claimer wins), then each surviving claim is attributed to the origin folder that holds its newest `claimed` event. Reads synchronously: use it for a local folder or a command, never inside the daemon's event loop for a network store (`createReplicaLiveClaimsCacheV1`). */
export function replicaLiveClaimsV1(directories:readonly string[],nowMs:number):readonly ReplicaLiveClaimV1[]{
 return foldLiveClaims(directories.map(directory=>({origin:basename(dirname(directory)),events:readClaimEventsV1([directory]).events})),nowMs);
}

/** 🗺️ The asynchronous form of `replicaLiveClaimsV1`: same result, the event loop is never blocked; `known` keeps the events already read so a refresh reads only new files. */
export async function replicaLiveClaimsAsyncV1(directories:readonly string[],nowMs:number,known?:ClaimEventMemoV1,signal?:AbortSignal):Promise<readonly ReplicaLiveClaimV1[]>{
 const perOrigin:{origin:string;events:readonly ClaimEventV1[]}[]=[];
 for(const directory of directories)perOrigin.push({origin:basename(dirname(directory)),events:(await readClaimEventsAsyncV1([directory],{known,signal})).events});
 return foldLiveClaims(perOrigin,nowMs);
}

/** 🧊️ The live claims as the daemon last read them, refreshed in the background: `current()` answers at once from the last finished read (empty before the first), `refresh()` starts at most one read per refresh interval and never waits for it, so a slow or stalled claims store (a network share with hundreds of event files, measured 6 s to list one folder) cannot block the event loop (it blocked it for 120 s and got the daemon killed 37 times). A read that fails keeps nothing: the claims are empty. */
export type ReplicaLiveClaimsCacheV1=Readonly<{current():readonly ReplicaLiveClaimV1[];refresh():void;settled():Promise<void>}>;

/** 🧊️ Builds the cache of one replica over its claims folders.
 * @see ./🧪️tests/🟦️.ts */
export function createReplicaLiveClaimsCacheV1(input:Readonly<{worktree:string;storeRoot:string;originId:string;now?:()=>number;read?:(nowMs:number,known:ClaimEventMemoV1)=>Promise<readonly ReplicaLiveClaimV1[]>}>):ReplicaLiveClaimsCacheV1{
 const now=input.now??Date.now,known:ClaimEventMemoV1=new Map(),read=input.read??(async(at:number,memo:ClaimEventMemoV1)=>replicaLiveClaimsAsyncV1((await claimDirectoriesAsyncV1({root:input.worktree,environment:{SEMIO_FLEET_STORE_ROOT:input.storeRoot},origin:input.originId})).read,at,memo));
 let claims:readonly ReplicaLiveClaimV1[]=[],readAt=-Infinity,running:Promise<void>|undefined;
 return Object.freeze({
  current:()=>claims,
  refresh():void{
   const at=now();
   if(running!==undefined||at-readAt<REPLICA_CLAIMS_POLICY_V1.refreshMilliseconds)return;
   readAt=at;
   running=read(at,known).then(value=>{claims=value;},()=>{claims=[];}).finally(()=>{running=undefined;});
  },
  settled:()=>running??Promise.resolve()
 });
}

export type ReplicaClaimEventV1=Readonly<{event:"claimed";path:string;reason:ReplicaClaimDirectionV1;winner:string;origin:string;message:string}>|Readonly<{event:"claimed";reason:"more";count:number;message:string}>;
export type ReplicaClaimNotifierV1=Readonly<{note(direction:ReplicaClaimDirectionV1,paths:readonly string[]):number;prime():Promise<void>}>;

/** 📣️ The notifier of one replica: for each batch of published or applied paths it uses the claims of every origin as the background cache last read them (a read starts at most once per refresh interval and never blocks the caller; the first batch before it finished sees none), and says one `claimed` event per path another live agent holds, then one line that counts the rest. A claims store that cannot be read says nothing; a notice never stops or delays a publication.
 * @see ./🧪️tests/🟦️.ts */
export function createReplicaClaimNotifierV1(input:Readonly<{worktree:string;storeRoot:string;originId:string;now?:()=>number;say:(event:ReplicaClaimEventV1)=>void}>):ReplicaClaimNotifierV1{
 const cache=createReplicaLiveClaimsCacheV1(input);
 return Object.freeze({note(direction:ReplicaClaimDirectionV1,paths:readonly string[]):number{
  if(paths.length===0)return 0;
  cache.refresh();
  const found=replicaClaimNoticesV1({direction,ownOrigin:input.originId,claims:cache.current(),paths});
  for(const notice of found.notices)input.say({event:"claimed",path:notice.path,reason:direction,winner:notice.holder,origin:notice.origin,message:replicaClaimNoticeTextV1(direction,notice)});
  if(found.more>0)input.say({event:"claimed",reason:"more",count:found.more,message:(["en","de"]as const).map(language=>handleTextV1(REPLICA_CLAIMS_TEXTS_V1,"notice.more",language,{count:found.more})).join(" / ")});
  return found.notices.length+found.more;
 },async prime():Promise<void>{cache.refresh();await cache.settled();}});
}
