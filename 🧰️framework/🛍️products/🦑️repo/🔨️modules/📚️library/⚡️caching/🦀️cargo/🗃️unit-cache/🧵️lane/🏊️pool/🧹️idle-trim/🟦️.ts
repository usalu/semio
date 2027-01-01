import{readFileSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{ownProcessIdentityV1,parseProcessIdentityV1}from"../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{processAliveV1}from"../../../🔒️lock/🟦️.ts";
import{repositoryCachePartitionRootV1}from"../../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import{unitCacheCapacityBytesV1,unitCacheRootV1}from"../../../🚪️launch/🟦️.ts";
import{lanePathsV1,laneRestartHeldV1,measureLaneBytesV1,readLaneV1}from"../../🟦️.ts";
import{laneHeldByBuildV1}from"../../🛡️busy/🟦️.ts";
import{poolBoundsV1,readPoolV1,removeIdleLaneV1,trimPoolV1,type PoolLaneV1}from"../🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const numbered=new RegExp(schema.numbered,"u"),named=(lane:Pick<PoolLaneV1,"id"|"product">):boolean=>lane.product!==true&&!numbered.test(lane.id);
type MessageV1=keyof typeof schema.messages.en;
/** 📄️ One lane of a trim: its id, its bytes (`null` when it was never measured), when it was last used and why it went or stayed. */
export type TrimmedLaneV1=Readonly<{id:string;bytes:number|null;lastUsedMs:number;reason:"over"|"carried"|"claimed"|"held"|"retained"|"recent"|"busy"|"conflict"|"refused"|"named"|"within"}>;
/** 🧾️ What a trim did, or with `dryRun` would do: the lanes that go, the lanes that stay and the bytes the former hold. */
export type LaneTrimV1=Readonly<{dryRun:boolean;removed:readonly TrimmedLaneV1[];stayed:readonly TrimmedLaneV1[];freedBytes:number}>;

/** 🧬️ What the record of a lane says about who took it last: `who` (the taker: `takerFields`) and `all` (the taker and what it built: `buildFields`); `undefined` without a readable record of this lane. Every hand-out of a lane rewrites the record and keeps the carried mark. */
export function laneTakerV1(units:string,id:string):Readonly<{who:string;all:string}>|undefined{
 const record=readLaneV1(units,id)as Readonly<Record<string,unknown>>|undefined;
 if(record?.version!==1||record.id!==id)return undefined;
 const who=schema.takerFields.map(field=>record[field]??null);
 return Object.freeze({who:JSON.stringify(who),all:JSON.stringify([...who,...schema.buildFields.map(field=>record[field]??null)])});
}
type CarriedMarkV1=Readonly<{over?:unknown;job?:unknown;taker?:unknown}>;
const markPathV1=(units:string,id:string):string=>join(lanePathsV1(units,id).base,schema.carriedMark);
const readMarkV1=(units:string,id:string):CarriedMarkV1|undefined=>{try{return JSON.parse(readFileSync(markPathV1(units,id),"utf8"));}catch{return undefined;}};
const endedV1=(mark:CarriedMarkV1):boolean=>{const holder=parseProcessIdentityV1(mark);return mark.over===true||holder!==undefined&&!processAliveV1(holder);};
/** 🏷️ Marks a lane as built for one carried job, with the taker its record names now: by the worker process that runs the job, or, with `over`, as the lane of a job that has ended. A lane that is gone, has no readable record or cannot be written stays unmarked; answers whether the mark lies there. */
export function markCarriedLaneV1(units:string,id:string,over=false,job?:string):boolean{
 try{const taker=laneTakerV1(units,id);if(taker===undefined)return false;const path=markPathV1(units,id),temporary=path+"."+process.pid;writeFileSync(temporary,JSON.stringify({version:1,...ownProcessIdentityV1(),over,...job===undefined?{}:{job},taker:taker.all}));renameSync(temporary,path);return true;}catch{return false;}
}
/** 🎫️ Whether the mark on a lane is the one of this job. */
export function carriedLaneOfV1(units:string,id:string,job:string):boolean{return readMarkV1(units,id)?.job===job;}
/** 🧽️ Takes the mark of a carried job from a lane. */
export function unmarkCarriedLaneV1(units:string,id:string):void{try{rmSync(markPathV1(units,id),{force:true});}catch{}}
/** 🏁️ Whether a lane was built for a carried job that is over and was taken by nobody else since: its mark says so, or the worker process that ran the job no longer lives, and the record of the lane names the taker of the mark. A lane without a readable mark or record is no such lane. */
export function carriedLaneOverV1(units:string,id:string):boolean{
 try{const mark=readMarkV1(units,id);return mark!==undefined&&endedV1(mark)&&mark.taker!==undefined&&mark.taker===laneTakerV1(units,id)?.all;}catch{return false;}
}

/** 💰️ The byte quota the lane pool of this checkout already has: the one every build computes (`compilerLaneQuotaBytesV1`). */
async function quotaOfV1(checkout:string,environment:Readonly<Record<string,string|undefined>>):Promise<number>{
 const[{repositoryStrictStorageV1},{compilerLaneQuotaBytesV1}]=await Promise.all([import("../../../../../💾️storage/🔒️enforcement/🟦️.ts"),import("../../../../../💾️storage/🔒️enforcement/🏗️compiler/🛤️lane/🟦️.ts")]);
 return compilerLaneQuotaBytesV1(checkout,environment,unitCacheCapacityBytesV1(repositoryStrictStorageV1(checkout)));
}

/** 🪚️ Trims the idle lanes of this checkout's unit cache to the bounds the policy declares, for the maintenance of a worker: the pool's own trim (`trimPoolV1`, `poolBoundsV1`), every removal under the lane's claim after its receipts are published (`removeIdleLaneV1`). A claimed, live, held, retained or recent lane, a lane a build still works in and a lane with a name somebody gave it never go for the bounds. A lane built for one carried job goes as soon as that job is over (`carriedLaneOverV1`), whatever the bounds and however recent, unless it is claimed, live, held or still in use, an idle copy of another lane included; one that somebody else took since stays and loses the mark. `dryRun` lists the same plan with every size and removes nothing. Cancellation is checked before the trim and between lanes.
 * @see ./🧪️tests/🟦️.test.ts */
export async function trimWorkerLanesV1(checkout:string,signal?:AbortSignal,options:Readonly<{dryRun?:boolean;units?:string;quotaBytes?:number;environment?:Readonly<Record<string,string|undefined>>;now?:()=>number;say?:(line:string)=>void}>={}):Promise<LaneTrimV1>{
 signal?.throwIfAborted();
 const dryRun=options.dryRun===true,say=options.say??((line:string)=>{process.stderr.write(line+"\n");}),root=options.units??unitCacheRootV1(repositoryCachePartitionRootV1(checkout,"rust")),quota=options.quotaBytes??await quotaOfV1(checkout,options.environment??process.env);
 signal?.throwIfAborted();
 const nowMs=(options.now??Date.now)(),lanes=readPoolV1(root,nowMs),gone=new Map<string,number>(),refused=new Map<string,TrimmedLaneV1["reason"]>();
 const remove=(id:string,still?:()=>boolean):boolean=>{
  signal?.throwIfAborted();
  if(laneRestartHeldV1(root,id,nowMs)){refused.set(id,"held");return false;}
  if(laneHeldByBuildV1(lanePathsV1(root,id).base)!==undefined){refused.set(id,"busy");return false;}
  const bytes=measureLaneBytesV1(root,id);let conflict=false;
  if(!dryRun&&!removeIdleLaneV1(root,id,nowMs,kind=>{conflict||=kind==="retentionConflict";},undefined,still)){refused.set(id,conflict?"conflict":"refused");return false;}
  gone.set(id,bytes);return true;
 };
 trimPoolV1(root,poolBoundsV1(quota),nowMs,undefined,{requested:lanes.filter(lane=>lane.recent===true||lane.held===true||named(lane)).map(lane=>lane.id),remove});
 const over=new Set(lanes.filter(lane=>!gone.has(lane.id)&&!lane.claimed&&lane.held!==true&&!named(lane)&&carriedLaneOverV1(root,lane.id)&&remove(lane.id,()=>carriedLaneOverV1(root,lane.id))).map(lane=>lane.id));
 if(!dryRun)for(const{id,claimed}of lanes){const mark=claimed||gone.has(id)?undefined:readMarkV1(root,id);if(mark!==undefined&&endedV1(mark)&&!carriedLaneOverV1(root,id))unmarkCarriedLaneV1(root,id);}
 const why=(lane:PoolLaneV1):TrimmedLaneV1["reason"]=>refused.get(lane.id)??(named(lane)?"named":lane.claimed?"claimed":lane.held===true?"held":lane.retained===true?"retained":lane.recent===true?"recent":"within");
 const removed=lanes.filter(lane=>gone.has(lane.id)).map(lane=>Object.freeze({id:lane.id,bytes:gone.get(lane.id)!,lastUsedMs:lane.lastUsedMs,reason:over.has(lane.id)?"carried"as const:"over"as const}));
 const stayed=lanes.filter(lane=>!gone.has(lane.id)).map(lane=>Object.freeze({id:lane.id,bytes:dryRun?measureLaneBytesV1(root,lane.id):lane.bytes,lastUsedMs:lane.lastUsedMs,reason:why(lane)}));
 for(const[rows,key]of[[removed,dryRun?"planned":"removed"],[stayed,"stayed"]]as const)for(const row of rows)say((["en","de"]as const).map(language=>laneTrimTextV1(language,key,row)).join(" / "));
 return Object.freeze({dryRun,removed:Object.freeze(removed),stayed:Object.freeze(stayed),freedBytes:removed.reduce((sum,row)=>sum+row.bytes!,0)});
}

/** 💬️ One line about one lane in one language. */
export function laneTrimTextV1(language:"en"|"de",key:Extract<MessageV1,"removed"|"planned"|"stayed">,row:TrimmedLaneV1):string{
 const values:Readonly<Record<string,string>>={lane:row.id,mib:row.bytes===null?"?":String(Math.round(row.bytes/1048576)),used:new Date(row.lastUsedMs).toISOString(),reason:schema.messages[language][row.reason]};
 return schema.messages[language][key].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??"");
}
