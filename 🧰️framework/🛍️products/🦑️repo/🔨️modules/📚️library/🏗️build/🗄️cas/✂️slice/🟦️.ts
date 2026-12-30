import {mkdir,readdir,readFile,rename,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {casPartitionNeedBytesV1,casReserveBytesV1,type CasPartitionV1} from "../🌡️partition/🟦️.ts";
import {casTextV1,CAS_POLICY_V1,requireCasPolicyV1,type CasPolicyV1} from "../🧬️schema/🟦️.ts";
import {adjustCasMeasurementV1,collectCasV1,readCasCensusV1,readCasUsageHintV1,type CasCensusV1,type CasCollectionV1,type CasReasonV1} from "../🧹️collector/🟦️.ts";

/** ✂️ Where the slices of the host store remember their place: the next shard, what the running pass freed and planned, when the last pass ended and what it freed, and the bytes the store is believed to take; a record of version 1 was counted in content bytes and starts a new pass. */
export type CasSliceStateV1=Readonly<{version:2;cursor:number;passNeedBytes:number;passFreedBytes:number;lastPassAtMs:number;lastPassFreedBytes:number;estimateBytes:number|null;estimateAtMs:number;blocked?:CasSliceBlockedV1}>;
/** 🧱️ What holds the bytes of the store that no slice can free, from a census: the pins of the cache servers, the other pins, the unit caches, leases, links and young objects. */
export type CasSliceHoldersV1=Readonly<{server:number;pins:number;held:number;leased:number;linked:number;young:number}>;
/** 🚧️ The record of passes that ended above their aim: how many in a row, when the last one ended, what the store held then, the aim, and what holds the rest (`null` without a believable census). */
export type CasSliceBlockedV1=Readonly<{passes:number;atMs:number;usedBytes:number;aimBytes:number;censusAtMs:number|null;holders:CasSliceHoldersV1|null}>;

/** ✂️ The file of the slice state. */
export const casSliceStatePathV1=(root:string):string=>join(root,"v1","slice.json");

/** 🏷️ The holder prefix of the pins of a cache server, as its pin budget declares it. */
export const CAS_SERVER_HOLDER_PREFIX_V1="remote-cache-";
const fresh:CasSliceStateV1=Object.freeze({version:2,cursor:0,passNeedBytes:0,passFreedBytes:0,lastPassAtMs:0,lastPassFreedBytes:-1,estimateBytes:null,estimateAtMs:0});
const zero={totalBytes:0,protectedBytes:0,candidateBytes:0,plannedBytes:0,keptBytes:0,shortfallBytes:0,capShortfallBytes:0,partitionShortfallBytes:0,needBytes:0};

/** ✂️ Reads the slice state; a missing or unreadable file starts a new pass. */
export async function readCasSliceStateV1(root:string):Promise<CasSliceStateV1>{
 try{const row=JSON.parse(await readFile(casSliceStatePathV1(root),"utf8")) as Partial<Record<keyof CasSliceStateV1,unknown>>;return row.version===2&&Number.isSafeInteger(row.cursor)&&(row.cursor as number)>=0&&typeof row.passNeedBytes==="number"&&typeof row.passFreedBytes==="number"&&typeof row.lastPassAtMs==="number"&&typeof row.lastPassFreedBytes==="number"&&typeof row.estimateAtMs==="number"&&(row.estimateBytes===null||typeof row.estimateBytes==="number")?row as CasSliceStateV1:fresh;}catch{return fresh;}
}

async function writeState(root:string,state:CasSliceStateV1):Promise<void>{
 const target=casSliceStatePathV1(root),temporary=`${target}.${process.pid}.tmp`;
 try{await mkdir(join(root,"v1"),{recursive:true});await writeFile(temporary,JSON.stringify(state));await rename(temporary,target);}catch{}
}

/** 🧱️ The holders of a census; the pins of a cache server are told apart by the holder prefix of its pin budget. Pure. */
export function casSliceHoldersV1(census:CasCensusV1,serverPrefix:string):CasSliceHoldersV1{
 const server=Math.min(census.classes.pinned.bytes,census.holders.reduce((sum,row)=>sum+(row.kind==="pin"&&row.holder.startsWith(serverPrefix)?row.bytes:0),0));
 return Object.freeze({server,pins:census.classes.pinned.bytes-server,held:census.classes.held.bytes,leased:census.classes.leased.bytes,linked:census.classes.linked.bytes,young:census.classes.young.bytes});
}

/** 🪨️ The bytes that cannot go now: what a cache server keeps (its pins, at most its declared bound) plus everything a slice never takes. Pure.
 * @see ./🧪️tests/🫷️held/🔣️.json */
export const casSliceFloorBytesV1=(holders:CasSliceHoldersV1,serverBoundBytes?:number):number=>Math.min(holders.server,serverBoundBytes??holders.server)+holders.pins+holders.held+holders.leased+holders.linked+holders.young;

/** ⏳️ How long the next pass waits after `passes` passes in a row ended above their aim: the cooldown, doubled each time, at most `sliceBackoffMaxMs`. Pure. */
export const casSliceWaitMsV1=(passes:number,policy:Pick<CasPolicyV1,"sliceCooldownMs"|"sliceBackoffMaxMs">):number=>passes<1?0:Math.min(policy.sliceBackoffMaxMs,policy.sliceCooldownMs*2**Math.min(passes-1,30));

/** 🚦️ Whether a pass may start: without a record, after its wait, once the store grew by `sliceBackoffGrowthBytes` since that pass, or while the free space is below the hard reserve. Pure. */
export function casSliceDueV1(input:Readonly<{blocked?:CasSliceBlockedV1;nowMs:number;usedBytes:number;freeBytes?:number;reserveBytes?:number;policy:Pick<CasPolicyV1,"sliceCooldownMs"|"sliceBackoffMaxMs"|"sliceBackoffGrowthBytes">}>):boolean{
 const{blocked,nowMs,usedBytes,freeBytes,reserveBytes,policy}=input;
 return blocked===undefined||nowMs<blocked.atMs||nowMs-blocked.atMs>=casSliceWaitMsV1(blocked.passes,policy)||usedBytes-blocked.usedBytes>=policy.sliceBackoffGrowthBytes||freeBytes!==undefined&&reserveBytes!==undefined&&freeBytes<reserveBytes;
}

/** 🗣️ The sentence that names what holds a store above its aim. */
export function casSliceHeldTextV1(blocked:CasSliceBlockedV1,language:"en"|"de",policy:Pick<CasPolicyV1,"sliceBackoffMaxMs">=CAS_POLICY_V1):string{
 const gib=(bytes:number):number=>Math.round(bytes/1073741824*100)/100,shared={usedGib:gib(blocked.usedBytes),aimGib:gib(blocked.aimBytes),passes:blocked.passes,maxMinutes:Math.round(policy.sliceBackoffMaxMs/60000)},holders=blocked.holders;
 return holders===null?casTextV1("sliceHeldUnknown",language,shared):casTextV1("sliceHeld",language,{...shared,serverGib:gib(holders.server),pinsGib:gib(holders.pins),heldGib:gib(holders.held),leasedGib:gib(holders.leased),linkedGib:gib(holders.linked),youngGib:gib(holders.young)});
}

/** 🗃️ Where a cache server leaves the bound it keeps its pins within, so the slices plan no more than can go. */
export const casServerBoundPathV1=(root:string):string=>join(root,"v1","server-bound.json");

/** ✍️ Records the bound of a cache server; best effort. */
export async function writeCasServerBoundV1(root:string,bytes:number,atMs:number):Promise<void>{
 const target=casServerBoundPathV1(root),temporary=`${target}.${process.pid}.tmp`;
 try{await mkdir(join(root,"v1"),{recursive:true});await writeFile(temporary,JSON.stringify({version:1,bytes,atMs}));await rename(temporary,target);}catch{}
}

async function readServerBound(root:string,nowMs:number,maximumAgeMs:number):Promise<number|undefined>{
 try{const row=JSON.parse(await readFile(casServerBoundPathV1(root),"utf8")) as {version?:unknown;bytes?:unknown;atMs?:unknown};return row.version===1&&typeof row.bytes==="number"&&typeof row.atMs==="number"&&nowMs-row.atMs<=maximumAgeMs?row.bytes:undefined;}catch{return undefined;}
}

/** ✂️ The bytes one pass has to free: the larger of what the store holds, with the `incomingBytes` about to arrive, above the low watermark of its cap in force (a pass starts above the high watermark and goes on until the low one) and what its partition is above its low share. The pass never aims below `floorBytes`, what cannot go now, plus what arrives. Pure.
 * @see ./🧪️tests/🐍️.py */
export const casSliceNeedBytesV1=(input:Readonly<{usedBytes:number;capBytes:number;lowWatermark:number;highWatermark:number;partitionNeedBytes:number;running?:boolean;floorBytes?:number;incomingBytes?:number}>):number=>{
 const arriving=input.incomingBytes??0,held=input.usedBytes+arriving;
 return Math.max(0,held>input.capBytes*(input.running===true?input.lowWatermark:input.highWatermark)?Math.ceil(held-Math.max(input.capBytes*input.lowWatermark,(input.floorBytes??0)+arriving)):0,input.partitionNeedBytes);
};

/** ✂️ How many bytes each shard of a pass of `shards` is asked to free so that the whole pass frees `need`: the objects of a content-addressed store spread evenly over its shards. Pure.
 * @see ./🧪️tests/🐍️.py */
export const casSliceShardStepBytesV1=(need:number,shards:number):number=>need>0&&shards>0?Math.ceil(need/shards):0;

/** ✂️ Collects the host store in short slices from a persisted cursor: up to `sliceConcurrency` batches of `sliceShards` shards run side by side (a pass is bound by waiting for the disk, not by the processor), each one a bounded collection that frees the unreferenced and expired objects, oldest first, up to its share of the bytes the pass has to free, and the cursor is written after every batch, so a slice that is cancelled (the sidecar restarts every few minutes while the tree is edited) loses one batch and the next slice goes on where it stopped. A slice ends after `sliceMilliseconds`, when the pass has freed what it planned or when a whole pass freed nothing (then the next slice waits `sliceCooldownMs`). A pass that ends above its aim records what holds the rest, says it once and makes the next pass wait (`casSliceDueV1`). It never takes a held entry of a unit cache: that stays with the full collection. No full walk, no long lock: a batch takes the lock only while it runs. `incomingBytes`, what a caller is about to write, count towards the marks of the cap and of the partition; the estimate, the usage figure and the record of a held pass count only what the store holds.
 * @see ../🧹️collector/🟦️.ts */
export async function collectCasSlicesV1(options:Readonly<{usedBytes?:number;incomingBytes?:number;root:string;policy?:CasPolicyV1;partition?:CasPartitionV1;signal?:AbortSignal;now?():number;collect?:typeof collectCasV1;say?(line:string):void;serverPrefix?:string}>):Promise<CasCollectionV1>{
 const policy=requireCasPolicyV1(options.policy??CAS_POLICY_V1),now=options.now??Date.now,collect=options.collect??collectCasV1,began=now();
 let shards:string[];try{shards=(await readdir(join(options.root,"v1","o"))).sort();}catch{shards=[];}
 const result=(status:CasCollectionV1["status"],partial:boolean,scanned:number,evicted:number,freedBytes:number,busy:number,skipped:number,byReason:Record<CasReasonV1,number>):CasCollectionV1=>Object.freeze({status,partial,dryRun:false,scanned,evicted,freedBytes,busy,skipped,totals:zero,byReason,...options.partition?{partition:Object.freeze({partition:options.partition.partition,totalBytes:options.partition.totalBytes,usedFraction:0,needBytes:casPartitionNeedBytesV1(options.partition,policy)})}:{}});
 const byReason:Record<CasReasonV1,number>={age:0,area:0,host:0};let scanned=0,evicted=0,freed=0,busy=0,skipped=0;
 if(shards.length===0)return result("idle",false,0,0,0,0,0,byReason);
 let state=await readCasSliceStateV1(options.root);
 if(state.blocked===undefined&&state.lastPassFreedBytes===0&&began-state.lastPassAtMs<policy.sliceCooldownMs&&began>=state.lastPassAtMs)return result("idle",false,0,0,0,0,0,byReason);
 const saved=await readCasUsageHintV1(options.root),unmeasured=saved!==undefined&&saved.contentBytes===undefined,hint=unmeasured?undefined:saved;let used:number|undefined=state.estimateBytes!==null&&(hint===undefined||hint.freedBytes===undefined&&state.estimateAtMs>=hint.atMs)?state.estimateBytes:hint?.bytes;if(!unmeasured&&options.usedBytes!==undefined&&Number.isFinite(options.usedBytes)&&(used===undefined||options.usedBytes>used))used=options.usedBytes;
 const arriving=options.incomingBytes??0,partitionNeed=options.partition===undefined?0:casPartitionNeedBytesV1(options.partition,policy,arriving);
 const aim=Math.ceil(policy.capBytes*policy.lowWatermark),census=await readCasCensusV1(options.root),believed=census?.contentBytes!==undefined&&began-census.atMs<=policy.sliceCensusMaximumMs?census:undefined;
 const holders=believed===undefined?null:casSliceHoldersV1(believed,options.serverPrefix??CAS_SERVER_HOLDER_PREFIX_V1),floor=holders===null?0:casSliceFloorBytesV1(holders,await readServerBound(options.root,began,policy.sliceCensusMaximumMs));
 const block=(at:number,bytes:number):CasSliceBlockedV1=>Object.freeze({passes:(state.blocked?.passes??0)+1,atMs:at,usedBytes:bytes,aimBytes:aim,censusAtMs:believed?.atMs??null,holders});
 const tell=(blocked:CasSliceBlockedV1):void=>{if(blocked.passes===1)(options.say??console.error)(casSliceHeldTextV1(blocked,"en",policy)+" / "+casSliceHeldTextV1(blocked,"de",policy));};
 if(state.passNeedBytes===0&&used!==undefined){
  if(used<=aim&&state.blocked!==undefined){const{blocked:_,...reached}=state;state=reached;await writeState(options.root,state);}
  if(!casSliceDueV1({blocked:state.blocked,nowMs:began,usedBytes:used,policy,...options.partition===undefined?{}:{freeBytes:options.partition.freeBytes,reserveBytes:casReserveBytesV1(policy,options.partition)}}))return result("idle",false,0,0,0,0,0,byReason);
  if(used+arriving>policy.capBytes*policy.highWatermark&&casSliceNeedBytesV1({incomingBytes:arriving,usedBytes:used,capBytes:policy.capBytes,lowWatermark:policy.lowWatermark,highWatermark:policy.highWatermark,partitionNeedBytes:partitionNeed,floorBytes:floor})<=0){
   const blocked=block(began,used);state={...state,blocked};await writeState(options.root,state);tell(blocked);return result("idle",false,0,0,0,0,0,byReason);
  }
 }
 const lanes=Math.max(1,Math.floor(policy.sliceConcurrency)),size=policy.sliceShards,completed=new Map<number,number>();
 let claimed=state.cursor>=shards.length?0:state.cursor,finished=claimed,stop=false,writing:Promise<void>=Promise.resolve();
 const lane=async():Promise<void>=>{
  for(;!stop&&!options.signal?.aborted&&now()-began<policy.sliceMilliseconds&&claimed<shards.length;){
   const need=casSliceNeedBytesV1({incomingBytes:used===undefined?0:arriving,usedBytes:used??0,capBytes:policy.capBytes,lowWatermark:policy.lowWatermark,highWatermark:policy.highWatermark,partitionNeedBytes:partitionNeed,running:state.passNeedBytes>0,floorBytes:floor});
   if(need<=0){state={...state,passNeedBytes:0,passFreedBytes:0};stop=true;return;}
   if(state.passNeedBytes===0)state={...state,passNeedBytes:need,passFreedBytes:0};
   const start=claimed,batch=shards.slice(start,start+size),step=casSliceShardStepBytesV1(state.passNeedBytes,shards.length)*batch.length;claimed+=batch.length;
   let row:CasCollectionV1;
   try{row=await collect({root:options.root,policy,areas:[],unreferencedOnly:true,unreferencedStepBytes:step,shards:batch,role:"guard-slice",...options.signal===undefined?{}:{signal:options.signal},now});}
   catch(error){stop=true;if(options.signal?.aborted)return;throw error;}
   if(row.status==="locked"&&row.scanned===0&&row.partial){stop=true;return;}
   scanned+=row.scanned;evicted+=row.evicted;freed+=row.freedBytes;busy+=row.busy;skipped+=row.skipped;for(const reason of ["age","area","host"] as const)byReason[reason]+=row.byReason[reason];
   if(used!==undefined)used=Math.max(0,used-row.freedBytes);
   if(row.partial){
    stop=true;state={...state,passFreedBytes:state.passFreedBytes+row.freedBytes,estimateBytes:used??null,estimateAtMs:now()};
    const partialState=state,partialFreed=row.freedBytes;writing=writing.then(async()=>{if(partialFreed>0)await adjustCasMeasurementV1(options.root,partialFreed,now());await writeState(options.root,partialState);});return;
   }
   completed.set(start,batch.length);for(let length=completed.get(finished);length!==undefined;length=completed.get(finished)){completed.delete(finished);finished+=length;}
   const passFreed=state.passFreedBytes+row.freedBytes;
   state={...state,cursor:finished,passFreedBytes:passFreed,estimateBytes:used??null,estimateAtMs:now()};
   if(finished>=shards.length){
    const{blocked:_,...passed}=state,blocked=used!==undefined&&used>aim?block(now(),used):undefined;
    state={...passed,cursor:0,passNeedBytes:0,passFreedBytes:0,lastPassAtMs:now(),lastPassFreedBytes:passFreed,...blocked===undefined?{}:{blocked}};stop=true;if(blocked!==undefined)tell(blocked);
   }
   const snapshot=state,freedNow=row.freedBytes;
   writing=writing.then(async()=>{if(freedNow>0)await adjustCasMeasurementV1(options.root,freedNow,now());await writeState(options.root,snapshot);});
  }
 };
 await Promise.all(Array.from({length:lanes},lane));await writing;
 return result(freed>0?"collected":"idle",state.cursor!==0,scanned,evicted,freed,busy,skipped,byReason);
}
