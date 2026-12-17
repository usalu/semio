import {chmodSync,existsSync,lstatSync,mkdirSync,readdirSync,readFileSync,readlinkSync,realpathSync,renameSync,rmSync,rmdirSync,statSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {processPidExistsV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {readFreeSpaceV1} from "../../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";
import {processTableSnapshot} from "../../../../🏃️process/📋️process-table/🟦️.ts";
import {readConcurrentPointersV1,writeConcurrentPointerV1} from "../🚦️concurrent/💾️storage/🟦️.ts";
import {sealConcurrentPointerV1} from "../🚦️concurrent/🟦️.ts";
import {dependencyBindingsNeutralV1,dependencyConsumerIdV1,dependencyGenerationProvidersV1,pruneDeadDependencyConsumersV1,readDependencyConsumerPinsV1,readDependencyConsumersV1,resolveDependencyBindingsV1,unbindDependencyLinksV1,type DependencyBindingV1} from "../🔗️consumers/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ♻️ The closed rules of the collection: where holds and generations live, how long a superseded, retained or unfinished generation rests before it may go, the free fraction of the image below which the rest shrinks to nothing, and how many entries one removal batch deletes. */
export const dependencyGenerationCollectionPolicyV1=schema.$defs.Policy.const;
const policy=dependencyGenerationCollectionPolicyV1,KEY=new RegExp(schema.$defs.Key.pattern,"u"),TOMBSTONE=new RegExp(schema.$defs.Tombstone.pattern,"u");
export type DependencyGenerationFactV1=Readonly<{key:string;ready:boolean;ageSeconds:number}>;
export type DependencyGenerationRetainedV1=Readonly<{key:string;retiredSeconds:number;newest:boolean}>;
export type DependencyGenerationPlanV1=Readonly<{generations:readonly DependencyGenerationFactV1[];current:readonly string[];retained:readonly DependencyGenerationRetainedV1[];held:readonly string[];bound:readonly string[];pressure:boolean}>;
export type DependencyGenerationRetirementV1=Readonly<{key:string;reason:"superseded"|"unfinished"}>;

/** 🧭️ Decides which generations may be retired: never one a pointer names as current, a live process holds, a live process runs from (its command line names the directory) or a checkout binds; a generation a pointer retains rests its retention (the retained grace, the rollback time for the newest of its scope), an unreferenced finished one the superseded grace, an unfinished one of a dead build the unfinished grace; under pressure (the image is nearly full of bytes or of inodes) every finished one is due at once and every unfinished one after the short pressure grace except the newest unfinished one, which the next attempt resumes. Pure; the Python oracle of the tests agrees. */
export function planDependencyGenerationRetirementV1(input:DependencyGenerationPlanV1):readonly DependencyGenerationRetirementV1[]{
 const current=new Set(input.current),held=new Set(input.held),bound=new Set(input.bound),retained=new Map(input.retained.map(row=>[row.key,row]));
 const resumed=input.generations.filter(row=>!row.ready).sort((left,right)=>left.ageSeconds-right.ageSeconds||(left.key<right.key?-1:1))[0]?.key;
 const due=(row:DependencyGenerationFactV1):boolean=>{
  const kept=retained.get(row.key);
  if(kept!==undefined)return kept.retiredSeconds>=(input.pressure?0:kept.newest?policy.rollbackSeconds:policy.retainedGraceSeconds);
  if(!row.ready&&input.pressure&&row.key!==resumed)return row.ageSeconds>=policy.unfinishedPressureGraceSeconds;
  return row.ageSeconds>=(row.ready?input.pressure?0:policy.supersededGraceSeconds:policy.unfinishedGraceSeconds);
 };
 return input.generations.filter(row=>!current.has(row.key)&&!held.has(row.key)&&!bound.has(row.key)&&due(row)).map(row=>({key:row.key,reason:row.ready?"superseded" as const:"unfinished" as const})).sort((left,right)=>left.key<right.key?-1:left.key>right.key?1:0);
}

const processAlive=(pid:number):boolean=>processPidExistsV1(pid);
const announced=new Set<string>();

/** 🤝️ Records that this process uses the given generations: one small file per generation and process in the hold directory of the store, removed when the process ends and ignored once its process is gone. Best effort, never throws: a hold that cannot be written only means the generation may be retired earlier than ideal, and the grace period still protects fresh ones. */
export function holdDependencyGenerationsV1(storeRoot:string,keys:readonly string[],pid:number=process.pid,now:()=>number=Date.now):void{
 try{
  const directory=join(storeRoot,policy.holdDirectory);
  for(const key of keys){
   if(!KEY.test(key)||announced.has(storeRoot+"\0"+key))continue;
   mkdirSync(directory,{recursive:true});
   const file=join(directory,key+"."+pid+".json");
   writeFileSync(file+".tmp",JSON.stringify({version:1,purpose:"dependency-generation-hold",generation:key,pid,atMs:now()}));renameSync(file+".tmp",file);
   announced.add(storeRoot+"\0"+key);
   process.once("exit",()=>{try{unlinkSync(file);}catch{}});
  }
 }catch{}
}

/** 👁️ The generations that a live process holds; dead holds are removed unless the caller requests a read-only observation. */
export function readHeldDependencyGenerationsV1(storeRoot:string,alive:(pid:number)=>boolean=processAlive,readOnly:boolean=false):readonly string[]{
 const directory=join(storeRoot,policy.holdDirectory),held=new Set<string>();
 let names:string[]=[];try{names=readdirSync(directory);}catch{return[];}
 for(const name of names){
  const match=/^([a-f0-9]{20})\.(\d+)\.json$/u.exec(name);if(!match)continue;
  if(alive(Number(match[2])))held.add(match[1]!);else if(!readOnly)try{unlinkSync(join(directory,name));}catch{}
 }
 return[...held].sort();
}

/** 📌️ What the pointers say: the generations that a scope names as current and, per retired generation, the seconds since it was retired and whether it is the newest retired one of its scope (a row without a time counts as retired now); `undefined` when no pointer is readable, because then nothing is known to be unused. */
export function readDependencyPointersV1(storeRoot:string,nowMs:number=Date.now()):Readonly<{current:readonly string[];retained:readonly DependencyGenerationRetainedV1[]}>|undefined{
 const directory=join(storeRoot,policy.pointerDirectory),current=new Set<string>(),retiredAt=new Map<string,number>(),newest=new Set<string>();
 let names:string[]=[];try{names=readdirSync(directory).filter(name=>name.endsWith(".pointer.json"));}catch{return undefined;}
 if(names.length===0)return undefined;
 for(const name of names){
  let pointer:{generation?:unknown;retired?:unknown};try{pointer=JSON.parse(readFileSync(join(directory,name),"utf8"));}catch{return undefined;}
  if(typeof pointer.generation!=="string"||pointer.generation.length<20)return undefined;
  current.add(pointer.generation.slice(0,20));
  let latest:{key:string;atMs:number}|undefined;
  for(const row of Array.isArray(pointer.retired)?pointer.retired:[]){
   const id=typeof row==="string"?row:(row as {generation?:unknown})?.generation,at=(row as {atMs?:unknown})?.atMs;
   if(typeof id!=="string"||id.length<20)continue;
   const key=id.slice(0,20),atMs=typeof at==="number"&&Number.isFinite(at)?at:nowMs;
   retiredAt.set(key,Math.max(retiredAt.get(key)??0,atMs));
   if(latest===undefined||atMs>=latest.atMs)latest={key,atMs};
  }
  if(latest!==undefined)newest.add(latest.key);
 }
 const retained=[...retiredAt].filter(([key])=>!current.has(key)).map(([key,atMs])=>({key,retiredSeconds:Math.max(0,Math.floor((nowMs-atMs)/1000)),newest:newest.has(key)})).sort((left,right)=>left.key<right.key?-1:left.key>right.key?1:0);
 return{current:[...current].sort(),retained};
}

/** 🔗️ What binds the generations of the store: the consumer registry (every checkout or snapshot lane root names the generations it links, and whatever its links resolve into right now, so a stage that took no hold keeps what a consumer runs on), plus every ready generation whose receipt is not rooted at the neutral consumer root (an older shape that no registry covers is kept, never judged). `bound` is both together, `consumers` only what registered consumers pin, `dead` the consumers whose root is gone. `undefined` when a record cannot be read, because then nothing is known to be unbound.
 * @see ../🔗️consumers/🟦️.ts */
export function readDependencyBindingFactsV1(storeRoot:string):Readonly<{bound:readonly string[];consumers:readonly string[];dead:readonly string[]}>|undefined{
 const pins=readDependencyConsumerPinsV1(storeRoot);
 if(pins===undefined)return undefined;
 const generations=join(storeRoot,policy.generationDirectory),bound=new Set(pins.bound);
 let names:string[]=[];try{names=readdirSync(generations,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&KEY.test(entry.name)).map(entry=>entry.name);}catch{return{bound:pins.bound,consumers:pins.bound,dead:pins.dead};}
 for(const name of names){
  let rows:unknown;
  try{rows=(JSON.parse(readFileSync(join(generations,name,policy.readyMarker),"utf8")) as {bindings?:unknown}).bindings;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;return undefined;}
  if(rows===undefined)continue;
  if(!Array.isArray(rows))return undefined;
  if(rows.length>0&&!dependencyBindingsNeutralV1(rows as DependencyBindingV1[],storeRoot))bound.add(name);
 }
 return{bound:[...bound].sort(),consumers:pins.bound,dead:pins.dead};
}

/** 🔗️ The generations that something binds, `undefined` when that cannot be told. */
export function readBoundDependencyGenerationsV1(storeRoot:string):readonly string[]|undefined{return readDependencyBindingFactsV1(storeRoot)?.bound;}

export type DependencyDeadGenerationV1=Readonly<{key:string;scope:string;replacement:string;replacementKey:string}>;

/** 🪦️ The ready generations that no registered consumer binds any more (the checkouts or snapshot lanes they were built for are gone or moved on) while a registered consumer binds another ready generation of the same scope: nothing can use them again, whatever a pointer still says, because the next synchronization of that scope publishes the bound one. Receipts of an older shape are neither dead nor siblings. `consumers` is what `readDependencyBindingFactsV1` found registered consumers pin. */
export function readDeadDependencyGenerationsV1(storeRoot:string,consumers:readonly string[]):readonly DependencyDeadGenerationV1[]{
 const generations=join(storeRoot,policy.generationDirectory),pinned=new Set(consumers),rows:{key:string;scope:string;generation:string;atMs:number}[]=[];
 let names:string[]=[];try{names=readdirSync(generations,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&KEY.test(entry.name)).map(entry=>entry.name);}catch{return[];}
 for(const key of names){
  const file=join(generations,key,policy.readyMarker);
  try{
   const receipt=JSON.parse(readFileSync(file,"utf8")) as {scope?:unknown;generation?:unknown;bindings?:unknown};
   if(typeof receipt.scope!=="string"||typeof receipt.generation!=="string"||!receipt.generation.startsWith(key)||!Array.isArray(receipt.bindings)||!dependencyBindingsNeutralV1(receipt.bindings as DependencyBindingV1[],storeRoot))continue;
   rows.push({key,scope:receipt.scope,generation:receipt.generation,atMs:statSync(file).mtimeMs});
  }catch{}
 }
 return rows.filter(row=>!pinned.has(row.key)).flatMap(row=>{
  const sibling=rows.filter(other=>other.scope===row.scope&&other.key!==row.key&&pinned.has(other.key)).sort((left,right)=>right.atMs-left.atMs||(left.key<right.key?-1:1))[0];
  return sibling===undefined?[]:[{key:row.key,scope:row.scope,replacement:sibling.generation,replacementKey:sibling.key}];
 }).sort((left,right)=>left.key<right.key?-1:left.key>right.key?1:0);
}

/** 🧭️ Points every scope whose pointer names a dead generation at the live generation that replaces it, the way the next synchronization of that scope would; the dead one becomes an ordinary retired generation. Returns the repointed scopes; best effort, an unwritable pointer stays and keeps its generation current. */
export function repointDeadDependencyGenerationsV1(storeRoot:string,dead:readonly DependencyDeadGenerationV1[],now:number=Date.now()):readonly string[]{
 const repointed:string[]=[];
 for(const pointer of readConcurrentPointersV1(storeRoot)){
  const row=dead.find(candidate=>candidate.scope===pointer.scope&&pointer.generation.startsWith(candidate.key));
  if(row===undefined)continue;
  try{writeConcurrentPointerV1(storeRoot,sealConcurrentPointerV1(pointer,pointer.scope,row.replacement,now,pointer.bytes));repointed.push(pointer.scope);}catch{}
 }
 return repointed.sort();
}

/** 🕰️ When anything directly inside a generation changed last: an install writes into its top-level entries long before the directory itself changes. */
const newestChangeMs=(path:string):number=>{
 let newest=statSync(path).mtimeMs;
 try{for(const entry of readdirSync(path)){try{newest=Math.max(newest,lstatSync(join(path,entry)).mtimeMs);}catch{}}}catch{}
 return newest;
};

/** 🌡️ The free fraction of the volume that holds the store, 1 when it cannot be measured (unknown is never pressure). */
const volumeFreeFraction=(root:string):number=>{
 const facts=readFreeSpaceV1(root,{nearest:true});
 if(!facts.known)return 1;
 const bytes=facts.totalBytes!==undefined&&facts.totalBytes>0?facts.availableBytes/facts.totalBytes:1,inodes=facts.freeInodes!==null&&facts.totalInodes!==undefined&&facts.totalInodes>0?facts.freeInodes/facts.totalInodes:1;
 return Math.min(bytes,inodes);
};

export type DependencyGenerationCollectionPlanV1=Readonly<{retire:readonly DependencyGenerationRetirementV1[];dead:readonly DependencyDeadGenerationV1[];deadConsumers?:readonly string[];tombstones:readonly string[];kept:number;pressure:boolean;refused?:string}>;
export type DependencyGenerationPlanOptionsV1=Readonly<{now?:()=>number;alive?:(pid:number)=>boolean;commands?:()=>readonly string[]|undefined;only?:ReadonlySet<string>;freeFraction?:()=>number;readOnly?:boolean}>;

/** 🔭️ The generations that a live process runs from: the keys whose directory a command line of the process table names (any separator, any case), so a server started from an installed `node_modules` by any tool keeps it without having announced a hold; `undefined` when the table cannot be read, because then nothing is known to be unused. */
export function dependencyGenerationsInUseV1(keys:readonly string[],commands:()=>readonly string[]|undefined=()=>processTableSnapshot()?.map(row=>row.command)):ReadonlySet<string>|undefined{
 if(keys.length===0)return new Set();
 const rows=commands();if(rows===undefined)return undefined;
 const text=rows.join(" ").split("\\").join("/").toLowerCase(),marker="/"+policy.generationDirectory+"/";
 return new Set(keys.filter(key=>new RegExp(marker+key+"(?![a-f0-9])","u").test(text)));
}

/** 🤝️ Removes from the retirements every generation that a generation which stays links into, transitively (a link of a current, held, bound or not yet due generation, through scope folders too, must never be left dangling by the collection of its provider). */
function keepProviderGenerationsV1(storeRoot:string,entries:readonly string[],retire:readonly DependencyGenerationRetirementV1[]):readonly DependencyGenerationRetirementV1[]{
 const doomed=new Set(retire.map(row=>row.key)),pending=entries.filter(key=>!doomed.has(key));
 while(pending.length)for(const provider of dependencyGenerationProvidersV1(storeRoot,pending.pop()!))if(doomed.delete(provider))pending.push(provider);
 return retire.filter(row=>doomed.has(row.key));
}

/** 🗺️ Plans one collection, optionally preserving dead holds for a read-only observation. Refuses when pointers, bindings or the process table cannot prove a candidate unused. */
export function planDependencyGenerationCollectionV1(storeRoot:string,options:DependencyGenerationPlanOptionsV1={}):DependencyGenerationCollectionPlanV1{
 const now=(options.now??Date.now)(),generations=join(storeRoot,policy.generationDirectory),pressure=(options.freeFraction??(()=>volumeFreeFraction(storeRoot)))()<policy.pressureFreeFraction;
 let entries:string[]=[],tombstones:string[]=[];
 try{const rows=readdirSync(generations,{withFileTypes:true}).filter(entry=>entry.isDirectory());entries=rows.map(entry=>entry.name).filter(name=>KEY.test(name));tombstones=rows.map(entry=>entry.name).filter(name=>TOMBSTONE.test(name)).map(name=>name.slice(policy.tombstonePrefix.length)).sort();}catch{return{retire:[],dead:[],tombstones:[],kept:0,pressure};}
 const pointers=readDependencyPointersV1(storeRoot,now);
 if(pointers===undefined)return{retire:[],dead:[],tombstones,kept:0,pressure,refused:"no readable dependency pointer"};
 const facts0=readDependencyBindingFactsV1(storeRoot);
 if(facts0===undefined)return{retire:[],dead:[],tombstones,kept:0,pressure,refused:"no readable dependency binding record"};
 const bound=facts0.bound,dead=readDeadDependencyGenerationsV1(storeRoot,facts0.consumers),deadKeys=new Set(dead.map(row=>row.key)),facts:DependencyGenerationFactV1[]=[];
 for(const key of entries){
  let mtime:number;try{mtime=newestChangeMs(join(generations,key));}catch{continue;}
  facts.push({key,ready:existsSync(join(generations,key,policy.readyMarker)),ageSeconds:deadKeys.has(key)?Number.MAX_SAFE_INTEGER:Math.max(0,Math.floor((now-mtime)/1000))});
 }
 const held=readHeldDependencyGenerationsV1(storeRoot,options.alive,options.readOnly===true),due=planDependencyGenerationRetirementV1({generations:facts,current:pointers.current.filter(key=>!deadKeys.has(key)),retained:pointers.retained.filter(row=>!deadKeys.has(row.key)),held,bound,pressure}),used=dependencyGenerationsInUseV1(due.map(row=>row.key),options.commands);
 if(used===undefined)return{retire:[],dead:[],tombstones,kept:facts.length,pressure,refused:"no readable process table"};
 const all=keepProviderGenerationsV1(storeRoot,entries,due.filter(row=>!used.has(row.key))),retire=all.filter(row=>options.only===undefined||options.only.has(row.key));
 return{retire,dead:dead.filter(row=>retire.some(item=>item.key===row.key)),deadConsumers:facts0.dead,tombstones,kept:facts.length-retire.length,pressure};
}

/** 🔎️ Inspects candidates without altering holds; pin leases are not acquired and must be checked by the owner at collection time. */
export function inspectDependencyGenerationCollectionV1(storeRoot:string,options:DependencyGenerationPlanOptionsV1={}):Readonly<{version:1;mode:"read-only";pinStatus:"unverified";candidates:readonly DependencyGenerationRetirementV1[];tombstones:readonly string[];kept:number;pressure:boolean;refused?:string}>{
 const plan=planDependencyGenerationCollectionV1(storeRoot,{...options,readOnly:true});
 return{version:1,mode:"read-only",pinStatus:"unverified",candidates:plan.retire,tombstones:plan.tombstones,kept:plan.kept,pressure:plan.pressure,...plan.refused===undefined?{}:{refused:plan.refused}};
}

export type DependencyGenerationProgressV1=Readonly<{key:string;phase:"finishing"|"retiring";entries:number;done:number;total:number}>;
export type DependencyGenerationCollectionOptionsV1=DependencyGenerationPlanOptionsV1&Readonly<{dryRun:boolean;signal?:AbortSignal;batchEntries?:number;maximumMilliseconds?:number;clock?:()=>number;progress?:(row:DependencyGenerationProgressV1)=>void|Promise<void>}>;
export type DependencyGenerationCollectionResultV1=Readonly<{retired:readonly DependencyGenerationRetirementV1[];finished:readonly string[];kept:number;entries:number;pressure:boolean;more:boolean;refused?:string}>;

const budgetSpent=Symbol("dependency generation collection budget");

/** 🧺️ Removes one directory tree in batches of `batch` entries: after every batch it lets the process breathe, reports the entries removed so far and checks cancellation and the time budget, so a tree of any size is removed without one long block. What is left after an interruption is simply the rest of the tree, the cursor of the next run. A directory that is not writable is opened first; an entry that is gone is fine. Returns the entries removed by this call. */
async function removeTreePagedV1(path:string,batch:number,tick:(removed:number)=>Promise<void>):Promise<number>{
 let removed=0;
 const gone=(error:unknown)=>(error as NodeJS.ErrnoException)?.code==="ENOENT",count=async():Promise<void>=>{if(++removed%batch===0)await tick(removed);};
 const walk=async(directory:string):Promise<void>=>{
  let rows:import("node:fs").Dirent[];
  try{if((lstatSync(directory).mode&0o700)!==0o700)chmodSync(directory,0o700);rows=readdirSync(directory,{withFileTypes:true});}catch(error){if(gone(error))return;throw error;}
  for(const row of rows){
   const child=join(directory,row.name);
   if(row.isDirectory())await walk(child);else try{unlinkSync(child);await count();}catch(error){if(!gone(error))throw error;}
  }
  try{rmdirSync(directory);await count();}catch(error){if(!gone(error))throw error;}
 };
 await walk(path);
 return removed;
}

/** 🪦️ Forgets the consumers whose root is gone, repoints the scopes of the planned dead generations before anything is removed and keeps every generation that a pointer still names (the repointing failed) out of the plan. A dry run changes nothing. */
function settleDeadDependencyGenerationsV1(storeRoot:string,plan:DependencyGenerationCollectionPlanV1,dryRun:boolean):DependencyGenerationCollectionPlanV1{
 if(dryRun)return plan;
 pruneDeadDependencyConsumersV1(storeRoot,plan.deadConsumers??[]);
 if(plan.dead.length===0)return plan;
 repointDeadDependencyGenerationsV1(storeRoot,plan.dead);
 const current=new Set(readDependencyPointersV1(storeRoot)?.current??plan.dead.map(row=>row.key)),retire=plan.retire.filter(row=>!current.has(row.key));
 return{...plan,retire,kept:plan.kept+plan.retire.length-retire.length};
}

/** 🧹️ Retires what `planDependencyGenerationCollectionV1` names, even while other processes use the store, in bounded batches: first the tombstones of earlier interrupted removals, then every planned generation, which is renamed to its tombstone after its ready marker went (so a crash leaves a tombstone that the next run finishes, never a half-removed generation under its name) and removed batch by batch. Reports progress per batch, stops at the signal (throws) or at the time budget (`more` is true, the tombstone stays), and never gives up on a store because it is large: any number of generations and entries is paged through. A failing removal leaves its tombstone and the next generation goes on. */
export async function collectDependencyGenerationsV1(storeRoot:string,options:DependencyGenerationCollectionOptionsV1):Promise<DependencyGenerationCollectionResultV1>{
 const generations=join(storeRoot,policy.generationDirectory),plan=settleDeadDependencyGenerationsV1(storeRoot,planDependencyGenerationCollectionV1(storeRoot,{...options,readOnly:options.dryRun}),options.dryRun),batch=Math.max(1,options.batchEntries??policy.batchEntries),clock=options.clock??(()=>performance.now()),started=clock(),total=plan.tombstones.length+plan.retire.length,retired:DependencyGenerationRetirementV1[]=[],finished:string[]=[];
 let entries=0,more=false,done=0;
 const base={kept:plan.kept,pressure:plan.pressure,...plan.refused===undefined?{}:{refused:plan.refused}};
 if(options.dryRun)return{retired:plan.retire,finished:plan.tombstones,entries:0,more:false,...base};
 const remove=async(key:string,phase:"finishing"|"retiring"):Promise<boolean>=>{
  const tombstone=join(generations,policy.tombstonePrefix+key);
  try{
   const removed=await removeTreePagedV1(tombstone,batch,async count=>{
    options.signal?.throwIfAborted();
    await options.progress?.({key,phase,entries:entries+count,done,total});
    await new Promise<void>(accept=>setImmediate(accept));
    options.signal?.throwIfAborted();
    if(options.maximumMilliseconds!==undefined&&clock()-started>=options.maximumMilliseconds)throw budgetSpent;
   });
   entries+=removed;await options.progress?.({key,phase,entries,done:done+1,total});return true;
  }catch(error){
   if(error===budgetSpent){more=true;return false;}
   if(options.signal?.aborted)throw error;
   return false;
  }
 };
 for(const key of plan.tombstones){
  if(more)break;
  if(await remove(key,"finishing"))finished.push(key);
  done++;
 }
 for(const row of plan.retire){
  if(more)break;
  options.signal?.throwIfAborted();
  const path=join(generations,row.key),tombstone=join(generations,policy.tombstonePrefix+row.key);
  try{
   if(!lstatSync(path).isDirectory())continue;
   try{unlinkSync(join(path,policy.readyMarker));}catch{}
   renameSync(path,tombstone);
  }catch{done++;continue;}
  if(await remove(row.key,"retiring"))retired.push(row);
  done++;
 }
 return{retired,finished,entries,more,...base,kept:plan.kept+plan.retire.length-retired.length};
}

export type DependencyGenerationPinV1=Readonly<{release:()=>void}>;

/** 📌️ Collects like `collectDependencyGenerationsV1` but only what it can pin exclusively: every candidate is first claimed through the shared pin leases that readers and producers of any binary hold, a candidate that a live pin holds is kept, and an unreadable lease registry (the claim throws) releases everything and retires nothing (the tombstones are still finished: nobody can pin what is already retired). `acquire` returns the exclusive pin, or `null` while a reader holds it. The pins stay held during the removal and are released afterwards. */
export async function collectUnpinnedDependencyGenerationsV1(storeRoot:string,options:DependencyGenerationCollectionOptionsV1&Readonly<{acquire:(key:string)=>Promise<DependencyGenerationPinV1|null>}>):Promise<DependencyGenerationCollectionResultV1>{
 const base=planDependencyGenerationCollectionV1(storeRoot,{...options,readOnly:options.dryRun});
 if(base.refused!==undefined||options.dryRun)return collectDependencyGenerationsV1(storeRoot,options);
 const pins=new Map<string,DependencyGenerationPinV1>(),release=()=>{for(const pin of pins.values())try{pin.release();}catch{}pins.clear();};
 try{
  for(const row of base.retire){options.signal?.throwIfAborted();let pin:DependencyGenerationPinV1|null;try{pin=await options.acquire(row.key);}catch{release();return{...await collectDependencyGenerationsV1(storeRoot,{...options,only:new Set()}),refused:"no readable dependency pin lease registry"};}if(pin!==null)pins.set(row.key,pin);}
  const result=await collectDependencyGenerationsV1(storeRoot,{...options,only:new Set(pins.keys())});
  return result;
 }finally{release();}
}

/** 🕳️ Names the first visible entry of a bound `node_modules` directory that does not resolve (a link whose target is gone), or `undefined` when every one resolves: a cheap physical walk, bounded to `maximumEntries` entries, that looks at the top-level entries and at the children of scope folders (`@types/react-dom`) and that no receipt or hash may replace. Hidden entries (`.bin`, `.cache`) are not part of the resolution contract. */
export function danglingDependencyEntryV1(directory:string,maximumEntries:number=1<<16):string|undefined{
 let budget=maximumEntries;
 const gone=(path:string):boolean=>{budget--;try{statSync(path);return false;}catch{return true;}};
 for(const name of readdirSync(directory).sort()){
  if(name.startsWith(".")||budget<=0)continue;
  if(gone(join(directory,name)))return name;
  if(!name.startsWith("@"))continue;
  let children:string[]=[];try{children=readdirSync(join(directory,name)).sort();}catch{}
  for(const child of children)if(!child.startsWith(".")&&budget>0&&gone(join(directory,name,child)))return join(name,child);
 }
 return undefined;
}

export type DependencyOwnerLinkStateV1="correct"|"foreign"|"missing"|"wrong";
export type DependencyOwnerPartitionStateV1="ready"|"stale"|"absent";
export type DependencyOwnerLinkVerdictV1="keep"|"relink"|"install";

/** 🧭️ What one owner link of a checkout needs: a link into its partition and a real directory or file in its place stay as they are; a missing or wrong link is set again when the partition is whole and otherwise needs an install. Pure; the Python oracle of the tests agrees.
 * @see ./🧪️tests/🔗️relink.py */
export function decideDependencyOwnerLinkV1(link:DependencyOwnerLinkStateV1,partition:DependencyOwnerPartitionStateV1):DependencyOwnerLinkVerdictV1{
 return link==="correct"||link==="foreign"?"keep":partition==="ready"?"relink":"install";
}

const samePath=(left:string,right:string):boolean=>{try{return realpathSync(left)===realpathSync(right);}catch{return false;}};

/** 🔗️ Sets every owner link of a checkout that is missing or points into another generation back to the whole partition its consumer record names (symbolic link beside it, then rename, so a reader never sees the link absent), and names the scopes whose partition is absent or incomplete: those need an install. A real directory or file in place of a link is never touched. Returns the relinked links (relative to the checkout) and the scopes that need an install. */
export function relinkDependencyOwnerLinksV1(storeRoot:string,workspace:string):Readonly<{relinked:readonly string[];install:readonly string[]}>{
 const root=resolve(workspace),id=dependencyConsumerIdV1(root),rows=readDependencyConsumersV1(storeRoot).consumers.find(row=>row.id===id)?.value.rows??[],relinked:string[]=[],install=new Set<string>();
 for(const row of rows){
  let bindings:readonly DependencyBindingV1[];
  try{bindings=resolveDependencyBindingsV1((JSON.parse(readFileSync(join(storeRoot,"j",row.generation.slice(0,20),"bindings.json"),"utf8")) as {bindings:readonly DependencyBindingV1[]}).bindings,root,storeRoot);}catch{install.add(row.scope);continue;}
  for(const binding of bindings){
   const link=binding.sourceDirectory,target=binding.targetDirectory;
   const partition:DependencyOwnerPartitionStateV1=!existsSync(target)?"absent":danglingDependencyEntryV1(target)!==undefined?"stale":"ready";
   let state:DependencyOwnerLinkStateV1;
   try{const facts=lstatSync(link);state=!facts.isSymbolicLink()?"foreign":samePath(link,target)?"correct":"wrong";}catch{state="missing";}
   const verdict=decideDependencyOwnerLinkV1(state,partition);
   if(verdict==="install"){install.add(row.scope);continue;}
   if(verdict!=="relink")continue;
   const temporary=`${link}.relink-${process.pid}`;
   try{mkdirSync(dirname(link),{recursive:true});rmSync(temporary,{force:true});symlinkSync(target,temporary,"dir");renameSync(temporary,link);relinked.push(relative(root,link).split(sep).join("/"));}catch{rmSync(temporary,{force:true});install.add(row.scope);}
  }
 }
 return Object.freeze({relinked:Object.freeze(relinked.sort()),install:Object.freeze([...install].sort())});
}

/** 🩹️ Unbinds every recorded link of a checkout that resolves to a `node_modules` holding an entry that does not resolve (a provider generation that was reclaimed), so the next synchronization relinks it to a generation that is whole instead of reporting the binding ready. Returns the removed links. */
export function unbindUnresolvedDependencyLinksV1(storeRoot:string,workspace:string):readonly string[]{
 const root=resolve(workspace),id=dependencyConsumerIdV1(root),links=readDependencyConsumersV1(storeRoot).consumers.find(row=>row.id===id)?.value.rows.flatMap(row=>row.links)??[];
 return unbindDependencyLinksV1(storeRoot,root,links.filter(link=>{try{return danglingDependencyEntryV1(realpathSync(join(root,...link.split("/"))))!==undefined;}catch{return false;}}));
}

export type DependencyGenerationDiscardV1=Readonly<{receipts:number;generations:number}>;

/** 🧯️ Makes the next dependency synchronization rebuild instead of trusting what it cannot use: removes every synchronization receipt and the ready marker of each generation a pointer names as current, so the producer treats them as unfinished, resumes or rebuilds them and republishes. Used when a verified-current store still lacks the tooling compiler. Best effort, never throws. */
export function discardDependencyGenerationsV1(storeRoot:string):DependencyGenerationDiscardV1{
 let receipts=0,generations=0;
 try{const directory=join(storeRoot,"generation");for(const name of readdirSync(directory))if(name.endsWith(".sync.json")){try{unlinkSync(join(directory,name));receipts++;}catch{}}}catch{}
 try{
  const directory=join(storeRoot,policy.pointerDirectory);
  for(const name of readdirSync(directory).filter(entry=>entry.endsWith(".pointer.json"))){
   try{const pointer=JSON.parse(readFileSync(join(directory,name),"utf8")) as {generation?:unknown};if(typeof pointer.generation!=="string"||!KEY.test(pointer.generation.slice(0,20)))continue;unlinkSync(join(storeRoot,policy.generationDirectory,pointer.generation.slice(0,20),policy.readyMarker));generations++;}catch{}
  }
 }catch{}
 return{receipts,generations};
}
