import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import waitRecord from "./🧬️schema/🔣️.json" with {type:"json"};
import {mkdirSync,readdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {randomUUID} from "node:crypto";
import {ownProcessIdentityV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {alive,hostCapacityDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {formatWaitV1,waitNameV1,waitValuesV1,type UnitWaitV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/⏳️waits/🟦️.ts";
import admission from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const WAITS_V1=admission.definitions.Policy.const.waits,FOLDER_V1="unit-waits",BROKER_ID_V1=/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/u;

/** ⏳️ What one broker (a cargo invocation) publishes of its waiting compile units: the rows, when and by which process. */
export type UnitWaitRecordV1=Readonly<{v:1;pid:number;brokerId:string;startMs?:number;atMs:number;rows:readonly UnitWaitV1[]}>;

/** ✍️ Publishes the waiting units of this process atomically below the gate directory (`unit-waits/<pid>-<brokerId>.json`); no rows removes the file. */
export function writeUnitWaitsV1(directory:string,brokerId:string,rows:readonly UnitWaitV1[],nowMs:number=Date.now(),pid:number=process.pid):void{
 if(!BROKER_ID_V1.test(brokerId))throw refuseBuildV1("invalid","host-capacity.invalid-broker-identity");
 const folder=join(directory,FOLDER_V1),path=join(folder,`${pid}-${brokerId}.json`);
 if(rows.length===0){rmSync(path,{force:true});return;}
 mkdirSync(folder,{recursive:true});
 const record:UnitWaitRecordV1={v:1,pid,brokerId,...pid===process.pid?{startMs:ownProcessIdentityV1().startMs}:{},atMs:nowMs,rows},temporary=`${path}.${randomUUID()}.tmp`;
 try{writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,path);}finally{rmSync(temporary,{force:true});}
}

/** 📖️ Observes fresh publications of live brokers without changing their files. */
export function readUnitWaitsV1(directory:string,nowMs:number=Date.now(),isAlive:(pid:number,startMs?:number)=>boolean=alive):readonly UnitWaitRecordV1[]{
 const folder=join(directory,FOLDER_V1),records:UnitWaitRecordV1[]=[];
 let entries;
 try{entries=readdirSync(folder,{withFileTypes:true});}catch{return records;}
 for(const entry of entries){
  if(!entry.isFile()||!/^\d+-[0-9a-f-]+\.json$/u.test(entry.name))continue;
  let value:unknown;
  try{value=JSON.parse(readFileSync(join(folder,entry.name),"utf8"));}catch{continue;}
  if(validateJsonSchemaSubset(waitRecord,value).length)continue;
  const record=value as UnitWaitRecordV1;
  if(!BROKER_ID_V1.test(record.brokerId)||entry.name!==`${record.pid}-${record.brokerId}.json`||record.atMs>nowMs||nowMs-record.atMs>3*WAITS_V1.publishMilliseconds||!isAlive(record.pid,record.startMs))continue;
  records.push(record);
 }
 return records.sort((left,right)=>left.pid-right.pid||(left.brokerId<right.brokerId?-1:left.brokerId>right.brokerId?1:0));
}

/** 📣️ The `repo capacity status` lines of the waiting units, one per unit, in the given language. */
export function unitWaitLinesV1(language:"en"|"de",records:readonly UnitWaitRecordV1[],nowMs:number=Date.now()):string[]{
 const lines:string[]=[];
 for(const record of records)for(const row of record.rows){
  const seconds=row.seconds+Math.max(0,Math.round((nowMs-record.atMs)/1000)),values={...waitValuesV1(row),seconds},name=waitNameV1(row);
  lines.push(formatWaitV1(language,"row",{pid:record.pid,text:formatWaitV1(language,name,values)}));
 }
 return lines;
}

/** 📤️ The broker port that publishes into the gate directory of the environment; a failing write never disturbs a build. */
export function createUnitWaitPublisherV1(environment:NodeJS.ProcessEnv=process.env):(rows:readonly UnitWaitV1[])=>void{
 const brokerId=randomUUID(),settings={...environment};
 return rows=>{try{writeUnitWaitsV1(hostCapacityDirectoryV1(settings),brokerId,rows);}catch{return;}};
}
