/** 🩻️ Contract: a worker process that is lost is reported with the way it ended, its exit code or its signal, so a loss names its cause without a second trial. The cases are the data file beside this one; the oracle is the status the operating system hands to a plain spawn of the same ending.
 * @see https://nodejs.org/api/child_process.html#event-exit */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {createFarmV1} from "../../🏊️pool/🟨️.mjs";
import table from "./🔣️.json" with {type:"json"};

const entry=join(import.meta.dir,"🧫️worker.mjs"),posix=process.platform!=="win32";
type Payload=Readonly<{exit?:number;signal?:string}>;

const plain=(payload:Payload):string=>{
 const ended=spawnSync(process.execPath,["-e",payload.signal===undefined?`process.exit(${payload.exit})`:`process.kill(process.pid,"${payload.signal}");setTimeout(()=>{},5000)`]);
 return ended.signal===null?`exited, code ${ended.status}`:`exited, signal ${ended.signal}`;
};

for(const row of table.cases as readonly Readonly<{name:string;payload:Payload;posix?:boolean;lost:string}>[])test.skipIf(row.posix===true&&!posix)(row.name,async()=>{
 const reports:string[]=[],farm=createFarmV1({entry,service:"file:///loss",session:{},workers:1,megabytes:512,report:((event:string,fields:Readonly<{reason?:string}>)=>{if(event==="lost")reports.push(String(fields.reason));}) as never} as never);
 try{
  const outcome=await farm.run(row.payload as never) as Readonly<{lost?:string}>;
  expect(outcome.lost).toBe(row.lost);
  expect(new Set(reports)).toEqual(new Set([row.lost]));
  expect(plain(row.payload)).toBe(row.lost);
 }finally{await farm.close();}
},60000);
