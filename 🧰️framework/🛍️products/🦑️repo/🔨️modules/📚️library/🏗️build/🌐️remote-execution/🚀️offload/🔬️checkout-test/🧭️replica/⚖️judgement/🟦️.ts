import {randomUUID} from "node:crypto";
import {mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪪️ What the small record of one machine says about its heads. */
export type HeadRecordV1=Readonly<{sync:boolean;wallMs:number;manifestHeads?:string;driftAudit?:Readonly<{holding?:number}>}>;

/** 🚷️ The machines whose own record does not prove that they hold the heads of the authority: every one that is not in sync, has no recent record, names other heads or holds stale puts back. Whoever is not in it cannot be judged `diverged` in its heads, so it needs no full judgement. `undefined` when no authority has a recent record: then nothing is proven. Pure.
 * @see ../../../../../../🤝️shared-worktree/🩺️attest/🧬️schema/🔣️.json `HeadAuthority` */
export function unprovenHeadsV1(records:ReadonlyMap<string,HeadRecordV1|undefined>,authorities:readonly string[],nowMs:number,recentMilliseconds:number):ReadonlySet<string>|undefined{
 const recent=(row:HeadRecordV1|undefined):row is HeadRecordV1=>row!==undefined&&row.sync&&Math.abs(nowMs-row.wallMs)<=recentMilliseconds;
 const settled=authorities.map(origin=>records.get(origin)).find(row=>recent(row)&&row.manifestHeads!==undefined);
 if(settled===undefined)return undefined;
 return new Set([...records].filter(([origin,row])=>!authorities.includes(origin)&&!(recent(row)&&row.manifestHeads===settled.manifestHeads&&(row.driftAudit?.holding??0)===0)).map(([origin])=>origin));
}

type RecordV1=Readonly<{takenMs:number;origins:ReadonlySet<string>}>;

/** 🧠️ What one observer remembers itself, for a checkout whose record cannot be written. */
export type HeadJudgementMemoryV1={record?:RecordV1};

/** 🗃️ The recorded judgement of a store that is at most `staleMilliseconds` old; `undefined` when there is none, it is torn, of another store or from the future. */
export function readHeadJudgementV1(file:string,store:string,nowMs:number,staleMilliseconds:number):RecordV1|undefined{
 try{
  const record=JSON.parse(readFileSync(file,"utf8")) as {store:string;takenMs:number;origins:readonly string[]},age=nowMs-record.takenMs;
  if(validateJsonSchemaSubset({$ref:"#/definitions/Record"},record,schema as never).length||record.store!==store||age<0||age>=staleMilliseconds)return undefined;
  return Object.freeze({takenMs:record.takenMs,origins:new Set(record.origins)});
 }catch{return undefined;}
}

/** 🖊️ Writes the record at once, so that a process that ends right after its question has left it for the next one; a record that cannot be written costs only a reading. */
function writeHeadJudgementV1(file:string,store:string,record:RecordV1):void{
 const staged=`${file}.${randomUUID()}.tmp`;
 try{mkdirSync(dirname(file),{recursive:true});writeFileSync(staged,JSON.stringify({version:1,store,takenMs:record.takenMs,origins:[...record.origins]}));renameSync(staged,file);}
 catch{rmSync(staged,{force:true});}
}

/** ⚖️ Which machines must not take remote work because of their heads. A complete judgement younger than `freshMilliseconds` is taken as it is, also one of another process; else the complete one is asked for. When that does not come in time, the recorded one counts until `staleMilliseconds`, and without one every machine that its own record does not prove ({@link unprovenHeadsV1}). `undefined` when neither says anything: then nobody is trusted. */
export async function headJudgementV1(input:Readonly<{memory?:HeadJudgementMemoryV1;file:string;store:string;now:()=>number;freshMilliseconds:number;staleMilliseconds:number;full:()=>Promise<ReadonlySet<string>|undefined>;unproven:()=>Promise<ReadonlySet<string>|undefined>}>):Promise<ReadonlySet<string>|undefined>{
 const recorded=():RecordV1|undefined=>{
  const known=readHeadJudgementV1(input.file,input.store,input.now(),input.staleMilliseconds),own=input.memory?.record,age=own===undefined?-1:input.now()-own.takenMs;
  return own!==undefined&&age>=0&&age<input.staleMilliseconds&&own.takenMs>(known?.takenMs??-1)?own:known;
 },held=recorded();
 if(held!==undefined&&input.now()-held.takenMs<input.freshMilliseconds)return held.origins;
 const takenMs=input.now(),quick=input.unproven().catch(()=>undefined),origins=await input.full().catch(()=>undefined);
 if(origins!==undefined){const record={takenMs,origins};if(input.memory!==undefined)input.memory.record=record;writeHeadJudgementV1(input.file,input.store,record);return origins;}
 return recorded()?.origins??await quick;
}
