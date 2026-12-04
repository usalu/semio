import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import {concurrentEditOfV1,retryOnConcurrentEditV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {observeCargoPhysicalV1,type CargoPhysicalObservationsV1} from "../🟦️.ts";
import fixture from "./🔣️disappearance.json" with {type:"json"};

test("Cargo physical disappearance retries only with same-pass presence evidence",async()=>{
 const db=new Database(":memory:"),root=join(process.cwd(),"fixture"),path=join(root,"derive-root"),other=join(root,"missing"),directory={isDirectory:()=>true,isFile:()=>false,isSymbolicLink:()=>false},entry={...directory,name:"derive-root"};
 try{for(const row of fixture){let calls=0,failure:unknown;const original=Object.assign(new Error(row.code),{code:row.code,path:row.samePath?path:other});
  try{await retryOnConcurrentEditV1("build",async()=>{calls++;const observations:CargoPhysicalObservationsV1=new Map();if(calls===1){if(row.evidence==="state")observeCargoPhysicalV1(observations,"state",path,()=>directory);if(row.evidence==="presence"||row.evidence==="absent")observeCargoPhysicalV1(observations,"presence",path,()=>row.evidence==="presence");if(row.evidence==="list")observeCargoPhysicalV1(observations,"list",path,()=>[]);if(row.evidence==="parent-list")observeCargoPhysicalV1(observations,"list",root,()=>[entry]);try{observeCargoPhysicalV1(observations,"state",path,()=>{throw original;});}catch(error){const edit=concurrentEditOfV1(error);if(row.retry)expect(edit).toMatchObject({reason:"vanished",path});else expect(error).toBe(original);throw error;}}else expect(observations.size).toBe(0);},{sleep:async()=>{},onRetry:()=>{},modifiedAgeMs:()=>10000});}catch(error){failure=error;}
  const oracle=db.query("select (?1 = 'ENOENT' and ?2 and ?3 in ('state','presence','list','parent-list')) as retry").get(row.code,Number(row.samePath),row.evidence) as {retry:number};expect(Boolean(oracle.retry)).toBe(row.retry);expect(calls).toBe(row.retry?2:1);expect(failure===undefined).toBe(row.retry);
 }}finally{db.close();}
});
