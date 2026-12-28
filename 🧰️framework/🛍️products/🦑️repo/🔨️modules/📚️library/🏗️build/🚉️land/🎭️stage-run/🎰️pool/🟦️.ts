import {randomBytes} from "node:crypto";
import {lstatSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {availableParallelism,totalmem} from "node:os";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1} from "../🔁️change-sync/🟦️.ts";
import {landOverlayMarkerV1} from "../../🪟️overlay/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎰️ The declared policy of the pool (`./🧬️schema/🔣️.json`). */
export type StagePoolPolicyV1=Readonly<{version:1;prefix:string;trashPrefix:string;holderSuffix:string;rules:readonly Readonly<{minimumMemoryGibibytes:number;minimumCores:number;count:number}>[];otherwise:number;pollMilliseconds:number;reportMilliseconds:number}>;
/** 🎰️ The declared policy. */
export const STAGE_POOL_POLICY_V1:StagePoolPolicyV1=Object.freeze({...schema.definitions.Policy.const}) as StagePoolPolicyV1;
/** 🎫️ Who holds or held one overlay of the pool. */
export type StagePoolHolderV1=Readonly<{version:1;stage:string;holder:string;since:number;usedAt:number}>;
/** 🔎️ What is known of one overlay of the pool when one is picked. */
export type StagePoolSlotV1=Readonly<{index:number;free:boolean;exists:boolean;finished:boolean;stage?:string;usedAt:number}>;
/** 📣️ One held overlay, as a waiting run reports it. */
export type StagePoolHeldV1=Readonly<{overlay:string;holder?:StagePoolHolderV1}>;

/** 🖥️ The number of overlays of a machine: the first rule it meets, else `otherwise`. */
export function stagePoolCountV1(host:Readonly<{memoryBytes:number;cores:number}>={memoryBytes:totalmem(),cores:availableParallelism()},policy:StagePoolPolicyV1=STAGE_POOL_POLICY_V1):number{
 return policy.rules.find(rule=>host.memoryBytes>=rule.minimumMemoryGibibytes*1073741824&&host.cores>=rule.minimumCores)?.count??policy.otherwise;
}

/** 🏷️ The folder name of one overlay of the pool. */
export const stagePoolNameV1=(index:number,policy:StagePoolPolicyV1=STAGE_POOL_POLICY_V1):string=>policy.prefix+index;

/** 🎯️ The overlay a run takes: the free finished one that held this stage last, else the free finished one unused longest, else the lowest free unfinished one (it is set aside and its number used, so no broken overlay is left behind), else the lowest empty number; nothing when all are held.
 * @see ./🧪️tests/🐍️.py the Python oracle */
export function stagePoolPickV1(slots:readonly StagePoolSlotV1[],stage:string):number|undefined{
 const free=slots.filter(slot=>slot.free).sort((a,b)=>a.index-b.index),finished=free.filter(slot=>slot.finished);
 const same=finished.filter(slot=>slot.stage===stage).sort((a,b)=>b.usedAt-a.usedAt)[0],oldest=[...finished].sort((a,b)=>a.usedAt-b.usedAt)[0];
 return (same??oldest??free.find(slot=>slot.exists)??free[0])?.index;
}

/** 🪪️ The name a run holds an overlay under: its agent session, agent or chat session, else its process. */
export const stagePoolHolderNameV1=(environment:NodeJS.ProcessEnv):string=>environment.SEMIO_AGENT_SESSION||environment.SEMIO_AGENT||environment.CLAUDE_CODE_SESSION_ID||"pid "+process.pid;

const json=<T>(file:string,definition:unknown):T|undefined=>{
 try{const value:unknown=JSON.parse(readFileSync(file,"utf8"));return validateJsonSchemaSubset(definition as never,value,schema).length?undefined:value as T;}catch{return undefined;}
};
const publish=(file:string,value:unknown):void=>{const temporary=file+"."+process.pid;writeFileSync(temporary,JSON.stringify(value));renameSync(temporary,file);};

/** 📥️ The holder record beside an overlay; undefined when missing or torn. */
export const readStagePoolHolderV1=(overlay:string,policy:StagePoolPolicyV1=STAGE_POOL_POLICY_V1):StagePoolHolderV1|undefined=>json(overlay+policy.holderSuffix,schema.definitions.Holder);
/** 📤️ Writes the holder record beside an overlay atomically. */
export const writeStagePoolHolderV1=(overlay:string,holder:StagePoolHolderV1,policy:StagePoolPolicyV1=STAGE_POOL_POLICY_V1):void=>publish(overlay+policy.holderSuffix,holder);
/** 🏁️ Writes the marker of a finished overlay; it is the last write of a run. */
export const writeStagePoolMarkerV1=(overlay:string,marker:Readonly<{files:number;folders:number;epoch:string;seq:number;at:number}>):void=>publish(join(overlay,landOverlayMarkerV1),{version:1,...marker});

const present=(path:string):boolean=>lstatSync(path,{throwIfNoEntry:false})!==undefined;
const folder=(path:string):boolean=>lstatSync(path,{throwIfNoEntry:false})?.isDirectory()===true;

/** ✅️ Whether an overlay may be refreshed in place: a real folder with no set-aside folder beside it, a marker (the build was complete) that matches its sync record, which is closed or holds `gated`, and every real folder of the live checkout a real folder in it. */
export function stagePoolFinishedV1(root:string,overlay:string,realFolders:readonly string[],realSuffix:string):boolean{
 if(!folder(overlay)||present(overlay+realSuffix))return false;
 const marker=json<{epoch:string;seq:number;at:number}>(join(overlay,landOverlayMarkerV1),schema.definitions.Marker),held=readStageSyncManifestV1(overlay+STAGE_SYNC_POLICY_V1.manifestSuffix);
 if(marker===undefined||held===undefined||held.open===true&&held.gated===undefined||marker.epoch!==held.epoch||marker.seq!==held.seq||marker.at!==held.at)return false;
 return realFolders.every(name=>!folder(join(root,name))||folder(join(overlay,name)));
}

/** 🗄️ Renames an overlay, its set-aside folder and its sync record to one `trash-…` name; nothing is deleted. Returns that name when anything was there. */
export function stagePoolSetAsideV1(overlay:string,realSuffix:string,policy:StagePoolPolicyV1=STAGE_POOL_POLICY_V1):string|undefined{
 const at=overlay.length-overlay.split(/[\\/]/u).at(-1)!.length,aside=overlay.slice(0,at)+policy.trashPrefix+overlay.slice(at)+"-"+randomBytes(3).toString("hex");
 let moved=false;
 for(const suffix of [STAGE_SYNC_POLICY_V1.manifestSuffix,realSuffix,""])if(present(overlay+suffix)){renameSync(overlay+suffix,aside+suffix);moved=true;}
 return moved?aside:undefined;
}

/** 🔒️ Takes one overlay of the pool below `base` for a stage, waiting cancellably while all are held and reporting the holders at once and then every `reportMilliseconds`. `lock` takes the writer lock of an overlay or throws the refusal `busy` names; the lock is a kernel lock, so a holder that died never blocks. An overlay `blocked` names is neither taken nor renamed: the next number is tried instead, so what somebody else left never fails a run. */
export async function stagePoolTakeV1(input:Readonly<{base:string;stage:string;holder:string;count:number;policy:StagePoolPolicyV1;lock:(overlay:string)=>()=>void;busy:(error:unknown)=>boolean;finished:(overlay:string)=>boolean;realSuffix:string;report:(held:readonly StagePoolHeldV1[])=>void;cancelled:()=>Error;now:()=>number;signal?:AbortSignal;blocked?:(overlay:string)=>boolean}>):Promise<Readonly<{overlay:string;release:()=>void}>>{
 const {base,policy,now}=input;
 let reported:number|undefined;
 for(;;){
  if(input.signal?.aborted)throw input.cancelled();
  const locks=new Map<number,()=>void>(),slots:StagePoolSlotV1[]=[],held:StagePoolHeldV1[]=[];
  let picked:number|undefined;
  try{
   for(let index=0,total=input.count;index<total;index++){
    const overlay=join(base,stagePoolNameV1(index,policy));
    try{locks.set(index,input.lock(overlay));}catch(error){if(!input.busy(error))throw error;}
    if(locks.has(index)&&input.blocked?.(overlay)){locks.get(index)!();locks.delete(index);if(total<input.count*2+2)total++;continue;}
    const holder=readStagePoolHolderV1(overlay,policy),free=locks.has(index);
    slots.push({index,free,exists:["",STAGE_SYNC_POLICY_V1.manifestSuffix,input.realSuffix].some(suffix=>present(overlay+suffix)),finished:free&&input.finished(overlay),...holder?{stage:holder.stage}:{},usedAt:holder?.usedAt??0});
    if(!free)held.push({overlay,...holder?{holder}:{}});
   }
   picked=stagePoolPickV1(slots,input.stage);
  }finally{for(const [index,release] of locks)if(index!==picked)release();}
  if(picked!==undefined){
   const overlay=join(base,stagePoolNameV1(picked,policy)),release=locks.get(picked)!,since=now();
   writeStagePoolHolderV1(overlay,{version:1,stage:input.stage,holder:input.holder,since,usedAt:since},policy);
   return Object.freeze({overlay,release:()=>{try{writeStagePoolHolderV1(overlay,{version:1,stage:input.stage,holder:input.holder,since,usedAt:now()},policy);}finally{release();}}});
  }
  if(reported===undefined||now()-reported>=policy.reportMilliseconds){reported=now();input.report(held);}
  await new Promise<void>(done=>{const end=()=>{clearTimeout(timer);input.signal?.removeEventListener("abort",end);done();},timer=setTimeout(end,policy.pollMilliseconds);input.signal?.addEventListener("abort",end,{once:true});});
 }
}
