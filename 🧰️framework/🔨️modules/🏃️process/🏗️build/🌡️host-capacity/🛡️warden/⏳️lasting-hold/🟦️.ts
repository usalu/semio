import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readFileSync,renameSync,writeFileSync} from "node:fs";
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** 📜️ How long the warden looks back, from which share on a hold lasts, and how old its record may be. */
export const LASTING_HOLD_POLICY_V1=schema.definitions.Policy.const;
/** ⏳️ How long the warden held new work back, minute by minute: `[minute since 1970, milliseconds held in it]`, the oldest first. It lies in a file of its own beside the state of the warden: programs that were built earlier check that state strictly and would read no hold at all from one with a new field. */
export type LastingHoldV1=Readonly<{version:1;atMs:number;held:readonly (readonly [minute:number,milliseconds:number])[]}>;
const P=LASTING_HOLD_POLICY_V1,MINUTE=60000;

/** ✍️ Notes that the warden has held (or not) since it last looked. A time longer than `maximumGapMilliseconds` between two looks counts only up to that: nobody knows what was in between. Pure.
 * @see ./🧪️tests/🐍️.py */
export function noteLastingHoldV1(record:LastingHoldV1|undefined,hold:boolean,nowMs:number):LastingHoldV1{
 const first=Math.floor(nowMs/MINUTE)-P.minutes+1,rows=new Map((record?.held??[]).filter(([minute])=>minute>=first&&minute*MINUTE<=nowMs)),since=record===undefined||record.atMs>nowMs?nowMs:Math.max(record.atMs,nowMs-P.maximumGapMilliseconds);
 if(hold)for(let from=since;from<nowMs;){const minute=Math.floor(from/MINUTE),until=Math.min(nowMs,(minute+1)*MINUTE);if(minute>=first)rows.set(minute,Math.min(MINUTE,(rows.get(minute)??0)+until-from));from=until;}
 return Object.freeze({version:1,atMs:nowMs,held:Object.freeze([...rows].sort((left,right)=>left[0]-right[0]))});
}

/** ⚖️ Whether the hold of a machine lasts: it held for at least `shareBasisPoints` of the last `minutes`, by a record not older than `staleMilliseconds`. Time the warden did not see counts as free, so a fresh start never reads as a lasting hold. It says nothing about this moment: whether the warden holds NOW is the word of its state. Pure. */
export function lastingHoldOfV1(record:LastingHoldV1|undefined,nowMs:number):Readonly<{lasts:boolean;heldMinutes:number;minutes:number}>{
 const first=Math.floor(nowMs/MINUTE)-P.minutes+1,fresh=record!==undefined&&nowMs>=record.atMs&&nowMs-record.atMs<=P.staleMilliseconds,held=fresh?record.held.filter(([minute])=>minute>=first).reduce((sum,[,milliseconds])=>sum+milliseconds,0):0;
 return Object.freeze({lasts:held*10000>=P.minutes*MINUTE*P.shareBasisPoints,heldMinutes:Math.round(held/MINUTE),minutes:P.minutes});
}

/** 📖️ Reads the record of a warden directory; a missing, torn or foreign file is no record. */
export function readLastingHoldV1(wardenDirectory:string):LastingHoldV1|undefined{
 try{const value:unknown=JSON.parse(readFileSync(wardenDirectory+"/"+P.file,"utf8"));return validateJsonSchemaSubset(schema.definitions.Record as never,value).length===0?value as LastingHoldV1:undefined;}catch{return undefined;}
}

/** 🧭️ Keeps the record of one warden, across its restarts, and writes it at most every `writeMilliseconds`; a file that cannot be written costs the warden nothing. */
export function createLastingHoldV1(wardenDirectory:string):Readonly<{note(hold:boolean,nowMs:number):void}>{
 let record=readLastingHoldV1(wardenDirectory),written=-Infinity;const file=wardenDirectory+"/"+P.file;
 return Object.freeze({note:(hold:boolean,nowMs:number):void=>{
  record=noteLastingHoldV1(record,hold,nowMs);
  if(nowMs-written<P.writeMilliseconds&&nowMs>=written)return;
  written=nowMs;const temporary=`${file}.${process.pid}.tmp`;
  try{writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,file);}catch{}
 }});
}
