import {join} from "node:path";
import {errorTextV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {CAS_ADMISSION_V1,unitRetirementBackoffV1,unitRetirementDueV1,unitRetirementPressureV1,type UnitRetirementFutileV1,type UnitRetirementReasonV1} from "../../../../../🏗️build/🗄️cas/⚖️budget/🟦️.ts";
import {readCasUsageHintV1} from "../../../../../🏗️build/🗄️cas/🧹️collector/🟦️.ts";
import {casEffectiveCapBytesV1,casReserveBytesV1,casRoleFloorBytesV1,measureCasPartitionV1} from "../../../../../🏗️build/🗄️cas/🌡️partition/🟦️.ts";
import {CAS_POLICY_V1,casTextV1} from "../../../../../🏗️build/🗄️cas/🧬️schema/🟦️.ts";
import {casRootV1} from "../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {spawn} from "node:child_process";
import {readFileSync,statSync,writeFileSync} from "node:fs";
import reclaimSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import {retireLocalStaleUnitsV1} from "../🪢️supersession/🟦️.ts";

const RECLAIM_V1=reclaimSchema as unknown as Readonly<{targetAboveReserveBytes:number;minimumBytes:number;maximumBytes:number;cooldownMilliseconds:number;squeezedUnusedMilliseconds:number;stampFile:string;errorTailCharacters:number;texts:Readonly<Record<"reclaimStarted"|"reclaimFailed"|"stampFailed",Readonly<Record<"en"|"de",string>>>>}>;

/** 🏗️ The bytes to ask of the product's cache gc (build caches the ledger proves idle): nothing while the partition holds the CAS hard reserve or is unknown, else the gap to the reserve plus the schema's target, at least the minimum and at most the maximum. The store grows into everything above that reserve, so a start above it would always be due and give the store nothing but room to fill. @see ./🧬️schema/🔣️.json */
export function buildCacheReclaimBytesV1(facts:Pick<UnitRetirementFactsV1,"freeBytes"|"reserveBytes">):number{
 if(facts.freeBytes===undefined)return 0;
 if(facts.freeBytes>=facts.reserveBytes)return 0;
 return Math.min(RECLAIM_V1.maximumBytes,Math.max(RECLAIM_V1.minimumBytes,facts.reserveBytes+RECLAIM_V1.targetAboveReserveBytes-facts.freeBytes));
}

/** ⏱️ Whether the cooldown since the last reclaim is over; a start that lies in the future (the clock went back) holds nothing. @see ./🧬️schema/🔣️.json */
export const buildCacheReclaimRestedV1=(nowMs:number,lastMs:number|undefined):boolean=>lastMs===undefined||lastMs>nowMs||nowMs-lastMs>=RECLAIM_V1.cooldownMilliseconds;

/** ⏱️ When the last reclaim of a unit cache root started, whichever process ran it: the milliseconds in its stamp file, `undefined` without a readable one. */
export function readBuildCacheReclaimStampV1(root:string):number|undefined{
 try{const text=readFileSync(join(root,RECLAIM_V1.stampFile),"utf8").trim();return /^\d{1,15}$/u.test(text)?Number(text):undefined;}catch{return undefined;}
}

/** 🏗️ A line of the build cache reclaim in one language, the `{name}` slots filled. */
export function buildCacheReclaimTextV1(id:"reclaimStarted"|"reclaimFailed"|"stampFailed",language:"en"|"de",values:Readonly<Record<string,string|number>>):string{
 return RECLAIM_V1.texts[id][language].replace(/\{(\w+)\}/gu,(_match,name:string)=>String(values[name]??""));
}

/** 🏗️ Runs the cache gc for a reclaim and settles when it ends. Its output is not held (a collection prints more than any buffer, and a full buffer used to end it halfway); a failure carries the last `errorTailCharacters` of its error output. */
export function runBuildCacheReclaimV1(command:string,args:readonly string[],options:Readonly<{cwd?:string;env?:Readonly<Record<string,string|undefined>>;signal?:AbortSignal}>={}):Promise<void>{
 return new Promise((done,fail)=>{
  const child=spawn(command,args,{...options.cwd===undefined?{}:{cwd:options.cwd},...options.env===undefined?{}:{env:options.env as NodeJS.ProcessEnv},...options.signal===undefined?{}:{signal:options.signal},windowsHide:true,stdio:["ignore","ignore","pipe"]});
  let tail="";child.stderr.setEncoding("utf8").on("data",(text:string)=>{tail=(tail+text).slice(-RECLAIM_V1.errorTailCharacters);});
  child.once("error",fail);
  child.once("close",(code,signal)=>code===0?done():fail(new Error(`${signal??code}: ${tail.trim()}`)));
 });
}

/** 🗓️ What the schedule reads of the host store before it decides: the bytes it holds (`undefined` when never measured), the cap in force, the free bytes of the partition, the hard reserve and, where the store also serves the fleet, the bytes its role needs at least. */
export type UnitRetirementFactsV1=Readonly<{usedBytes:number|undefined;capBytes:number;freeBytes:number|undefined;reserveBytes:number;roleFloorBytes?:number}>;

/** 🤏️ How long an entry of the local unit cache may stay unused while the store that also serves the fleet is squeezed (its cap in force lies below what its role needs at least): what the local cache holds leaves the fleet that much less room. `undefined` without a squeeze: the periods of the cache policy hold. @see ./🧬️schema/🔣️.json */
export const squeezedUnusedMillisecondsV1=(facts:Pick<UnitRetirementFactsV1,"capBytes"|"roleFloorBytes">):number|undefined=>facts.roleFloorBytes!==undefined&&facts.capBytes<facts.roleFloorBytes?RECLAIM_V1.squeezedUnusedMilliseconds:undefined;

/** 🗓️ The facts of this account's host store from its usage hint and the partition, the cap in force being the one the guard judges by (`casEffectiveCapBytesV1`). */
export async function readUnitRetirementFactsV1(environment:Readonly<Record<string,string|undefined>>=process.env):Promise<UnitRetirementFactsV1>{
 const root=casRootV1(environment),hint=await readCasUsageHintV1(root).catch(()=>undefined),partition=measureCasPartitionV1(root);
 if(partition===undefined)return{usedBytes:hint?.bytes,capBytes:CAS_POLICY_V1.capBytes,freeBytes:undefined,reserveBytes:0};
 const role=CAS_POLICY_V1.sizing.roles.find(row=>row.id===partition.role);
 return{usedBytes:hint?.bytes,capBytes:casEffectiveCapBytesV1(CAS_POLICY_V1,partition,hint?.bytes),freeBytes:partition.freeBytes,reserveBytes:casReserveBytesV1(CAS_POLICY_V1,partition),...role?.server===true?{roleFloorBytes:casRoleFloorBytesV1(CAS_POLICY_V1,role.id)}:{}};
}

/** 🗓️ What the schedule tells of itself without a log line: the passes it ran, how many retired nothing under pressure in a row, how long the next pressure pass waits for that and what the last pass retired (`undefined` before the first). */
export type UnitRetirementProgressV1=Readonly<{passes:number;futilePasses:number;waitMilliseconds:number;lastRemoved:number|undefined}>;

/** 🗓️ Runs the unit cache retirement of one cache root on a schedule of its own, whatever builds run: `tick` (called by a role that lives as long as the machine does, every `tickMilliseconds`) asks `unitRetirementDueV1` and, when due, runs one pass through `retireLocalStaleUnitsV1` (the product pass, its interval check lifted, its mode the cache policy's) and tells in both languages why it ran and what it retired. At most one pass runs at a time, a failing pass is told and never ends the role; the stamp the watching collectors read is written by the pass itself, so a collector that wakes right after finds the interval spent. @see ../🪢️supersession/🟦️.ts */
export function createUnitRetirementScheduleV1(options:Readonly<{root:string;workspace:string;say(line:string):void;now?():number;facts?():Promise<UnitRetirementFactsV1>;retire?(root:string,nowMs:number,signal:AbortSignal|undefined,options:Readonly<{workspace:string;intervalMilliseconds:number;unusedMilliseconds?:number}>):Promise<number>;signal?:AbortSignal;lastRunMs?:number;relieve?():Promise<unknown>;reclaim?(bytes:number):Promise<unknown>}>):Readonly<{tick():Promise<UnitRetirementReasonV1|undefined>;settle():Promise<void>;progress():UnitRetirementProgressV1}>{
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
     const unused=squeezedUnusedMillisecondsV1(known),removed=await retire(options.root,at,options.signal,{workspace:options.workspace,intervalMilliseconds:0,...unused===undefined?{}:{unusedMilliseconds:unused}});
     passes++;lastRemoved=removed;
     const line=(language:"en"|"de")=>casTextV1("retirementStarted",language,{reason:casTextV1(reasons[reason],language),usedGib:gib(known.usedBytes),capGib:gib(known.capBytes),freeGib:gib(known.freeBytes),removed});
     options.say(line("en")+" / "+line("de"));
     const wanted=buildCacheReclaimBytesV1(known);
     if(options.reclaim!==undefined&&wanted>0&&buildCacheReclaimRestedV1(now(),lastReclaimMs)&&buildCacheReclaimRestedV1(now(),readBuildCacheReclaimStampV1(options.root))){
      lastReclaimMs=now();
      try{writeFileSync(join(options.root,RECLAIM_V1.stampFile),String(lastReclaimMs));}
      catch(error){options.say(buildCacheReclaimTextV1("stampFailed","en",{error:errorTextV1(error,"en")})+" / "+buildCacheReclaimTextV1("stampFailed","de",{error:errorTextV1(error,"de")}));}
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
