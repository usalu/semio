import {mkdir,readdir,readFile,rename,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {casPartitionNeedBytesV1,type CasPartitionV1} from "../🌡️partition/🟦️.ts";
import {CAS_POLICY_V1,requireCasPolicyV1,type CasPolicyV1} from "../🧬️schema/🟦️.ts";
import {adjustCasMeasurementV1,collectCasV1,readCasUsageHintV1,type CasCollectionV1,type CasReasonV1} from "../🧹️collector/🟦️.ts";

/** ✂️ Where the slices of the host store remember their place: the next shard, what the running pass freed and planned, when the last pass ended and what it freed, and the bytes the store is believed to hold. */
export type CasSliceStateV1=Readonly<{version:1;cursor:number;passNeedBytes:number;passFreedBytes:number;lastPassAtMs:number;lastPassFreedBytes:number;estimateBytes:number|null;estimateAtMs:number}>;
/** ✂️ The file of the slice state. */
export const casSliceStatePathV1=(root:string):string=>join(root,"v1","slice.json");

const fresh:CasSliceStateV1=Object.freeze({version:1,cursor:0,passNeedBytes:0,passFreedBytes:0,lastPassAtMs:0,lastPassFreedBytes:-1,estimateBytes:null,estimateAtMs:0});
const zero={totalBytes:0,protectedBytes:0,candidateBytes:0,plannedBytes:0,keptBytes:0,shortfallBytes:0,capShortfallBytes:0,partitionShortfallBytes:0,needBytes:0};

/** ✂️ Reads the slice state; a missing or unreadable file starts a new pass. */
export async function readCasSliceStateV1(root:string):Promise<CasSliceStateV1>{
 try{const row=JSON.parse(await readFile(casSliceStatePathV1(root),"utf8")) as Partial<Record<keyof CasSliceStateV1,unknown>>;return row.version===1&&Number.isSafeInteger(row.cursor)&&(row.cursor as number)>=0&&typeof row.passNeedBytes==="number"&&typeof row.passFreedBytes==="number"&&typeof row.lastPassAtMs==="number"&&typeof row.lastPassFreedBytes==="number"&&typeof row.estimateAtMs==="number"&&(row.estimateBytes===null||typeof row.estimateBytes==="number")?row as CasSliceStateV1:fresh;}catch{return fresh;}
}

async function writeState(root:string,state:CasSliceStateV1):Promise<void>{
 const target=casSliceStatePathV1(root),temporary=`${target}.${process.pid}.tmp`;
 try{await mkdir(join(root,"v1"),{recursive:true});await writeFile(temporary,JSON.stringify(state));await rename(temporary,target);}catch{}
}

/** ✂️ The bytes one pass has to free: the larger of what the store holds above the low watermark of its cap in force (a pass starts above the high watermark and goes on until the low one) and what its partition is above its low share. Pure.
 * @see ./🧪️tests/🐍️.py */
export const casSliceNeedBytesV1=(input:Readonly<{usedBytes:number;capBytes:number;lowWatermark:number;highWatermark:number;partitionNeedBytes:number;running?:boolean}>):number=>Math.max(0,input.usedBytes>input.capBytes*(input.running===true?input.lowWatermark:input.highWatermark)?Math.ceil(input.usedBytes-input.capBytes*input.lowWatermark):0,input.partitionNeedBytes);

/** ✂️ How many bytes each shard of a pass of `shards` is asked to free so that the whole pass frees `need`: the objects of a content-addressed store spread evenly over its shards. Pure.
 * @see ./🧪️tests/🐍️.py */
export const casSliceShardStepBytesV1=(need:number,shards:number):number=>need>0&&shards>0?Math.ceil(need/shards):0;

/** ✂️ Collects the host store in short slices from a persisted cursor: up to `sliceConcurrency` batches of `sliceShards` shards run side by side (a pass is bound by waiting for the disk, not by the processor), each one a bounded collection that frees the unreferenced and expired objects, oldest first, up to its share of the bytes the pass has to free, and the cursor is written after every batch, so a slice that is cancelled (the sidecar restarts every few minutes while the tree is edited) loses one batch and the next slice goes on where it stopped. A slice ends after `sliceMilliseconds`, when the pass has freed what it planned or when a whole pass freed nothing (then the next slice waits `sliceCooldownMs`). It never takes a held entry of a unit cache: that stays with the full collection. No full walk, no long lock: a batch takes the lock only while it runs.
 * @see ../🧹️collector/🟦️.ts */
export async function collectCasSlicesV1(options:Readonly<{usedBytes?:number;root:string;policy?:CasPolicyV1;partition?:CasPartitionV1;signal?:AbortSignal;now?():number;collect?:typeof collectCasV1}>):Promise<CasCollectionV1>{
 const policy=requireCasPolicyV1(options.policy??CAS_POLICY_V1),now=options.now??Date.now,collect=options.collect??collectCasV1,began=now();
 let shards:string[];try{shards=(await readdir(join(options.root,"v1","o"))).sort();}catch{shards=[];}
 const result=(status:CasCollectionV1["status"],partial:boolean,scanned:number,evicted:number,freedBytes:number,busy:number,skipped:number,byReason:Record<CasReasonV1,number>):CasCollectionV1=>Object.freeze({status,partial,dryRun:false,scanned,evicted,freedBytes,busy,skipped,totals:zero,byReason,...options.partition?{partition:Object.freeze({partition:options.partition.partition,totalBytes:options.partition.totalBytes,usedFraction:0,needBytes:casPartitionNeedBytesV1(options.partition,policy)})}:{}});
 const byReason:Record<CasReasonV1,number>={age:0,area:0,host:0};let scanned=0,evicted=0,freed=0,busy=0,skipped=0;
 if(shards.length===0)return result("idle",false,0,0,0,0,0,byReason);
 let state=await readCasSliceStateV1(options.root);
 if(state.lastPassFreedBytes===0&&began-state.lastPassAtMs<policy.sliceCooldownMs&&began>=state.lastPassAtMs)return result("idle",false,0,0,0,0,0,byReason);
 const hint=await readCasUsageHintV1(options.root);let used:number|undefined=state.estimateBytes!==null&&(hint===undefined||hint.freedBytes===undefined&&state.estimateAtMs>=hint.atMs)?state.estimateBytes:hint?.bytes;if(options.usedBytes!==undefined&&Number.isFinite(options.usedBytes)&&(used===undefined||options.usedBytes>used))used=options.usedBytes;
 const partitionNeed=options.partition===undefined?0:casPartitionNeedBytesV1(options.partition,policy);
 const lanes=Math.max(1,Math.floor(policy.sliceConcurrency)),size=policy.sliceShards,completed=new Map<number,number>();
 let claimed=state.cursor>=shards.length?0:state.cursor,finished=claimed,stop=false,writing:Promise<void>=Promise.resolve();
 const lane=async():Promise<void>=>{
  for(;!stop&&!options.signal?.aborted&&now()-began<policy.sliceMilliseconds&&claimed<shards.length;){
   const need=casSliceNeedBytesV1({usedBytes:used??0,capBytes:policy.capBytes,lowWatermark:policy.lowWatermark,highWatermark:policy.highWatermark,partitionNeedBytes:partitionNeed,running:state.passNeedBytes>0});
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
   if(finished>=shards.length){state={...state,cursor:0,passNeedBytes:0,passFreedBytes:0,lastPassAtMs:now(),lastPassFreedBytes:passFreed};stop=true;}
   const snapshot=state,freedNow=row.freedBytes;
   writing=writing.then(async()=>{if(freedNow>0)await adjustCasMeasurementV1(options.root,freedNow,now());await writeState(options.root,snapshot);});
  }
 };
 await Promise.all(Array.from({length:lanes},lane));await writing;
 return result(freed>0?"collected":"idle",state.cursor!==0,scanned,evicted,freed,busy,skipped,byReason);
}
