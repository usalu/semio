import {randomUUID} from "node:crypto";
import {readFileSync} from "node:fs";
import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {dirname} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The closed bounds of the census record.
 * @see ./🧬️schema/🔣️.json */
export const READY_CENSUS_POLICY_V1=schema.definitions.Policy.const;

type CensusRowV1=Readonly<{origin:string;liveness:string}>;
type CensusInputV1<Row>=Readonly<{file:string;store:string;now:()=>number;live:()=>Promise<readonly Row[]>;refresh:(signal:AbortSignal)=>Promise<readonly Row[]>}>;
const refreshing=new Map<string,Promise<void>>();

/** 🗃️ The usable record of a store: `undefined` when there is none, it is torn or invalid, of another store, from the future or older than `usableMilliseconds`. */
export function readReadyCensusV1<Row extends CensusRowV1>(file:string,store:string,nowMs:number):Readonly<{takenMs:number;rows:readonly Row[]}>|undefined{
 try{
  const record=JSON.parse(readFileSync(file,"utf8")) as {store:string;takenMs:number;rows:readonly Row[]};
  if(validateJsonSchemaSubset({$ref:"#/definitions/Record"},record,schema as never).length||record.store!==store)return undefined;
  const age=nowMs-record.takenMs;
  return age<0||age>READY_CENSUS_POLICY_V1.usableMilliseconds?undefined:{takenMs:record.takenMs,rows:record.rows};
 }catch{return undefined;}
}

async function writeReadyCensusV1(file:string,store:string,takenMs:number,rows:readonly CensusRowV1[]):Promise<void>{
 if(rows.length===0)return;
 const staged=`${file}.${randomUUID()}.tmp`;
 try{
  await mkdir(dirname(file),{recursive:true});
  await writeFile(staged,JSON.stringify({version:1,store,takenMs,rows}));
  await rename(staged,file);
 }catch{await rm(staged,{force:true}).catch(()=>undefined);}
}

/** 🌙️ Settles when the background read of a record, if one runs, has ended. */
export function settleReadyCensusV1(file:string):Promise<void>{return refreshing.get(file)??Promise.resolve();}

function refreshReadyCensusV1<Row extends CensusRowV1>(input:CensusInputV1<Row>):void{
 if(refreshing.has(input.file))return;
 const takenMs=input.now();
 refreshing.set(input.file,input.refresh(AbortSignal.timeout(READY_CENSUS_POLICY_V1.refreshMilliseconds)).then(rows=>writeReadyCensusV1(input.file,input.store,takenMs,rows)).catch(()=>undefined).finally(()=>refreshing.delete(input.file)));
}

/** 🩺️ The worker census a choice is made from: the usable record at once (read again in the background once it is no longer fresh), else the live read, which becomes the record. */
export async function readyCensusV1<Row extends CensusRowV1>(input:CensusInputV1<Row>):Promise<readonly Row[]>{
 const record=readReadyCensusV1<Row>(input.file,input.store,input.now());
 if(record!==undefined){
  if(input.now()-record.takenMs>READY_CENSUS_POLICY_V1.freshMilliseconds)refreshReadyCensusV1(input);
  return record.rows;
 }
 const takenMs=input.now(),rows=await input.live();
 await writeReadyCensusV1(input.file,input.store,takenMs,rows);
 return rows;
}
