import {mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪤️ The thresholds of the mass-deletion guard: window, absolute count, share of the tracked files, the floors below which a rule never fires, and the prefixes that other gates own. */
export const DELETION_GUARD_POLICY_V1=schema.definitions.Policy.const;
/** 🧮️ A number of paths per top-level root. */
export type DeletionCountsV1=ReadonlyMap<string,number>;
/** 🏷️ Why a burst was held: more paths than `maximumPaths` (`count`), more than the share of the tracked files (`share`), or a top-level root left without a live file (`root`). */
export type DeletionReasonV1="count"|"share"|"root";
/** 🩺️ The verdict on one burst: held or not, why, and which roots it empties. */
export type DeletionVerdictV1=Readonly<{held:boolean;reasons:readonly DeletionReasonV1[];roots:readonly string[];total:number}>;
/** 📥️ What a verdict is made from, per top-level root: the deletions of this batch, the ones of the window before it (all, and the published ones), the paths already held, and the live tracked files (read only when a rule can fire). */
export type DeletionBurstV1=Readonly<{fresh:DeletionCountsV1;window:DeletionCountsV1;windowPublished:DeletionCountsV1;held:DeletionCountsV1;live:()=>DeletionCountsV1}>;
/** 🗃️ One direction of the record: the held paths, since when, why, and below which roots. */
export type HeldSideV1=Readonly<{sinceMs:number|null;reasons:readonly DeletionReasonV1[];roots:readonly string[];paths:readonly string[]}>;
/** 💾️ The record `.cache/f/held-deletions.json`. */
export type HeldRecordV1=Readonly<{version:1;outgoing:HeldSideV1;incoming:HeldSideV1}>;
/** 📨️ The request `.cache/f/held-request.json`: publish or apply (`release`), or bring back (`restore`) the held deletions below `prefix` (empty: all). */
export type HeldRequestV1=Readonly<{version:1;action:"release"|"restore";prefix:string;wallMs:number}>;
/** 📊️ One direction of the status: how many paths, since when, why, where, and a sample. */
export type HeldStatusSideV1=Readonly<{count:number;sinceMs:number|null;reasons:readonly DeletionReasonV1[];roots:readonly string[];sample:readonly string[]}>;
/** 📊️ The held state as `repo replica status` reports it. */
export type HeldStatusV1=Readonly<{outgoing:HeldStatusSideV1;incoming:HeldStatusSideV1}>;
/** ↔️ The direction of a burst: `outgoing` deletions of this machine, `incoming` deletions of its peers. */
export type DeletionSideV1="outgoing"|"incoming";

const REASONS:readonly DeletionReasonV1[]=["count","share","root"];
const sum=(counts:DeletionCountsV1):number=>{let total=0;for(const value of counts.values())total+=value;return total;};

/** 🌳️ The top-level root of a path: its first segment. */
export const deletionRootV1=(path:string):string=>{const cut=path.indexOf("/");return cut<0?path:path.slice(0,cut);};
/** 🚪️ Whether a path lies below a prefix the guard never counts. */
export const deletionExemptV1=(path:string,policy=DELETION_GUARD_POLICY_V1):boolean=>policy.exemptPrefixes.some(prefix=>path.startsWith(prefix));
/** 🔖️ Whether `path` is `prefix` or lies below it; the empty prefix matches everything. */
export const belowPrefixV1=(path:string,prefix:string):boolean=>prefix===""||path===prefix||path.startsWith(prefix.endsWith("/")?prefix:`${prefix}/`);
/** 🧮️ Counts paths per top-level root. */
export function countByRootV1(paths:Iterable<string>):Map<string,number>{
 const counts=new Map<string,number>();
 for(const path of paths){const root=deletionRootV1(path);counts.set(root,(counts.get(root)??0)+1);}
 return counts;
}

/** ⚖️ Judges one burst. Fires when the deletions of the window and this batch exceed `maximumPaths`, or reach `minimumPaths` and exceed `maximumBasisPoints` of the files tracked before the window, or when a root with at least `rootMinimumPaths` deletions in the window keeps no live file once this batch and the held paths are gone. The live files are read only from the smaller floor on.
 * @see ./🧪️tests/🟦️.ts */
export function judgeDeletionBurstV1(burst:DeletionBurstV1,policy=DELETION_GUARD_POLICY_V1):DeletionVerdictV1{
 const fresh=sum(burst.fresh),total=fresh+sum(burst.window);
 if(fresh===0||total<Math.min(policy.minimumPaths,policy.rootMinimumPaths))return Object.freeze({held:false,reasons:Object.freeze([]),roots:Object.freeze([]),total});
 const live=burst.live(),tracked=sum(live)+sum(burst.windowPublished),reasons:DeletionReasonV1[]=[],roots:string[]=[];
 if(total>policy.maximumPaths)reasons.push("count");
 if(total>=policy.minimumPaths&&total*10000>policy.maximumBasisPoints*tracked)reasons.push("share");
 for(const [root,count] of burst.fresh){
  const remaining=(live.get(root)??0)-count-(burst.held.get(root)??0);
  if(count>0&&remaining<=0&&count+(burst.window.get(root)??0)>=policy.rootMinimumPaths)roots.push(root);
 }
 if(roots.length>0)reasons.push("root");
 return Object.freeze({held:reasons.length>0,reasons:Object.freeze(reasons),roots:Object.freeze(roots.sort()),total});
}

/** 🪟️ The deletions of the last `windowMilliseconds`, per root, split by whether they were published (or applied) or held. */
export type DeletionWindowV1=Readonly<{note(now:number,counts:DeletionCountsV1,published:boolean):void;view(now:number):Readonly<{all:DeletionCountsV1;published:DeletionCountsV1}>}>;

/** 🪟️ Creates the sliding window of one direction. */
export function createDeletionWindowV1(policy=DELETION_GUARD_POLICY_V1):DeletionWindowV1{
 let rows:{ms:number;counts:DeletionCountsV1;published:boolean}[]=[];
 const prune=(now:number):void=>{rows=rows.filter(row=>now-row.ms<policy.windowMilliseconds);};
 return Object.freeze({
  note(now,counts,published){prune(now);rows.push({ms:now,counts,published});},
  view(now){
   prune(now);
   const all=new Map<string,number>(),published=new Map<string,number>();
   for(const row of rows)for(const [root,count] of row.counts){all.set(root,(all.get(root)??0)+count);if(row.published)published.set(root,(published.get(root)??0)+count);}
   return {all,published};
  }
 });
}

const EMPTY_SIDE:HeldSideV1=Object.freeze({sinceMs:null,reasons:Object.freeze([]),roots:Object.freeze([]),paths:Object.freeze([])});
/** 💾️ The record of a machine that holds nothing. */
export const EMPTY_HELD_RECORD_V1:HeldRecordV1=Object.freeze({version:1,outgoing:EMPTY_SIDE,incoming:EMPTY_SIDE});

const isSide=(value:unknown):boolean=>{
 if(typeof value!=="object"||value===null||Array.isArray(value))return false;
 const side=value as Record<string,unknown>,keys=Object.keys(side).sort().join(",");
 if(keys!=="paths,reasons,roots,sinceMs")return false;
 if(!(side.sinceMs===null||Number.isSafeInteger(side.sinceMs)&&(side.sinceMs as number)>=0))return false;
 const unique=(list:unknown,accept:(item:unknown)=>boolean):boolean=>Array.isArray(list)&&list.every(accept)&&new Set(list).size===list.length;
 return unique(side.reasons,item=>REASONS.includes(item as DeletionReasonV1))&&unique(side.roots,item=>typeof item==="string"&&item.length>0)&&unique(side.paths,item=>typeof item==="string"&&item.length>0&&item.length<=4096);
};

/** 🛡️ Whether a value is a closed held record (`Record` of the schema). */
export function validHeldRecordV1(value:unknown):value is HeldRecordV1{
 if(typeof value!=="object"||value===null||Array.isArray(value))return false;
 const record=value as Record<string,unknown>;
 return Object.keys(record).sort().join(",")==="incoming,outgoing,version"&&record.version===1&&isSide(record.outgoing)&&isSide(record.incoming);
}

/** 🛡️ Whether a value is a closed held request (`Request` of the schema). */
export function validHeldRequestV1(value:unknown):value is HeldRequestV1{
 if(typeof value!=="object"||value===null||Array.isArray(value))return false;
 const request=value as Record<string,unknown>;
 return Object.keys(request).sort().join(",")==="action,prefix,version,wallMs"&&request.version===1&&(request.action==="release"||request.action==="restore")&&typeof request.prefix==="string"&&request.prefix.length<=4096&&Number.isSafeInteger(request.wallMs)&&(request.wallMs as number)>=0;
}

/** 📍️ The held record below the worktree. */
export const heldRecordPathV1=(worktree:string):string=>join(worktree,".cache","f","held-deletions.json");
/** 📍️ The request below the worktree. */
export const heldRequestPathV1=(worktree:string):string=>join(worktree,".cache","f","held-request.json");

async function replaceV1(file:string,value:unknown):Promise<void>{
 const temporary=`${file}.${process.pid}.tmp`;
 await mkdir(dirname(file),{recursive:true});
 await writeFile(temporary,JSON.stringify(value));
 await rename(temporary,file);
}

/** 📖️ Reads the record; a missing or damaged file means nothing is held. */
export async function readHeldRecordV1(worktree:string):Promise<HeldRecordV1>{
 try{const value=JSON.parse(await readFile(heldRecordPathV1(worktree),"utf8")) as unknown;return validHeldRecordV1(value)?value:EMPTY_HELD_RECORD_V1;}catch{return EMPTY_HELD_RECORD_V1;}
}

/** 📮️ Asks the replica of this machine to release or restore its held deletions on its next pass. */
export async function requestHeldV1(worktree:string,action:HeldRequestV1["action"],prefix:string,wallMs:number):Promise<void>{
 await replaceV1(heldRequestPathV1(worktree),{version:1,action,prefix,wallMs});
}

/** 📬️ Reads the pending request, `undefined` when there is none or it is damaged. */
export async function readHeldRequestV1(worktree:string):Promise<HeldRequestV1|undefined>{
 try{const value=JSON.parse(await readFile(heldRequestPathV1(worktree),"utf8")) as unknown;return validHeldRequestV1(value)?value:undefined;}catch{return undefined;}
}

/** ✅️ Consumes the request after it was carried out. */
export async function clearHeldRequestV1(worktree:string):Promise<void>{await rm(heldRequestPathV1(worktree),{force:true});}

/** 📊️ The status of a record. */
export function heldStatusV1(record:HeldRecordV1):HeldStatusV1{
 const side=(held:HeldSideV1):HeldStatusSideV1=>({count:held.paths.length,sinceMs:held.sinceMs,reasons:held.reasons,roots:held.roots,sample:held.paths.slice(0,5)});
 return {outgoing:side(record.outgoing),incoming:side(record.incoming)};
}

/** 🔭️ The held state of a worktree, read from the record and `null` when nothing is held. */
export async function readHeldStatusV1(worktree:string):Promise<HeldStatusV1|null>{
 const record=await readHeldRecordV1(worktree);
 return record.outgoing.paths.length+record.incoming.paths.length===0?null:heldStatusV1(record);
}

/** 🪤️ The guard of one replica: judges every burst of deletions in both directions, keeps the held paths in memory and in the record, and hands them back on release or restore.
 * @see ./🧪️tests/🟦️.ts */
export type DeletionGuardV1=Readonly<{
 record():HeldRecordV1;
 held(side:DeletionSideV1,path:string):boolean;
 decide(side:DeletionSideV1,paths:readonly string[],now:number,live:()=>DeletionCountsV1):DeletionVerdictV1&Readonly<{pass:readonly string[]}>;
 reconcile(side:DeletionSideV1,stillDeleted:ReadonlySet<string>):void;
 take(side:DeletionSideV1,prefix:string):readonly string[];
 allow(paths:Iterable<string>,until:number):void;
 flush():Promise<void>;
}>;

/** 🔓️ Opens the guard of a worktree with the record that survived the last run. */
export async function openDeletionGuardV1(worktree:string,policy=DELETION_GUARD_POLICY_V1):Promise<DeletionGuardV1>{
 const loaded=await readHeldRecordV1(worktree),sets={outgoing:new Set(loaded.outgoing.paths),incoming:new Set(loaded.incoming.paths)},meta={outgoing:{sinceMs:loaded.outgoing.sinceMs,reasons:new Set(loaded.outgoing.reasons)},incoming:{sinceMs:loaded.incoming.sinceMs,reasons:new Set(loaded.incoming.reasons)}},windows={outgoing:createDeletionWindowV1(policy),incoming:createDeletionWindowV1(policy)},allowed=new Map<string,number>(),counted={outgoing:new Map<string,number>(),incoming:new Map<string,number>()};
 let dirty=false;
 const sideOf=(name:DeletionSideV1):HeldSideV1=>{
  const paths=[...sets[name]].sort(),empty=paths.length===0;
  return {sinceMs:empty?null:meta[name].sinceMs,reasons:empty?[]:REASONS.filter(reason=>meta[name].reasons.has(reason)),roots:[...countByRootV1(paths).keys()].sort(),paths};
 };
 const record=():HeldRecordV1=>({version:1,outgoing:sideOf("outgoing"),incoming:sideOf("incoming")});
 return Object.freeze({
  record,
  held:(side,path)=>sets[side].has(path),
  decide(side,paths,now,live){
   const exempt:string[]=[],fresh:string[]=[],recent=counted[side];
   for(const [path,at] of recent)if(now-at>=policy.windowMilliseconds)recent.delete(path);
   for(const path of paths){
    if((allowed.get(path)??-Infinity)>now||deletionExemptV1(path,policy)||recent.has(path))exempt.push(path);
    else if(!sets[side].has(path))fresh.push(path);
   }
   const counts=countByRootV1(fresh),window=windows[side].view(now),verdict=judgeDeletionBurstV1({fresh:counts,window:window.all,windowPublished:window.published,held:countByRootV1(sets[side]),live},policy);
   if(!verdict.held){windows[side].note(now,counts,true);for(const path of fresh)recent.set(path,now);return {...verdict,pass:[...exempt,...fresh]};}
   windows[side].note(now,counts,false);
   for(const path of fresh)sets[side].add(path);
   meta[side].sinceMs??=now;
   for(const reason of verdict.reasons)meta[side].reasons.add(reason);
   dirty=true;
   return {...verdict,pass:exempt};
  },
  reconcile(side,stillDeleted){
   for(const path of sets[side])if(!stillDeleted.has(path)){sets[side].delete(path);dirty=true;}
   if(sets[side].size===0&&meta[side].sinceMs!==null){meta[side].sinceMs=null;meta[side].reasons.clear();dirty=true;}
  },
  take(side,prefix){
   const taken=[...sets[side]].filter(path=>belowPrefixV1(path,prefix)).sort();
   for(const path of taken)sets[side].delete(path);
   if(sets[side].size===0){meta[side].sinceMs=null;meta[side].reasons.clear();}
   if(taken.length>0)dirty=true;
   return taken;
  },
  allow(paths,until){for(const path of paths)allowed.set(path,until);},
  async flush(){
   if(!dirty)return;
   const value=record();
   if(value.outgoing.paths.length+value.incoming.paths.length===0)await rm(heldRecordPathV1(worktree),{force:true});
   else await replaceV1(heldRecordPathV1(worktree),value);
   dirty=false;
  }
 });
}
