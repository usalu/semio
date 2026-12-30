import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {GRAPH_FARM_POLICY_V1,createFarmV1,farmCapClassesV1} from "../../../🏊️pool/🟨️.mjs";
import caps from "../🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),worker=join(here,"..","..","..","👷️worker","🟨️.mjs"),service=pathToFileURL(join(here,"..","🧫️fixtures","🟨️.mjs")).href;

for(const row of cases)test("the limit a job starts with: "+row.name,async()=>{
 const dir=mkdtempSync(join(tmpdir(),"farm-first-class-")),capped:Record<string,unknown>[]=[],db=new Database(":memory:");
 const pool=createFarmV1({entry:worker,service,session:{identity:"law"},workers:row.workers,megabytes:100000,capMegabytes:caps.capMegabytes,aloneCapMegabytes:caps.aloneCapMegabytes,environment:{...process.env},accept:(identity:unknown)=>identity==="law",report:(event:string,fields:Record<string,unknown>)=>{if(event==="capped")capped.push(fields);},footprintOf:async(pid:number)=>{try{return Number(readFileSync(join(dir,"pid-"+pid),"utf8"))*1048576;}catch{return undefined;}},policy:{...GRAPH_FARM_POLICY_V1,footprintMilliseconds:25,terminateGraceMilliseconds:1000}} as never);
 try{
  for(const[n,[name,megabytes]]of row.jobs.entries()){const answer=await pool.run({n,name,megabytes:[megabytes,megabytes,megabytes],delay:400,dir}) as {reply?:unknown};expect(answer.reply,row.name).toBeDefined();}
  const [base,,last]=farmCapClassesV1(caps.capMegabytes,caps.aloneCapMegabytes),{stopped}=db.query("SELECT CASE WHEN ?1=1 THEN count(CASE WHEN json_extract(value,'$[1]')>?3 THEN 1 END) ELSE count(DISTINCT CASE WHEN json_extract(value,'$[1]')>?2 THEN json_extract(value,'$[0]') END) END AS stopped FROM json_each(?4)").get(row.workers,base!,last!,JSON.stringify(row.jobs)) as {stopped:number};
  expect(capped.length,JSON.stringify(capped)).toBe(row.stopped);expect(stopped).toBe(row.stopped);
 }finally{db.close();await pool.close();rmSync(dir,{recursive:true,force:true});}
},60000);
