import {bindCatalogV1,handleTextV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {repoErrorV1,type RepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {casPartitionBudgetV1,type CasPartitionBudgetV1,type CasPartitionV1} from "../../🗄️cas/🌡️partition/🟦️.ts";
import {readdirSync} from "node:fs";
import {join,relative} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {followAbort,withDeadline} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 📚️ The tuning of the recovery: the time one collector may take, how many consumers a refusal names, the entry budget of one size measurement, the environment variable that marks a child of the recovery and the consumers a refusal always names when they hold bytes (the image slack and the replica store). */
export type DiskRecoveryPolicyV1=Readonly<{version:1;collectorBudgetMilliseconds:number;consumerBudgetMilliseconds:number;consumerCount:number;measureEntryLimit:number;environmentChild:string;environmentDeferred:string;environmentBunCache:string;namedConsumers:readonly string[];watermark:Readonly<{intervalMilliseconds:number;cooldownMilliseconds:number;deadlineMilliseconds:number}>}>;
export const DISK_RECOVERY_POLICY_V1:DiskRecoveryPolicyV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Policy.const)));
/** 🗣️ The bilingual catalog of the recovery; its refusal renders at the command line like every other refusal. */
export const DISK_RECOVERY_TEXTS_V1=bindCatalogV1("disk-recovery",schema.definitions.Messages.const);

/** 🌐️ The language of the lines a recovery reports: one of the two, or `both` for a log that is read by whoever opens it (English, then German, joined by a slash). */
export type DiskLanguageV1="en"|"de"|"both";
/** 🗣️ One line of the recovery catalog in the language asked for. */
export function diskTextV1(key:string,language:DiskLanguageV1,values:Record<string,string|number>={}):string{
 return language==="both"?handleTextV1(DISK_RECOVERY_TEXTS_V1,key,"en",values)+" / "+handleTextV1(DISK_RECOVERY_TEXTS_V1,key,"de",values):handleTextV1(DISK_RECOVERY_TEXTS_V1,key,language,values);
}

/** 🗂️ One registered writer: who fills which root, how it is bounded, who collects it and in which order the gate frees it (`priority` ascending), whether freeing it returns bytes to the host volume at once (`relief`), and the exact command that frees it by hand; `floor` marks a derivable class outside the content stores that the volume floor frees, oldest first, before the cache store's free-space reserve is breached. */
export type DiskWriterRowV1=Readonly<{id:string;priority:number;inodeRank?:number;floor?:true;backingFloor?:true;class:"derivable"|"recoverable"|"content"|"store"|"image";relief:"host"|"image"|"none";root:string;collector:"ledger"|"bun-cache"|"cas-lru"|"staging-sweep"|"image-sweep"|"age-prune"|"log-rotate"|"native-shards"|"image-reset"|"store-compaction"|"ticket-output"|"manual";command:string;bound:Readonly<{en:string;de:string}>}>;
export const DISK_WRITERS_V1:readonly DiskWriterRowV1[]=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Writers.const)));

/** 🔌️ A registered writer bound to its collector: what it holds now and how to free it; `collect` answers the bytes it claims to have freed (the recovery trusts the volume, not the claim). */
export type DiskWriterV1=Readonly<{row:DiskWriterRowV1;root:string;measure(signal?:AbortSignal):Promise<number>|number;describe?(signal?:AbortSignal):Promise<Readonly<{root?:string;command?:string}>|undefined>;collect?(request:Readonly<{needBytes:number;inodePressure?:Readonly<{path:string;device:string;floor:number}>;signal?:AbortSignal}>):Promise<number>}>;

/** 🌡️ What the volume says: its mount, size and the bytes a writer may still use; `undefined` is "not measurable". */
export type DiskFactsV1=Pick<CasPartitionV1,"partition"|"totalBytes"|"freeBytes">;

/** 🔢️ The readiness floor and a fresh inode reading from its volume. */
type DiskInodeTargetV1=Readonly<{needed:number;free():number|null;pressure?:Readonly<{path:string;device:string;floor:number}>}>;
const inodeTargetMetV1=(target:DiskInodeTargetV1|undefined):boolean=>{
 if(target===undefined)return false;
 const free=target.free();
 return free!==null&&Number.isSafeInteger(free)&&free>=target.needed;
};

/** ✅️ Proves the registry: unique ids and priorities, a command for every writer, a collector that can run for every row the gate frees, and the manual rows last. */
export function requireDiskWritersV1(rows:readonly DiskWriterRowV1[]=DISK_WRITERS_V1):readonly DiskWriterRowV1[]{
 const ids=new Set<string>(),priorities=new Set<number>(),ranks=new Set<number>();
 for(const row of rows){
  if(ids.has(row.id)||priorities.has(row.priority))throw Error("Unique disk writer ids and priorities required / Eindeutige Plattenschreiber-Kennungen und -Prioritäten erforderlich: "+row.id);
  ids.add(row.id);priorities.add(row.priority);
  if(row.backingFloor&&(row.floor||row.class!=="derivable"||row.relief!=="host"||row.collector==="manual"))throw Error("Backing disk relief requires a bounded derivable host writer / Die Entlastung des Trägerlaufwerks erfordert einen begrenzten, ableitbaren Host-Schreiber: "+row.id);
  if(row.inodeRank!==undefined){if(ranks.has(row.inodeRank))throw Error("Unique inode ranks required / Eindeutige Inode-Ränge erforderlich: "+row.id);ranks.add(row.inodeRank);}
  if(row.command.trim()===""||row.bound.en.trim()===""||row.bound.de.trim()==="")throw Error("A command and a bound in both languages required / Ein Befehl und eine Grenze in beiden Sprachen erforderlich: "+row.id);
  if(row.collector==="manual"&&row.relief==="none")throw Error("A manual writer must say what it relieves / Ein manueller Schreiber muss sagen, was er entlastet: "+row.id);
 }
 const manual=rows.filter(row=>row.collector==="manual").map(row=>row.priority),automatic=rows.filter(row=>row.collector!=="manual").map(row=>row.priority);
 if(manual.length&&automatic.length&&Math.min(...manual)<Math.max(...automatic))throw Error("Manual writers come after every automatic one / Manuelle Schreiber folgen nach allen automatischen");
 return rows;
}

/** 🧭️ The verdict on one command: it fits with its reserve, it fits but a collection should start (below the reserve), or it must wait for a collection (below its cushion); a volume that cannot derive its budget is judged by the fixed shares of the cache store instead. */
export type DiskJudgementV1=Readonly<{action:"allow"|"collect-background"|"collect-now"|"fixed-shares";mustFreeBytes:number;targetFreeBytes:number;budget:CasPartitionBudgetV1}>;

/** 🚦️ Judges a command that declares `needBytes` against the volume: it must find `need + cushion` free to start, a collection starts while `need + reserve` is not free. Pure and deterministic; the Python oracle of the tests judges the same cases. @see ../🗄️cas/🌡️partition/🟦️.ts */
export function judgeDiskV1(facts:DiskFactsV1|undefined,needBytes:number,budget:CasPartitionBudgetV1|undefined=facts&&casPartitionBudgetV1(facts.totalBytes)):DiskJudgementV1{
 const none:CasPartitionBudgetV1=Object.freeze({derivable:false,cushionBytes:0,reserveBytes:0,hysteresisBytes:0});
 if(facts===undefined||budget===undefined||!budget.derivable)return Object.freeze({action:"fixed-shares",mustFreeBytes:0,targetFreeBytes:0,budget:budget??none});
 const mustFreeBytes=needBytes+budget.cushionBytes,targetFreeBytes=needBytes+budget.reserveBytes;
 return Object.freeze({action:facts.freeBytes<mustFreeBytes?"collect-now":facts.freeBytes<targetFreeBytes?"collect-background":"allow",mustFreeBytes,targetFreeBytes,budget});
}

/** 💰️ The disk budget of the whole machine in bytes, derived from the volume and not from a declared total: what the build system may hold is what it holds now plus what is free, never more than the volume, less the reserve that must stay free (0 on a volume that cannot derive its budget). */
export function machineDiskBudgetV1(input:Readonly<{totalBytes:number;freeBytes:number;footprintBytes:number}>):number{
 const budget=casPartitionBudgetV1(input.totalBytes);
 return budget.derivable?Math.max(0,Math.min(input.totalBytes,input.footprintBytes+input.freeBytes)-budget.reserveBytes):0;
}

/** 🧾️ One consumer a refusal names: the writer, the bytes it holds and the command that frees it. */
export type DiskConsumerV1=Readonly<{id:string;root:string;bytes:number;command:string}>;
/** 📋️ What a recovery did: the verdict, the collectors it ran with the bytes the volume gained, the volume at the end and, for a refusal, the largest remaining consumers. */
export type DiskRecoveryV1=Readonly<{verdict:"admit"|"refuse"|"fixed-shares";facts:DiskFactsV1|undefined;needBytes:number;mustFreeBytes:number;targetFreeBytes:number;steps:readonly Readonly<{id:string;freedBytes:number;freeBytes:number;failure?:string}>[];consumers:readonly DiskConsumerV1[]}>;

/** 🧹️ Frees space in the order of the registry until the command's declared need fits with its reserve: the writers that give bytes to the host volume run by priority (derivable artefacts first, then the least recently used cache objects), the volume is read again after each one and judges, a failing or too slow collector never stops the next, and cancellation stops between collectors. The command is admitted when `need + cushion` is free, and refused with the largest remaining consumers when it is not. @see ./🧬️schema/🔣️.json */
export async function recoverDiskV1(input:Readonly<{facts():DiskFactsV1|undefined;needBytes:number;writers:readonly DiskWriterV1[];language:DiskLanguageV1;report?(line:string):void;signal?:AbortSignal;budgetMilliseconds?:number}>):Promise<DiskRecoveryV1>{
 const text=(key:string,values:Record<string,string|number>)=>diskTextV1(key,input.language,values),write=input.report??(()=>undefined);
 let facts=input.facts(),judged=judgeDiskV1(facts,input.needBytes);
 const steps:Array<{id:string;freedBytes:number;freeBytes:number;failure?:string}>=[];
 const done=(verdict:DiskRecoveryV1["verdict"],consumers:readonly DiskConsumerV1[]=[]):DiskRecoveryV1=>Object.freeze({verdict,facts,needBytes:input.needBytes,mustFreeBytes:judged.mustFreeBytes,targetFreeBytes:judged.targetFreeBytes,steps:Object.freeze(steps.slice()),consumers});
 if(facts===undefined||judged.action==="fixed-shares")return done("fixed-shares");
 if(judged.action==="allow")return done("admit");
 const partition=facts.partition,sameVolume=()=>{const next=input.facts();return next?.partition===partition?next:undefined;};
 facts=(await collectInOrderV1({facts:sameVolume,current:facts,targetFreeBytes:judged.targetFreeBytes,writers:input.writers,language:input.language,report:write,signal:input.signal,budgetMilliseconds:input.budgetMilliseconds,steps}))??facts;
 judged=judgeDiskV1(facts,input.needBytes);
 if(facts.freeBytes>=judged.mustFreeBytes){write(text("recovery.done",{partition:facts.partition,free:formatDiskBytesV1(facts.freeBytes)}));return done("admit");}
 const consumers=await consumersOfV1(input.writers,input.signal);input.signal?.throwIfAborted();
 facts=sameVolume()??facts;judged=judgeDiskV1(facts,input.needBytes);
 if(facts.freeBytes>=judged.mustFreeBytes){write(text("recovery.done",{partition:facts.partition,free:formatDiskBytesV1(facts.freeBytes)}));return done("admit");}
 return done("refuse",consumers);
}

/** 🧬️ Whether freeing a writer returns bytes to the host volume at once: its registered relief, except that a writer whose relief is the image gives host bytes directly on a platform whose partitions are plain directories (`imageBacked` false), where no image sits between the cache and the volume. */
export function diskReliefV1(row:Pick<DiskWriterRowV1,"relief">,imageBacked:boolean):DiskWriterRowV1["relief"]{return row.relief==="image"&&!imageBacked?"host":row.relief;}

/** 🪜️ Runs the collectors that give bytes to the host volume in the order of the registry until `targetFreeBytes` are free: the volume is read again after each one (the claim of a collector is not trusted), a failing or too slow collector never stops the next, progress lines go to `report` in the language asked for and cancellation stops between collectors. Answers the last reading of the volume. */
export async function collectInOrderV1(input:Readonly<{facts():DiskFactsV1|undefined;current:DiskFactsV1;targetFreeBytes:number;writers:readonly DiskWriterV1[];language:DiskLanguageV1;report?(line:string):void;signal?:AbortSignal;budgetMilliseconds?:number;startKey?:string;sweep?:boolean;scarce?:"inodes";inodeTarget?:DiskInodeTargetV1;steps:Array<{id:string;freedBytes:number;freeBytes:number;failure?:string}>}>):Promise<DiskFactsV1>{
 const text=(key:string,values:Record<string,string|number>)=>diskTextV1(key,input.language,values),write=input.report??(()=>undefined);
 let facts=input.current;
 const inodeTarget=input.scarce==="inodes"?input.inodeTarget:undefined;
 const displayInodes=(value:number|null|undefined)=>value!==null&&value!==undefined&&Number.isSafeInteger(value)&&value>=0?value:"?";
 if(inodeTarget!==undefined)write(text("recovery.inode-start",{partition:facts.partition,free:displayInodes(inodeTarget.free()),needed:inodeTarget.needed}));
 else write(text(input.startKey??"recovery.start",{partition:facts.partition,free:formatDiskBytesV1(facts.freeBytes),target:formatDiskBytesV1(input.targetFreeBytes)}));
 const order=input.writers.filter(writer=>(writer.row.relief==="host"||input.sweep===true&&writer.row.relief==="image")&&writer.row.collector!=="manual"&&writer.collect!==undefined).sort((first,second)=>input.scarce==="inodes"?(first.row.inodeRank??Infinity)-(second.row.inodeRank??Infinity)||first.row.priority-second.row.priority:first.row.priority-second.row.priority);
 for(const writer of order){
  input.signal?.throwIfAborted();
  const inodeBefore=input.inodeTarget?.free();
  if(inodeBefore!==undefined&&inodeBefore!==null&&Number.isSafeInteger(inodeBefore)&&inodeBefore>=input.inodeTarget!.needed)break;
  write(text("recovery.collector-start",{id:writer.row.id}));
  input.signal?.throwIfAborted();
  const before=facts.freeBytes;let failure:string|undefined;
   try{await withDeadline(input.budgetMilliseconds??DISK_RECOVERY_POLICY_V1.collectorBudgetMilliseconds,input.signal,signal=>writer.collect!({needBytes:Math.max(0,input.targetFreeBytes-before),...inodeTarget?.pressure===undefined?{}:{inodePressure:inodeTarget.pressure},signal}));}
  catch(error){if(input.signal?.aborted)throw error;failure=String((error as Error)?.message??error).slice(0,200);}
  const next=input.facts();if(next!==undefined)facts=next;
  const freed=Math.max(0,facts.freeBytes-before);
  input.steps.push(failure===undefined?{id:writer.row.id,freedBytes:freed,freeBytes:facts.freeBytes}:{id:writer.row.id,freedBytes:freed,freeBytes:facts.freeBytes,failure});
  if(inodeTarget!==undefined){
   const values={id:writer.row.id,before:displayInodes(inodeBefore),after:displayInodes(inodeTarget.free()),needed:inodeTarget.needed};
   write(failure===undefined?text("recovery.inode-step",values):text("recovery.inode-failed",{...values,message:failure}));
  }else write(failure===undefined?text("recovery.step",{id:writer.row.id,freed:formatDiskBytesV1(freed),free:formatDiskBytesV1(facts.freeBytes)}):text("recovery.failed",{id:writer.row.id,message:failure}));
  if(facts.freeBytes>=input.targetFreeBytes&&input.sweep!==true)break;
 }
 return facts;
}

/** 🧹️ Sweeps managed collectors after a write refusal, or stops targeted inode recovery when the affected volume reaches its readiness floor. */
export async function sweepDiskV1(input:Readonly<{facts():DiskFactsV1|undefined;needBytes:number;scarce?:"inodes";inodeTarget?:DiskInodeTargetV1;census?:Readonly<{root:string;limit?:number}>;writers:readonly DiskWriterV1[];language:DiskLanguageV1;report?(line:string):void;signal?:AbortSignal;budgetMilliseconds?:number}>):Promise<DiskRecoveryV1>{
 const steps:Array<{id:string;freedBytes:number;freeBytes:number;failure?:string}>=[],facts=input.facts();
 const done=(admitted:boolean,consumers:readonly DiskConsumerV1[]=[]):DiskRecoveryV1=>Object.freeze({verdict:admitted?"admit":"refuse",facts:input.facts()??facts,needBytes:input.needBytes,mustFreeBytes:input.needBytes,targetFreeBytes:input.needBytes,steps:Object.freeze(steps.slice()),consumers});
 input.signal?.throwIfAborted();
 if(inodeTargetMetV1(input.inodeTarget))return done(true);
 if(facts===undefined)return done(false);
 await collectInOrderV1({facts:input.facts,current:facts,targetFreeBytes:facts.freeBytes+input.needBytes,writers:input.writers,language:input.language,report:input.report,signal:input.signal,budgetMilliseconds:input.budgetMilliseconds,startKey:"recovery.start-need",sweep:true,scarce:input.scarce,inodeTarget:input.inodeTarget,steps});
 if(inodeTargetMetV1(input.inodeTarget))return done(true);
 if(input.scarce==="inodes"&&input.census!==undefined&&input.report!==undefined){
  const rows=inodeCensusV1(input.census.root,input.census.limit??DISK_RECOVERY_POLICY_V1.measureEntryLimit,input.signal);
  if(rows.length===0)input.report(diskTextV1("recovery.inode-census-none",input.language,{root:input.census.root}));
  for(const row of rows.slice(0,8))input.report(diskTextV1("recovery.inode-holder",input.language,{root:row.root,entries:row.entries,partial:row.partial?" (at least)":""}));
 }
 return done(input.inodeTarget===undefined&&steps.length>0,steps.length?[]:await consumersOfV1(input.writers,input.signal));
}

/** 📥️ Makes `needBytes` free on a volume for a stage that waits to start: the collectors of the registry run in priority order (derivable artefacts first, the least recently used cache objects and the user files later, the image slack last) until the volume has the need, with progress lines and cancellation; when nothing collectable remains it answers the largest consumers, each with the exact command that frees it. It judges by the need alone (no cushion or reserve of the derived budget) and works on any volume size. @see ./🧪️tests/🟦️.ts */
export async function recoverNeedV1(input:Readonly<{facts():DiskFactsV1|undefined;needBytes:number;writers:readonly DiskWriterV1[];language:DiskLanguageV1;report?(line:string):void;signal?:AbortSignal;budgetMilliseconds?:number;consumerBudgetMilliseconds?:number}>):Promise<DiskRecoveryV1>{
 const text=(key:string,values:Record<string,string|number>)=>diskTextV1(key,input.language,values),write=input.report??(()=>undefined);
 let facts=input.facts();
 const steps:Array<{id:string;freedBytes:number;freeBytes:number;failure?:string}>=[],done=(verdict:DiskRecoveryV1["verdict"],consumers:readonly DiskConsumerV1[]=[]):DiskRecoveryV1=>Object.freeze({verdict,facts,needBytes:input.needBytes,mustFreeBytes:input.needBytes,targetFreeBytes:input.needBytes,steps:Object.freeze(steps.slice()),consumers});
 if(facts===undefined)return done("fixed-shares");
 if(facts.freeBytes>=input.needBytes)return done("admit");
 facts=await collectInOrderV1({facts:input.facts,current:facts,targetFreeBytes:input.needBytes,writers:input.writers,language:input.language,report:write,signal:input.signal,budgetMilliseconds:input.budgetMilliseconds,startKey:"recovery.start-need",steps});
 if(facts.freeBytes>=input.needBytes){write(text("recovery.done",{partition:facts.partition,free:formatDiskBytesV1(facts.freeBytes)}));return done("admit");}
 const budget=input.consumerBudgetMilliseconds??DISK_RECOVERY_POLICY_V1.consumerBudgetMilliseconds,deadline=AbortSignal.timeout(budget);
 const consumers=await consumersOfV1(input.writers,input.signal,undefined,{deadline,report:id=>write(text("recovery.consumer-measure",{id}))});
 if(deadline.aborted)write(text("recovery.consumer-budget",{budget,free:formatDiskBytesV1(facts.freeBytes),target:formatDiskBytesV1(input.needBytes)}));
 return done("refuse",consumers);
}

/** 🔎️ The largest consumers of the machine by registered writer, biggest first, each with the exact command that frees it (a writer that knows more than its row, the image with the most slack or the store of this machine, describes its own root and command); the consumers named by the policy are listed besides the largest ones whenever they hold bytes; a writer that cannot be measured is skipped, not guessed. */
export async function consumersOfV1(writers:readonly DiskWriterV1[],signal?:AbortSignal,count:number=DISK_RECOVERY_POLICY_V1.consumerCount,options?:Readonly<{deadline:AbortSignal;report?(id:string):void}>):Promise<readonly DiskConsumerV1[]>{
 const rows:DiskConsumerV1[]=[],deadline=options?.deadline,scoping=new AbortController(),releases=deadline&&signal?[followAbort(scoping,signal),followAbort(scoping,deadline)]:[],scope=deadline&&signal?scoping.signal:deadline??signal;
 try{for(const writer of writers){
  signal?.throwIfAborted();
  if(deadline?.aborted)break;
  options?.report?.(writer.row.id);
  try{
   scope?.throwIfAborted();
   const bytes=await writer.measure(scope);
   scope?.throwIfAborted();
   if(Number.isFinite(bytes)&&bytes>0){
    const detail=await writer.describe?.(scope).catch(()=>undefined);
    scope?.throwIfAborted();
    rows.push({id:writer.row.id,root:detail?.root??writer.root,bytes,command:detail?.command??writer.row.command});
   }
     }catch(error){if(signal?.aborted)throw error;}
  }
 }finally{for(const release of releases)release();}
  const sorted=rows.sort((first,second)=>second.bytes-first.bytes||(first.id<second.id?-1:1)),top=sorted.slice(0,count);
 return Object.freeze([...top,...sorted.slice(count).filter(row=>DISK_RECOVERY_POLICY_V1.namedConsumers.includes(row.id))]);
}

/** 🚨️ The typed bilingual refusal of a command the volume cannot take even after every automatic collection: it names the volume, its free bytes, what the command needs and the largest remaining consumers by root with their sizes and the exact command that frees each. */
export function refuseDiskRecoveryV1(outcome:DiskRecoveryV1,partition:DiskFactsV1):RepoErrorV1{
 const budget=casPartitionBudgetV1(partition.totalBytes),consumers=outcome.consumers.map(row=>`${row.root} (${formatDiskBytesV1(row.bytes)}): \`${row.command}\``).join("; ")||"-";
 return repoErrorV1(DISK_RECOVERY_TEXTS_V1,"refused","low-space-consumers",{partition:partition.partition,free:formatDiskBytesV1(partition.freeBytes),usedPercent:Math.round((1-partition.freeBytes/Math.max(1,partition.totalBytes))*1000)/10,must:formatDiskBytesV1(outcome.mustFreeBytes),need:formatDiskBytesV1(outcome.needBytes),cushion:formatDiskBytesV1(budget.cushionBytes),consumers});
}

/** 🌊️ Defends the free space of the volume itself, not only the cache store's: runs the collectors of the rows marked `floor` (derivable classes that no cache store accounts for, such as the compiled Wasmtime cache and the staging directories of the shared store) by priority, each oldest first inside its own bound, until `targetFreeBytes` are free on the volume; the volume is read again after each one, a failing collector never stops the next, and the signal cancels between collectors. Never runs a content, store or image collector. Answers the steps with the bytes the volume gained.
 * @see ./🧬️schema/🔣️.json */
export async function relieveVolumeFloorV1(input:Readonly<{facts():DiskFactsV1|undefined;targetFreeBytes:number;writers:readonly DiskWriterV1[];language:DiskLanguageV1;report?(line:string):void;signal?:AbortSignal;budgetMilliseconds?:number}>):Promise<Readonly<{reached:boolean;freedBytes:number;steps:readonly Readonly<{id:string;freedBytes:number;freeBytes:number;failure?:string}>[]}>>{
 const current=input.facts(),steps:Array<{id:string;freedBytes:number;freeBytes:number;failure?:string}>=[];
 if(current===undefined)return{reached:false,freedBytes:0,steps};
 if(current.freeBytes>=input.targetFreeBytes)return{reached:true,freedBytes:0,steps};
 const writers=input.writers.filter(writer=>writer.row.floor===true&&writer.row.relief==="host");
 const last=await collectInOrderV1({facts:input.facts,current,targetFreeBytes:input.targetFreeBytes,writers,language:input.language,report:input.report,signal:input.signal,budgetMilliseconds:input.budgetMilliseconds,steps});
 return{reached:last.freeBytes>=input.targetFreeBytes,freedBytes:Math.max(0,last.freeBytes-current.freeBytes),steps};
}

/** 🔢️ Who holds the inodes below `root`: the entries (files, directories, links; links are never followed) of every folder two levels down, biggest first, the walks sharing one budget of `limit` entries (`partial` marks a folder cut short) and stopping when the signal fires, so a collection that cannot free enough names what keeps the inode table full instead of guessing. A pure read of the tree.
 * @see ./🧪️tests/🟦️.ts */
export function inodeCensusV1(root:string,limit:number,signal?:AbortSignal):readonly Readonly<{root:string;entries:number;partial:boolean}>[]{
 let budget=limit;const rows:Array<{root:string;entries:number;partial:boolean}>=[];
 const list=(path:string)=>{try{return readdirSync(path,{withFileTypes:true});}catch{return[];}};
 const measure=(start:string):{entries:number;partial:boolean}=>{
  let entries=0;const stack=[start];
  while(stack.length>0){
   if(budget<=0||signal?.aborted===true)return{entries,partial:true};
   const path=stack.pop()!;
   for(const entry of list(path)){if(budget<=0)return{entries,partial:true};entries++;budget--;if(entry.isDirectory()&&!entry.isSymbolicLink())stack.push(join(path,entry.name));}
  }
  return{entries,partial:false};
 };
 const walk=(path:string,depth:number):void=>{
  for(const entry of list(path)){
   if(budget<=0||signal?.aborted===true)return;
   if(!entry.isDirectory()||entry.isSymbolicLink())continue;
   const child=join(path,entry.name);
   if(depth>=1){const row=measure(child);rows.push({root:relative(root,child),entries:row.entries,partial:row.partial});}
   else walk(child,depth+1);
  }
 };
 walk(root,0);
 return Object.freeze(rows.sort((first,second)=>second.entries-first.entries||(first.root<second.root?-1:1)));
}
