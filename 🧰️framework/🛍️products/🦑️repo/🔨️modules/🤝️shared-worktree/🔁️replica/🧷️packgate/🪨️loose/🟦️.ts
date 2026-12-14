import {lstat,readdir,stat,unlink} from "node:fs/promises";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readPackNamesV1} from "../../🥾️bootstrap/🧺️packs/🟦️.ts";

/** 🪨️ How a replica drains loose objects that a kept fleet pack already holds. Schema: `../🧬️schema/🔣️.json#/definitions/LooseDrainPolicy`. */
export type LooseDrainPolicyV1=typeof schema.definitions.LooseDrainPolicy.const;
/** 🪨️ The declared drain policy. */
export const LOOSE_DRAIN_POLICY_V1:LooseDrainPolicyV1=schema.definitions.LooseDrainPolicy.const;

/** 🪣️ The token bucket of the drain. Schema: `../🧬️schema/🔣️.json#/definitions/LooseDrainBudget`. */
export type LooseDrainBudgetV1=Readonly<{credit:number;at:number}>;
/** 🧾️ What a machine knows of one pack stem. Schema: `../🧬️schema/🔣️.json#/definitions/LooseWitnessFacts`. */
export type LooseWitnessFactsV1=Readonly<{packPut:boolean;idxPut:boolean;keepPut:boolean;packLive:boolean;idxLive:boolean;packComplete:boolean;retireAuthorised:boolean}>;
/** 🧾️ What a machine knows of one pack stem that only it holds. Schema: `../🧬️schema/🔣️.json#/definitions/LocalWitnessFacts`. */
export type LocalWitnessFactsV1=Readonly<{packOnDisk:boolean;idxOnDisk:boolean;keepOnDisk:boolean;fleetHolds:boolean;retireAuthorised:boolean}>;
/** 🧾️ What the drain knows of one path. Schema: `../🧬️schema/🔣️.json#/definitions/LooseVerdictFacts`. */
export type LooseVerdictFactsV1=Readonly<{path:string;witnessed:boolean;ageMilliseconds:number;queued:boolean}>;
/** ⚖️ The verdict on one path. Schema: `../🧬️schema/🔣️.json#/definitions/LooseVerdict`. */
export type LooseVerdictV1="not-object"|"queued"|"unwitnessed"|"young"|"drain";
/** 📊️ What one drain step did. Schema: `../🧬️schema/🔣️.json#/definitions/LooseDrain`. */
export type LooseDrainV1=Readonly<{examined:number;drained:number;directories:number;cursor:number}>;
/** 🔎️ The ids the witness packs of a machine hold. */
export type LooseWitnessV1=Readonly<{stems:readonly string[];objects:number;holds:(oid:string)=>boolean}>;

const loosePattern=/^\.git\/objects\/([0-9a-f]{2})\/([0-9a-f]{38})$/u,witnessKeys=["packPut","idxPut","keepPut","packLive","idxLive","packComplete"] as const;

/** 🆔️ The object id of a loose object path of a SHA-1 repository (`.git/objects/<2 hex>/<38 hex>`); `undefined` for every other path, temporary names and SHA-256 objects included. */
export function looseObjectIdV1(path:string):string|undefined{
 const found=loosePattern.exec(path);
 return found===null?undefined:found[1]!+found[2]!;
}

/** 🪣️ A new bucket at `now`: empty, so a restarted daemon never bursts. */
export const newLooseDrainBudgetV1=(now:number):LooseDrainBudgetV1=>({credit:0,at:now});

/** 🪣️ Takes up to `wanted` unlinks at `now`: the credit grows by `ratePerMinute` per elapsed millisecond (a clock that steps back adds nothing and keeps the later time) up to `burst` whole unlinks, then every whole unlink taken costs `windowMilliseconds` of credit; integer arithmetic, so every implementation takes the same counts. */
export function takeLooseDrainV1(budget:LooseDrainBudgetV1,now:number,wanted:number,policy:LooseDrainPolicyV1=LOOSE_DRAIN_POLICY_V1):Readonly<{taken:number;budget:LooseDrainBudgetV1}>{
 const credit=Math.min(policy.burst*policy.windowMilliseconds,budget.credit+Math.max(0,now-budget.at)*policy.ratePerMinute);
 const taken=Math.max(0,Math.min(wanted,Math.floor(credit/policy.windowMilliseconds)));
 return {taken,budget:{credit:credit-taken*policy.windowMilliseconds,at:Math.max(budget.at,now)}};
}

/** 🧾️ Whether a pack may witness loose objects: a kept fleet pack (`.pack`, `.idx`, `.keep` held as puts), applied here with the size of the register, that this machine's consolidator has not authorised to retire. */
export const looseWitnessV1=(facts:LooseWitnessFactsV1):boolean=>witnessKeys.every(key=>facts[key])&&!facts.retireAuthorised;

/** 🧾️ Whether a pack that only this machine holds may absorb queued loose objects (never drain them): `.pack`, `.idx` and `.keep` on disk, no live entry of the stem in the fleet register (`looseWitnessV1` judges fleet packs), not authorised to retire. */
export const localWitnessV1=(facts:LocalWitnessFactsV1):boolean=>facts.packOnDisk&&facts.idxOnDisk&&facts.keepOnDisk&&!facts.fleetHolds&&!facts.retireAuthorised;

/** ⚖️ The verdict on one path below `.git/objects`, in the order of the schema: not-object, queued, unwitnessed, young, drain. */
export function looseVerdictV1(facts:LooseVerdictFactsV1,policy:LooseDrainPolicyV1=LOOSE_DRAIN_POLICY_V1):LooseVerdictV1{
 if(looseObjectIdV1(facts.path)===undefined)return "not-object";
 if(facts.queued)return "queued";
 if(!facts.witnessed)return "unwitnessed";
 return facts.ageMilliseconds<policy.minimumAgeMilliseconds?"young":"drain";
}

/** 🛡️ What the publish walk knows of one file it is about to put. Schema: `../🧬️schema/🔣️.json#/definitions/LoosePublishFacts`. */
export type LoosePublishFactsV1=Readonly<{path:string;held:boolean}>;
/** 🛡️ The verdict on one file before it is published. Schema: `../🧬️schema/🔣️.json#/definitions/LoosePublishVerdict`. */
export type LoosePublishVerdictV1="not-object"|"held"|"publish";
/** 🛡️ Whether a loose object file is published: never when a kept pack of this machine contains it (`held`), because the pack carries it and a loose copy of it is the echo of a restart or a repack; a new object (no pack contains it) goes out; every other path is not an object and the walk decides as for any file. */
export function loosePublishVerdictV1(facts:LoosePublishFactsV1):LoosePublishVerdictV1{
 if(looseObjectIdV1(facts.path)===undefined)return "not-object";
 return facts.held?"held":"publish";
}

type Table=NonNullable<Awaited<ReturnType<typeof readPackNamesV1>>>;
/** 🗃️ The index tables of witness packs, kept across loads while the index file is unchanged. */
export type LooseWitnessCacheV1=Map<string,Readonly<{stamp:string;table:Table}>>;
/** 🗃️ A new, empty table cache. */
export const createLooseWitnessCacheV1=():LooseWitnessCacheV1=>new Map();

const holds=(table:Table,name:Buffer):boolean=>{
 const first=name[0]!;
 let low=first===0?0:table.fanout[first-1]!,high=table.fanout[first]!;
 while(low<high){
  const middle=(low+high)>>>1,order=table.names.compare(name,0,20,middle*20,middle*20+20);
  if(order===0)return true;
  if(order>0)high=middle;else low=middle+1;
 }
 return false;
};

/** 🔎️ Loads the witness of `stems` (packs of `.git/objects/pack`) from their index files: a table is read again only when its index changed (device, inode, size, modification time), tables of other stems leave the cache, an unreadable index witnesses nothing. */
export async function loadLooseWitnessV1(worktree:string,stems:readonly string[],cache:LooseWitnessCacheV1,signal?:AbortSignal):Promise<LooseWitnessV1>{
 const tables:Table[]=[],kept:string[]=[],wanted=new Set(stems.map(stem=>join(worktree,".git","objects","pack",`${stem}.idx`)));
 for(const file of cache.keys())if(!wanted.has(file))cache.delete(file);
 for(const stem of stems){
  signal?.throwIfAborted();
  const file=join(worktree,".git","objects","pack",`${stem}.idx`),info=await stat(file,{bigint:true}).catch(()=>undefined);
  if(info===undefined){cache.delete(file);continue;}
  const stamp=[info.dev,info.ino,info.size,info.mtimeNs].join(":"),held=cache.get(file);
  const table=held?.stamp===stamp?held.table:await readPackNamesV1(file,{signal});
  if(table===undefined){cache.delete(file);continue;}
  cache.set(file,{stamp,table});tables.push(table);kept.push(stem);
 }
 return {stems:kept,objects:tables.reduce((sum,table)=>sum+table.count,0),holds:oid=>{
  if(oid.length!==40)return false;
  const name=Buffer.from(oid,"hex");
  return name.length===20&&tables.some(table=>holds(table,name));
 }};
}

/** 🎚️ The inputs of one drain step: the witness, how many unlinks the bucket granted (`take`), the fan-out directory to start with, the wall clock, which paths the replica still has queued and what to do with each path drained. */
export type LooseDrainOptionsV1=Readonly<{witness:LooseWitnessV1;take:number;cursor:number;now:number;queued:(path:string)=>boolean;drained?:(path:string)=>void;policy?:LooseDrainPolicyV1;signal?:AbortSignal}>;

/** 🪨️ One drain step: reads the fan-out directories of `.git/objects` from `cursor` on (at most all 256 once) and unlinks every loose object whose verdict is `drain` until `take` unlinks are done (a file it cannot unlink stays and is not counted); the next step starts in the directory this one stopped in. Nothing is published: the deletion of a loose object never leaves the machine (`🧷️packgate`). */
export async function drainLooseObjectsV1(worktree:string,options:LooseDrainOptionsV1):Promise<LooseDrainV1>{
 const {witness,take,now,queued,signal}=options,policy=options.policy??LOOSE_DRAIN_POLICY_V1;
 let examined=0,drained=0,directories=0,cursor=options.cursor&255;
 while(drained<take&&directories<256){
  signal?.throwIfAborted();
  const prefix=cursor.toString(16).padStart(2,"0"),directory=join(worktree,".git","objects",prefix);
  const names=await readdir(directory).catch(()=>[] as string[]);
  directories++;
  let full=false;
  for(const name of names){
   signal?.throwIfAborted();
   const path=`.git/objects/${prefix}/${name}`,oid=looseObjectIdV1(path);
   if(oid===undefined)continue;
   examined++;
   const witnessed=witness.holds(oid),waiting=queued(path);
   if(waiting||!witnessed)continue;
   const info=await lstat(join(directory,name)).catch(()=>undefined);
   if(info===undefined||!info.isFile())continue;
   if(looseVerdictV1({path,witnessed,queued:waiting,ageMilliseconds:Math.floor(now-Math.max(info.mtimeMs,info.ctimeMs))},policy)!=="drain")continue;
   if(drained>=take){full=true;break;}
   if(await unlink(join(directory,name)).then(()=>true,()=>false)){drained++;options.drained?.(path);}
  }
  if(full||drained>=take)break;
  cursor=(cursor+1)&255;
 }
 return {examined,drained,directories,cursor};
}
