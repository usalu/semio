import {appendFile,mkdir,readdir,readFile,rm,stat} from "node:fs/promises";
import {join} from "node:path";
import {parseHlcV1,requireEventV1,type FleetEventV1} from "../../../📒️journal/🟦️.ts";
import type {HealthFindingV1} from "../../../🛡️resilience/🟦️.ts";
import {noteOnce,resolved,type ReplicaV1} from "../../🟦️.ts";
import {confirmDeleteBreakerV1,coverDeletesV1,DELETE_BREAKER_POLICY_V1,DELETE_SHARE_RULE_V1,DELETE_VACANT_RULE_V1,deleteFindingV1,deleteVacantV1,freshDeleteBreakerV1,judgeDeletesV1,takeDeleteConfirmV1,type DeleteBreakerStateV1,type DeleteIntentV1,type DeleteShareRowV1,type DeleteShareV1} from "../🟦️.ts";
import {appendDeleteDecisionV1,deleteMachineV1,newDeleteBatchIdV1,readDeleteIntentsV1,writeDeleteBatchV1,type DeleteAdmissionV1,type DeleteDecisionKindV1,type DeleteRowV1} from "../🗑️ledger/🟦️.ts";

type Vacant=Readonly<{sinceMs:number;count:number;sample:readonly string[]}>;
type Holder={readonly publish:DeleteBreakerStateV1;readonly origins:Map<string,DeleteBreakerStateV1>;readonly quarantined:Map<string,number>;readonly loaded:Set<string>;readonly release:Set<string>;readonly rows:Map<string,DeleteShareRowV1[]>;readonly used:Map<string,number>;readonly intents:Map<string,Readonly<{at:number;list:readonly DeleteIntentV1[]}>>;vacant:Vacant|null};
/** 🧾️ What a published delete batch is audited with: the intent that covered some of it and the agent that declared it. */
export type DeleteAuditV1=Readonly<{intent?:string;process?:string;note?:string;reason?:DeleteAdmissionV1}>;

/** 🧾️ Appends one decision of the daemon to its audit log; a log that cannot be written never stops a publish. */
async function decide(replica:ReplicaV1,kind:DeleteDecisionKindV1,origin:string,count:number,reason:string,sample:readonly string[]):Promise<void>{
 await appendDeleteDecisionV1(replica.paths.directory,{version:1,wallMs:replica.settings.now(),kind,origin,machine:deleteMachineV1(),pid:process.pid,count,reason,sample:sample.slice(0,policy.sampleLimit)}).catch(()=>{});
}

const holders=new WeakMap<ReplicaV1,Holder>(),policy=DELETE_BREAKER_POLICY_V1;

function holderOf(replica:ReplicaV1):Holder{
 let held=holders.get(replica);
 if(held===undefined){held={publish:freshDeleteBreakerV1(),origins:new Map(),quarantined:new Map(),loaded:new Set(),release:new Set(),rows:new Map(),used:new Map(),intents:new Map(),vacant:null};holders.set(replica,held);}
 return held;
}

const intentCacheMilliseconds=1000;

function trackedOf(replica:ReplicaV1):(prefix:string)=>number{
 return prefix=>replica.folds.below(prefix);
}

function shareOf(replica:ReplicaV1,key:string):DeleteShareV1{
 const held=holderOf(replica);
 let rows=held.rows.get(key);
 if(rows===undefined){rows=[];held.rows.set(key,rows);}
 return {rule:DELETE_SHARE_RULE_V1,rows,tracked:trackedOf(replica)};
}

function liveCount(replica:ReplicaV1):number{
 let total=0;
 for(const id of replica.files.ids())if(replica.files.operationAt(id)!=="delete")total++;
 return total;
}

async function intentsOf(replica:ReplicaV1,origin:string,now:number):Promise<readonly DeleteIntentV1[]>{
 const held=holderOf(replica),known=held.intents.get(origin);
 if(known!==undefined&&now-known.at<intentCacheMilliseconds)return known.list;
 const list=await readDeleteIntentsV1(replica.settings.storeRoot,origin,0).catch(()=>known?.list??[]);
 held.intents.set(origin,{at:now,list});
 return list;
}

/** 📂️ The file that keeps the deletes of one origin that were quarantined instead of applied. */
export const quarantinePathV1=(replica:ReplicaV1,origin:string):string=>join(replica.paths.directory,"quarantine",`${origin}.jsonl`);

/** 🧷️ The entry kind a delete carries: the executable mode of a regular file or the target of a symbolic link, so a restore is exact; nothing when the replica knew no content. */
export function deleteKindV1(current:Readonly<{operation:string;executable?:boolean;target?:string}>|undefined):Readonly<{kind:"file";executable:boolean}|{kind:"link";target:string}>|Readonly<Record<never,never>>{
 if(current?.operation==="put")return {kind:"file",executable:current.executable===true};
 if(current?.operation==="link"&&current.target!==undefined)return {kind:"link",target:current.target};
 return {};
}

/** 🩺️ The findings of the replica that wait for the operator: the paused own deletes and every quarantined burst. */
export function deleteFindingsV1(replica:ReplicaV1):readonly HealthFindingV1[]{
 const held=holders.get(replica);
 if(held===undefined)return [];
 const found:HealthFindingV1[]=[];
 if(held.vacant!==null)found.push(deleteFindingV1("root-vacant",replica.settings.originId,{reason:"vacant",sinceMs:held.vacant.sinceMs,count:held.vacant.count,roots:[],sample:held.vacant.sample}));
 if(held.publish.latched!==null)found.push(deleteFindingV1("publish-paused",replica.settings.originId,held.publish.latched));
 for(const [origin,state] of held.origins)if(state.latched!==null)found.push(deleteFindingV1("apply-quarantined",origin,state.latched,Math.max(state.latched.count,held.quarantined.get(origin)??0)));
 return found.slice(0,8);
}

/** 🔓️ Lifts the pause of the own deletes when the operator confirmed it; true when it did, so the caller walks the tree again and finds the paused deletes. */
export async function liftPublishPauseV1(replica:ReplicaV1):Promise<boolean>{
 const held=holderOf(replica);
 if(held.publish.latched===null)return false;
 const taken=await takeDeleteConfirmV1(replica.paths.directory,confirm=>confirm.scope==="publish"&&confirm.decision==="confirm");
 if(taken===undefined)return false;
 confirmDeleteBreakerV1(held.publish,taken.count);
 await decide(replica,"confirmed",replica.settings.originId,taken.count,"operator",[]);
 resolved(replica,"blocked:delete-breaker");
 return true;
}

/** 🚦️ Lets the own deletes of a publish pass or pauses them. First the local fault rule: a missing or emptied worktree root is an unmounted volume or a wiped directory, never an intent, so every delete is dropped (the paths stay candidates) and a `root-vacant` finding is raised until the files are back. Then the declared intents of this origin cover their paths; the breaker (rate, root manifest, share of a directory) judges the rest, and a paused rest is dropped from the batch while the covered paths stay. Returns what the audit record of the batch names. */
export async function admitOwnDeletesV1(replica:ReplicaV1,deletions:string[]):Promise<DeleteAuditV1>{
 await liftPublishPauseV1(replica);
 const held=holderOf(replica);
 if(deletions.length===0){held.vacant=null;resolved(replica,"blocked:delete-vacant");return {};}
 const now=replica.settings.now(),rootPresent=await stat(replica.settings.worktree).then(info=>info.isDirectory(),()=>false);
 const rootEmpty=rootPresent&&(await readdir(replica.settings.worktree).catch(()=>[""])).every(name=>DELETE_VACANT_RULE_V1.daemonEntries.includes(name));
 const tracked=rootPresent&&(rootEmpty||deletions.length>=Math.floor(DELETE_VACANT_RULE_V1.minimumTracked*(1-DELETE_VACANT_RULE_V1.survivorBasisPoints/10000)))?liveCount(replica):0;
 if(deleteVacantV1({rootPresent,rootEmpty,tracked,deleting:deletions.length})){
  const fresh=held.vacant===null;
  held.vacant={sinceMs:held.vacant?.sinceMs??now,count:deletions.length,sample:deletions.slice(0,policy.sampleLimit)};
  deletions.length=0;
  if(fresh)await decide(replica,"vacant",replica.settings.originId,held.vacant.count,"vacant",held.vacant.sample);
  noteOnce(replica,"blocked:delete-vacant",{event:"blocked",reason:"worktree-vacant",count:held.vacant.count});
  return {};
 }
 held.vacant=null;resolved(replica,"blocked:delete-vacant");
 const before=new Map(held.used),intents=await intentsOf(replica,replica.settings.originId,now),cover=coverDeletesV1(intents,replica.settings.originId,now,deletions,held.used);
 const used=[...held.used].find(([id,count])=>count>(before.get(id)??0))?.[0],intent=used===undefined?undefined:intents.find(row=>row.id===used);
 const audit=(reason:DeleteAdmissionV1):DeleteAuditV1=>({reason,...used===undefined?{}:{intent:used},...intent?.agent===undefined?{}:{process:intent.agent},...intent===undefined?{}:{note:intent.reason}});
 if(cover.uncovered.length===0)return audit("intent");
 const allowed=held.publish.allowance>0,wasLatched=held.publish.latched!==null;
 const verdict=judgeDeletesV1(policy,held.publish,cover.uncovered.map(path=>({ms:now,path})),shareOf(replica,"publish"));
 if(verdict.admit)return audit(used!==undefined?"intent":allowed?"confirmed":"within-limits");
 deletions.splice(0,deletions.length,...cover.covered);
 if(!wasLatched)await decide(replica,"paused",replica.settings.originId,verdict.count,verdict.reason,verdict.sample);
 noteOnce(replica,"blocked:delete-breaker",{event:"blocked",reason:`mass-delete-${verdict.reason}`,count:verdict.count});
 return audit("intent");
}

/** 🧾️ Publishes the audit record of the delete batch in the store before its events are appended: origin, time, count, process or intent when known, a sample of the paths and one row per path with the blob that the 24 h trash keeps. */
export async function recordDeleteBatchV1(replica:ReplicaV1,deletions:readonly string[],audit:DeleteAuditV1):Promise<string>{
 const wallMs=replica.settings.now(),id=newDeleteBatchIdV1(wallMs),rows:DeleteRowV1[]=deletions.map(path=>{
  const entry=replica.files.get(path),kind=deleteKindV1(entry) as Readonly<{kind?:"file"|"link";executable?:boolean;target?:string}>;
  return {path,base:entry?.operation==="put"?entry.sha256!:null,kind:kind.kind??"none",...kind.kind==="file"?{executable:kind.executable===true}:{},...kind.kind==="link"?{target:kind.target!}:{}};
 });
 await writeDeleteBatchV1(replica.settings.storeRoot,{version:1,id,origin:replica.settings.originId,machine:deleteMachineV1(),pid:process.pid,reason:audit.reason??"within-limits",wallMs,count:deletions.length,sample:deletions.slice(0,policy.sampleLimit),...audit.note===undefined?{}:{note:audit.note.slice(0,256)},...audit.process===undefined?{}:{process:audit.process},...audit.intent===undefined?{}:{intent:audit.intent}},rows);
 return id;
}

async function originStateV1(replica:ReplicaV1,origin:string):Promise<DeleteBreakerStateV1>{
 const held=holderOf(replica);
 let state=held.origins.get(origin);
 if(state===undefined){state=freshDeleteBreakerV1();held.origins.set(origin,state);}
 if(held.loaded.has(origin))return state;
 held.loaded.add(origin);
 const lines=(await readFile(quarantinePathV1(replica,origin),"utf8").catch(()=>"")).split("\n").filter(line=>line!=="");
 if(lines.length===0)return state;
 const paths=lines.flatMap(line=>{try{return [(JSON.parse(line) as FleetEventV1).path];}catch{return [];}}),roots=paths.filter(path=>policy.rootManifests.includes(path));
 if(lines.length<=policy.maximumDeletes&&roots.length===0){held.release.add(origin);return state;}
 state.latched={reason:roots.length>0?"root":"rate",sinceMs:replica.settings.now(),count:lines.length,roots:[...new Set(roots)],sample:[...new Set([...roots,...paths])].slice(0,policy.sampleLimit)};
 held.quarantined.set(origin,lines.length);
 return state;
}

/** 🛑️ Whether the quarantine of an origin is full: the daemon then stops reading that origin, so nothing is lost and nothing is applied. */
export async function quarantineFullV1(replica:ReplicaV1,origin:string):Promise<boolean>{
 await originStateV1(replica,origin);
 return (holderOf(replica).quarantined.get(origin)??0)>=policy.quarantineMaximumEvents;
}

/** 🧯️ Splits the events a peer published into the ones to apply and the deletes of a burst, which are kept in the quarantine file of that origin instead; the other events of the slice pass in order. */
export async function quarantineIncomingV1(replica:ReplicaV1,origin:string,events:readonly FleetEventV1[]):Promise<readonly FleetEventV1[]>{
 const all=events.filter(event=>event.operation==="delete"),state=await originStateV1(replica,origin);
 if(all.length===0)return events;
 const held=holderOf(replica),last=all.reduce((most,event)=>Math.max(most,parseHlcV1(event.hlc).ms),0),cover=coverDeletesV1(await intentsOf(replica,origin,replica.settings.now()),origin,last,all.map(event=>event.path),held.used),covered=new Set(cover.covered),deletes=all.filter(event=>!covered.has(event.path));
 if(deletes.length===0)return events;
 const verdict=judgeDeletesV1(policy,state,deletes.map(event=>({ms:parseHlcV1(event.hlc).ms,path:event.path})));
 if(verdict.admit)return events;
 const file=quarantinePathV1(replica,origin),kept=new Set(deletes);
 await mkdir(join(replica.paths.directory,"quarantine"),{recursive:true});
 await appendFile(file,deletes.map(event=>`${JSON.stringify(event)}\n`).join(""));
 held.quarantined.set(origin,(held.quarantined.get(origin)??0)+deletes.length);
 await decide(replica,"quarantined",origin,deletes.length,verdict.reason,verdict.sample);
 noteOnce(replica,`blocked:delete-breaker:${origin}`,{event:"blocked",origin,reason:`mass-delete-${verdict.reason}`,count:held.quarantined.get(origin)});
 return events.filter(event=>!kept.has(event));
}

/** 📤️ Applies the answer of the operator to the quarantine of one origin: `confirm` hands the kept deletes to `ingest` and lets as many further deletes pass as the operator saw, `discard` drops them; either way the latch is lifted. */
export async function settleQuarantineV1(replica:ReplicaV1,ingest:(origin:string,events:readonly FleetEventV1[])=>void):Promise<boolean>{
 for(const origin of holderOf(replica).release){
  holderOf(replica).release.delete(origin);
  const file=quarantinePathV1(replica,origin),events:FleetEventV1[]=[];
  for(const line of (await readFile(file,"utf8").catch(()=>"")).split("\n")){if(line==="")continue;try{events.push(requireEventV1(JSON.parse(line)));}catch{}}
  ingest(origin,events);
  await decide(replica,"released",origin,events.length,"auto-release",[]);
  await rm(file,{force:true});
  return true;
 }
 const taken=await takeDeleteConfirmV1(replica.paths.directory,confirm=>confirm.scope==="origin"&&confirm.origin!==undefined);
 if(taken===undefined)return false;
 const origin=taken.origin!,state=await originStateV1(replica,origin),file=quarantinePathV1(replica,origin);
 if(taken.decision==="confirm"){
  const events:FleetEventV1[]=[];
  for(const line of (await readFile(file,"utf8").catch(()=>"")).split("\n")){
   if(line==="")continue;
   try{events.push(requireEventV1(JSON.parse(line)));}catch{}
  }
  ingest(origin,events);
  confirmDeleteBreakerV1(state,taken.count);
 }else confirmDeleteBreakerV1(state,0);
 await rm(file,{force:true});
 await decide(replica,taken.decision=="confirm"?"confirmed":"discarded",origin,holderOf(replica).quarantined.get(origin)??0,"operator",[]);
 holderOf(replica).quarantined.delete(origin);
 resolved(replica,`blocked:delete-breaker:${origin}`);
 return true;
}
