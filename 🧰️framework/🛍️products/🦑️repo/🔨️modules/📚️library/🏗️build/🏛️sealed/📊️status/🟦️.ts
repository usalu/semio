import{closeSync,fstatSync,openSync,readFileSync,readSync,readdirSync}from"node:fs";
import{existsSync}from"node:fs";
import{dirname,join,resolve}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{sealedBlockedLocationOfV1,type SealedBlockedLocationV1}from"./blocked.ts";
import{readSealedReceiptV1,sealedEntryOfV1,sealedPointerOfV1,sealedPolicyV1,sealedDriftSessionV1,sealedStoreDirectoryV1,sealedTreeDriftV1,type SealedPolicyV1}from"../🟦️.ts";

const P=schema.definitions.Policy.const,T=schema.definitions.Texts.const;

/** 📊️ The facts one status reads from the store: the pointers with their promotion time, the newest promotion attempt of the door and the live paths that differ from the sealed trees. */
export type SealedStatusFactsV1=Readonly<{pointers:readonly Readonly<{entry:string;digest:string;files:number;promotedAtMs:number;door:boolean}>[];attempt:Readonly<{atMs:number;verdict:"commit"|"rollback";reason:string;digest:string;entry?:string|null;entries?:unknown;blockedAgainst?:unknown}>|null;changed:readonly string[]}>;

/** 📊️ The promotion state an agent reads: the sealed snapshot, the last attempt with its typed reason and how many live files differ from the sealed tree (with up to `exampleLimit` paths).
 * @see ./🧬️schema/🔣️.json */
export type SealedStatusViewV1=Readonly<{sealed:Readonly<{digest:string;files:number;promotedAtMs:number}>|null;attempt:Readonly<{atMs:number;outcome:"promoted"|"not-promoted";reason:string;digest:string;blockedLocation?:SealedBlockedLocationV1}>|null;drift:Readonly<{count:number;examples:readonly string[]}>}>;

const hexDigest=/^[a-f0-9]{64}$/u;
type AttemptEntryV1=Readonly<{entry?:unknown;digest?:unknown;outcome?:unknown;blockedLocation?:unknown}>;

/** 📍️ The location a blocked attempt proves: only a verified rollback of the door whose retained door and blocked member are still the stored pointers, and a closed, portable location of the blocked member. Pure.
 * @see ./blocked.ts */
export function sealedBlockedLocationOfFactsV1(facts:SealedStatusFactsV1):SealedBlockedLocationV1|undefined{
 const attempt=facts.attempt;
 if(attempt===null||attempt.verdict!=="rollback"||attempt.reason!=="blocked"||!Array.isArray(attempt.entries)||attempt.entries.length===0)return undefined;
 const entries=attempt.entries as readonly AttemptEntryV1[],door=entries[0]!,retained=attempt.blockedAgainst;
 if(door.entry!==attempt.entry||door.digest!==attempt.digest||typeof retained!=="string"||door.outcome!=="staged"&&retained!==door.digest)return undefined;
 const blocked=entries.find(row=>row.outcome==="blocked");
 if(blocked===undefined)return undefined;
 for(const[row,digest]of[[door,retained],[blocked,blocked.digest]]as const)if(typeof digest!=="string"||!hexDigest.test(digest)||!facts.pointers.some(pointer=>pointer.entry===row.entry&&pointer.digest===digest))return undefined;
 return sealedBlockedLocationOfV1(blocked.blockedLocation);
}

/** 🧮️ Decides the view from the facts: the snapshot of the door (the newest pointer when no door record exists), the outcome of the last attempt and the sorted distinct differing paths. Pure.
 * @see ./🧪️tests/🐍️.py */
export function sealedStatusViewV1(facts:SealedStatusFactsV1):SealedStatusViewV1{
 const doors=facts.pointers.filter(row=>row.door),pool=doors.length>0?doors:facts.pointers,newest=[...pool].sort((left,right)=>right.promotedAtMs-left.promotedAtMs||left.entry.localeCompare(right.entry))[0],paths=[...new Set(facts.changed)].sort(),location=sealedBlockedLocationOfFactsV1(facts);
 return Object.freeze({
  sealed:newest===undefined?null:Object.freeze({digest:newest.digest,files:newest.files,promotedAtMs:newest.promotedAtMs}),
  attempt:facts.attempt===null?null:Object.freeze({atMs:facts.attempt.atMs,outcome:facts.attempt.verdict==="commit"?"promoted" as const:"not-promoted" as const,reason:facts.attempt.reason,digest:facts.attempt.digest,...location===undefined?{}:{blockedLocation:location}}),
  drift:Object.freeze({count:paths.length,examples:Object.freeze(paths.slice(0,P.exampleLimit))})
 });
}

const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(whole,name:string)=>values[name]===undefined?whole:String(values[name]));
const ageOf=(language:"en"|"de",milliseconds:number):string=>{
 const seconds=Math.max(0,Math.floor(milliseconds/1000)),words=T[language].age;
 return seconds<60?fill(words.second,{count:seconds}):seconds<3600?fill(words.minute,{count:Math.floor(seconds/60)}):seconds<86400?fill(words.hour,{count:Math.floor(seconds/3600)}):fill(words.day,{count:Math.floor(seconds/86400)});
};

/** 🗣️ The status lines of a view in one language: the sealed snapshot, the last attempt with its reason, the number of differing live files and their example paths. Pure.
 * @see ./🧬️schema/🔣️.json */
export function formatSealedStatusV1(language:"en"|"de",view:SealedStatusViewV1,nowMs:number):readonly string[]{
 const text=T[language],lines:string[]=[];
 lines.push(view.sealed===null?text.sealedNone:fill(text.sealed,{digest:view.sealed.digest.slice(0,P.digestCharacters),files:view.sealed.files,age:ageOf(language,nowMs-view.sealed.promotedAtMs)}));
 lines.push(view.attempt===null?text.attemptNone:fill(view.attempt.outcome==="promoted"?text.attemptPromoted:text.attemptNotPromoted,{age:ageOf(language,nowMs-view.attempt.atMs),reason:view.attempt.reason,label:(text.reasons as Readonly<Record<string,string>>)[view.attempt.reason]??view.attempt.reason}));
 if(view.attempt?.blockedLocation!==undefined)lines.push(fill(view.attempt.blockedLocation.column?text.blockedAtColumn:text.blockedAt,view.attempt.blockedLocation));
 if(view.drift.count===0)lines.push(text.driftNone);
 else{lines.push(fill(text.drift,{count:view.drift.count}));for(const path of view.drift.examples)lines.push(fill(text.driftExample,{path}));if(view.drift.count>view.drift.examples.length)lines.push(fill(text.driftMore,{more:view.drift.count-view.drift.examples.length}));}
 return Object.freeze(lines);
}

const parse=(path:string):unknown=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return undefined;}};

/** 📜️ The last whole line of a record file, read from its tail only (a record grows for ever). */
export function lastRecordLineV1(path:string,bytes:number=P.recordTailBytes):string|undefined{
 let descriptor:number|undefined;
 try{
  descriptor=openSync(path,"r");const size=fstatSync(descriptor).size,length=Math.min(size,bytes),buffer=Buffer.alloc(length);readSync(descriptor,buffer,0,length,size-length);
  const lines=buffer.toString("utf8").split("\n").filter(line=>line.trim()!=="");
  return length<size?lines.slice(1).at(-1):lines.at(-1);
 }catch{return undefined;}finally{if(descriptor!==undefined)try{closeSync(descriptor);}catch{}}
}

/** 🔭️ Reads the facts of a workspace store: every pointer, the newest attempt of the verification record and, per pointer, the live paths whose stat stamp differs and whose bytes differ (the stored receipt trees decide; no tree is walked and a file is hashed only when its stamp changed).
 * @see sealedTreeDriftV1 */
export function readSealedStatusFactsV1(workspace:string,policy:SealedPolicyV1=sealedPolicyV1,environment:Readonly<Record<string,string|undefined>>=process.env):SealedStatusFactsV1{
 const store=sealedStoreDirectoryV1(workspace,policy),pointers:SealedStatusFactsV1["pointers"][number][]=[],changed:string[]=[];let attempt:SealedStatusFactsV1["attempt"]=null,names:string[]=[];const session=sealedDriftSessionV1();
 try{names=readdirSync(store);}catch{}
 for(const name of names){
  const pointer=sealedPointerOfV1(parse(join(store,name,P.pointerFile)));if(pointer===undefined)continue;
  const entry=sealedEntryOfV1(workspace,pointer.entry,policy),line=lastRecordLineV1(join(entry.directory,P.verificationFile));
  let door=false;
  if(line!==undefined)try{
   const record=JSON.parse(line) as {atMs?:unknown;digest?:unknown;verdict?:unknown;reason?:unknown;entries?:unknown;blockedAgainst?:unknown};door=true;
   if(typeof record.atMs==="number"&&typeof record.digest==="string"&&(record.verdict==="commit"||record.verdict==="rollback")&&typeof record.reason==="string"&&(attempt===null||record.atMs>attempt.atMs))attempt={atMs:record.atMs,verdict:record.verdict,reason:record.reason,digest:record.digest,entry:entry.directory===join(store,name)?pointer.entry:null,entries:record.entries,blockedAgainst:record.blockedAgainst};
  }catch{}
  pointers.push({entry:pointer.entry,digest:pointer.digest,files:pointer.files,promotedAtMs:pointer.promotedAtMs,door});
  const tree=readSealedReceiptV1(entry,pointer.digest)?.tree;
  if(tree!==null&&tree!==undefined)changed.push(...sealedTreeDriftV1(resolve(workspace),tree,policy,environment,session).changed);
 }
 return Object.freeze({pointers:Object.freeze(pointers),attempt,changed:Object.freeze(changed)});
}

/** 📊️ The promotion state of a workspace right now.
 * @see ./🧬️schema/🔣️.json */
export const readSealedStatusV1=(workspace:string,policy:SealedPolicyV1=sealedPolicyV1,environment:Readonly<Record<string,string|undefined>>=process.env):SealedStatusViewV1=>sealedStatusViewV1(readSealedStatusFactsV1(workspace,policy,environment));

/** 🧭️ The workspace a status belongs to: the first directory from `start` upwards that holds the sealed store, or `undefined` when none does within `levels` parents. */
export function sealedWorkspaceOfV1(start:string,policy:SealedPolicyV1=sealedPolicyV1,levels:number=12):string|undefined{
 let current=resolve(start);
 for(let level=0;level<=levels;level++){if(existsSync(sealedStoreDirectoryV1(current,policy)))return current;const parent=dirname(current);if(parent===current)break;current=parent;}
 return undefined;
}
