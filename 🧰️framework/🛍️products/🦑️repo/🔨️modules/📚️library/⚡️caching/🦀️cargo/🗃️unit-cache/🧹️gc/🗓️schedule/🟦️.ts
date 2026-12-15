import {join} from "node:path";
import {errorTextV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {CAS_ADMISSION_V1,unitRetirementBackoffV1,unitRetirementDueV1,unitRetirementPressureV1,type UnitRetirementFutileV1,type UnitRetirementReasonV1} from "../../../../../🏗️build/🗄️cas/⚖️budget/🟦️.ts";
import {readCasUsageHintV1} from "../../../../../🏗️build/🗄️cas/🧹️collector/🟦️.ts";
import {casEffectiveCapBytesV1,casReserveBytesV1,measureCasPartitionV1} from "../../../../../🏗️build/🗄️cas/🌡️partition/🟦️.ts";
import {CAS_POLICY_V1,casTextV1} from "../../../../../🏗️build/🗄️cas/🧬️schema/🟦️.ts";
import {casRootV1} from "../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {statSync} from "node:fs";
import reclaimSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import {retireLocalStaleUnitsV1} from "../🪢️supersession/🟦️.ts";

const RECLAIM_V1=reclaimSchema as unknown as Readonly<{targetAboveReserveBytes:number;minimumBytes:number;maximumBytes:number;cooldownMilliseconds:number;texts:Readonly<Record<"reclaimStarted"|"reclaimFailed",Readonly<Record<"en"|"de",string>>>>}>;

/** 🏗️ The bytes to ask of the product's cache gc (build caches the ledger proves idle) so the partition holds the CAS hard reserve plus the schema's target again: nothing while it does or the partition is unknown, else the gap, at least the minimum and at most the maximum. @see ./🧬️schema/🔣️.json */
export function buildCacheReclaimBytesV1(facts:Pick<UnitRetirementFactsV1,"freeBytes"|"reserveBytes">):number{
 if(facts.freeBytes===undefined)return 0;
 const gap=facts.reserveBytes+RECLAIM_V1.targetAboveReserveBytes-facts.freeBytes;
 return gap<=0?0:Math.min(RECLAIM_V1.maximumBytes,Math.max(RECLAIM_V1.minimumBytes,gap));
}

/** 🏗️ A line of the build cache reclaim in one language, the `{name}` slots filled. */
export function buildCacheReclaimTextV1(id:"reclaimStarted"|"reclaimFailed",language:"en"|"de",values:Readonly<Record<string,string|number>>):string{
 return RECLAIM_V1.texts[id][language].replace(/\{(\w+)\}/gu,(_match,name:string)=>String(values[name]??""));
}

/** 🗓️ What the schedule reads of the host store before it decides: the bytes it holds (`undefined` when never measured), the cap in force, the free bytes of the partition and the hard reserve. */
export type UnitRetirementFactsV1=Readonly<{usedBytes:number|undefined;capBytes:number;freeBytes:number|undefined;reserveBytes:number}>;

/** 🗓️ The facts of this account's host store from its usage hint and the partition, the cap in force being the one the guard judges by (`casEffectiveCapBytesV1`). */
export async function readUnitRetirementFactsV1(environment:Readonly<Record<string,string|undefined>>=process.env):Promise<UnitRetirementFactsV1>{
 const root=casRootV1(environment),hint=await readCasUsageHintV1(root).catch(()=>undefined),partition=measureCasPartitionV1(root);
 if(partition===undefined)return{usedBytes:hint?.bytes,capBytes:CAS_POLICY_V1.capBytes,freeBytes:undefined,reserveBytes:0};
 return{usedBytes:hint?.bytes,capBytes:casEffectiveCapBytesV1(CAS_POLICY_V1,partition,hint?.bytes),freeBytes:partition.freeBytes,reserveBytes:casReserveBytesV1(CAS_POLICY_V1,partition)};
}

/** 🗓️ What the schedule tells of itself without a log line: the passes it ran, how many retired nothing under pressure in a row, how long the next pressure pass waits for that and what the last pass retired (`undefined` before the first). */
export type UnitRetirementProgressV1=Readonly<{passes:number;futilePasses:number;waitMilliseconds:number;lastRemoved:number|undefined}>;

/** 🗓️ Runs the unit cache retirement of one cache root on a schedule of its own, whatever builds run: `tick` (called by a role that lives as long as the machine does, every `tickMilliseconds`) asks `unitRetirementDueV1` and, when due, runs one pass through `retireLocalStaleUnitsV1` (the product pass, its interval check lifted, its mode the cache policy's) and tells in both languages why it ran and what it retired. At most one pass runs at a time, a failing pass is told and never ends the role; the stamp the watching collectors read is written by the pass itself, so a collector that wakes right after finds the interval spent. @see ../🪢️supersession/🟦️.ts */
export function createUnitRetirementScheduleV1(options:Readonly<{root:string;workspace:string;say(line:string):void;now?():number;facts?():Promise<UnitRetirementFactsV1>;retire?(root:string,nowMs:number,signal:AbortSignal|undefined,options:Readonly<{workspace:string;intervalMilliseconds:number}>):Promise<number>;signal?:AbortSignal;lastRunMs?:number;relieve?():Promise<unknown>;reclaim?(bytes:number):Promise<unknown>}>):Readonly<{tick():Promise<UnitRetirementReasonV1|undefined>;settle():Promise<void>;progress():UnitRetirementProgressV1}>{
 const now=options.now??Date.now,facts=options.facts??(()=>readUnitRetirementFactsV1()),retire=options.retire??((root,nowMs,signal,rest)=>retireLocalStaleUnitsV1(root,nowMs,signal,rest));

 let lastReclaimMs:number|undefined,lastRunMs=options.lastRunMs,running:Promise<void>|undefined,futile:UnitRetirementFutileV1|undefined,passes=0,lastRemoved:number|undefined;
 if(lastRunMs===undefined)try{lastRunMs=statSync(join(options.root,"retire.stamp")).mtimeMs;}catch{}
 const gib=(value:number|undefined):number=>value===undefined?0:Math.round(value/1073741824*100)/100,reasons={interval:"retirementReasonInterval","high-watermark":"retirementReasonHighWatermark",reserve:"retirementReasonReserve"} as const;
 return Object.freeze({
  async tick(){
   const at=now(),known=await facts().catch(()=>undefined);
   if(known===undefined)return undefined;
   if(unitRetirementPressureV1(known)===undefined)futile=undefined;
   const due=unitRetirementDueV1({nowMs:at,lastRunMs,running:running!==undefined,usedBytes:known.usedBytes,capBytes:known.capBytes,freeBytes:known.freeBytes,reserveBytes:known.reserveBytes,...futile===undefined?{}:{futile}},CAS_ADMISSION_V1);
   if(!due.run||due.reason===undefined)return undefined;
   const reason=due.reason;lastRunMs=at;
   running=(async()=>{
    try{
     const removed=await retire(options.root,at,options.signal,{workspace:options.workspace,intervalMilliseconds:0});
     passes++;lastRemoved=removed;
     const line=(language:"en"|"de")=>casTextV1("retirementStarted",language,{reason:casTextV1(reasons[reason],language),usedGib:gib(known.usedBytes),capGib:gib(known.capBytes),freeGib:gib(known.freeBytes),removed});
     options.say(line("en")+" / "+line("de"));
     const wanted=buildCacheReclaimBytesV1(known);
     if(options.reclaim!==undefined&&wanted>0&&(lastReclaimMs===undefined||now()-lastReclaimMs>=RECLAIM_V1.cooldownMilliseconds)){
      lastReclaimMs=now();
      const values=(error?:string)=>({freeGib:gib(known.freeBytes),reserveGib:gib(known.reserveBytes),wantGib:gib(wanted),error:error??""}),both=(id:"reclaimStarted"|"reclaimFailed",error?:string)=>buildCacheReclaimTextV1(id,"en",values(error))+" / "+buildCacheReclaimTextV1(id,"de",values(error));
      options.say(both("reclaimStarted"));
      await options.reclaim(wanted).catch((error:unknown)=>options.say(both("reclaimFailed",errorTextV1(error,"en"))));
     }
     if(removed>0||reason==="interval")futile=undefined;
     else{
      futile={passes:(futile?.passes??0)+1,usedBytes:known.usedBytes,capBytes:known.capBytes,atMs:now()};
      const wait=Math.round(unitRetirementBackoffV1(futile.passes)/1000),futileLine=(language:"en"|"de")=>casTextV1("retirementFutile",language,{usedGib:gib(known.usedBytes),capGib:gib(known.capBytes),passes:futile!.passes,waitSeconds:wait});
      options.say(futileLine("en")+" / "+futileLine("de"));
      if(options.relieve!==undefined)await options.relieve().catch((error:unknown)=>options.say(`cache store relief failed: ${errorTextV1(error,"en")} / Entlastung des Cache-Speichers fehlgeschlagen: ${errorTextV1(error,"de")}`));
     }
    }catch(error){options.say(`unit cache retirement failed: ${errorTextV1(error,"en")} / Ausmusterung des Einheiten-Caches fehlgeschlagen: ${errorTextV1(error,"de")}`);}
    finally{running=undefined;}
   })();
   return reason;
  },
  settle:async()=>{await running;},
  progress:()=>Object.freeze({passes,futilePasses:futile?.passes??0,waitMilliseconds:futile===undefined?0:unitRetirementBackoffV1(futile.passes),lastRemoved}),
 });
}
