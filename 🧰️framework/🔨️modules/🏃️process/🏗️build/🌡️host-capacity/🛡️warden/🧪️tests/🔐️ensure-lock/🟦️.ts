import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./schema.json";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import rows from "./🔣️.json";
import {ensureHostWardenV1,wardenLockHolderV1,wardenProcessStartV1,hostWardenDirectoryV1} from "../../🔁️loop/🟦️.ts";
import recovery from "./recovery.json" with {type:"json"};
import {exerciseWardenEnsure} from "./recovery.ts";
import pending from "./pending.json" with {type:"json"};
import {exercisePendingWarden} from "./pending.ts";

test("lock ownership equals the independent SQLite birth rule",()=>{expect(new Ajv().validate(schema,rows)).toBe(true);const db=new Database(":memory:");try{for(const row of rows){const lock=row.valid?{pid:42,start:row.recorded}:{pid:0,start:row.recorded};const actual=wardenLockHolderV1(lock,{alive:()=>row.alive,start:()=>row.observed});const oracle=db.query("select ?1 and ?2 and (?3='' or ?3=?4) as held").get(Number(row.valid),Number(row.alive),row.recorded,row.observed) as {held:number};expect(actual===42,row.name).toBe(row.expected);expect(Boolean(oracle.held),row.name).toBe(row.expected);}}finally{db.close();}});

test("stale state honors a live lock but permits reused birth recovery",()=>{
 const dir=mkdtempSync(join(tmpdir(),"warden-ensure-")),actual=hostWardenDirectoryV1(dir);
 mkdirSync(actual,{recursive:true});
 let spawned=0;
 try{
  const birth=wardenProcessStartV1(process.pid);
  if(!birth)throw Error("process birth unavailable");
  const run=()=>ensureHostWardenV1({directory:dir,code:"current",nowMs:1000000,memoise:false,spawn:()=>{spawned++;}});
  writeFileSync(join(actual,"state.json"),JSON.stringify({pid:process.pid,atMs:0,code:"old"}));
  writeFileSync(join(actual,"lock.json"),JSON.stringify({pid:process.pid,start:birth}));
  expect(run()).toEqual({started:false,reason:"running"});
  expect(spawned).toBe(0);
  writeFileSync(join(actual,"lock.json"),JSON.stringify({pid:process.pid,start:birth+"-old"}));
  expect(run()).toEqual({started:true,reason:"spawned"});
  expect(spawned).toBe(1);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

for(const row of recovery)test(row.name,()=>{
 const dir=mkdtempSync(join(tmpdir(),"warden-ensure-loss-"));
 try{
  expect(exerciseWardenEnsure(dir,row.steps)).toEqual(row.steps.map(step=>({
   reason:step.outcome,started:step.outcome==="spawned",forks:step.forks,
  })));
 }finally{rmSync(dir,{recursive:true,force:true});}
});

for(const row of pending)test(row.name,()=>{
 const dir=mkdtempSync(join(tmpdir(),"warden-ensure-pending-"));
 try{
  expect(exercisePendingWarden(dir,row.steps)).toEqual(row.steps.map(step=>
   step.reason===undefined?{forks:step.forks}:{reason:step.reason,forks:step.forks}));
 }finally{rmSync(dir,{recursive:true,force:true});}
});
