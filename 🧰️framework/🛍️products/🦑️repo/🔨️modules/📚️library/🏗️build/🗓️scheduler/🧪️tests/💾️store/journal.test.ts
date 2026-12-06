import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import cases from "./journal.json" with {type:"json"};
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../🟦️.ts";

test("scheduler recovery preserves complete records and repairs only an interrupted append",async()=>{
 using db=new Database(":memory:");
 const valid=db.query("select json_valid(?) as valid");
 const contiguous=db.query("select json_extract(?, '$.n') = ? as contiguous");
 for(const row of cases){
  const lines=row.journal.split("\n");
  const permitted=lines.every((line,i)=>!line||((valid.get(line) as {valid:number}).valid
   ?Boolean((contiguous.get(line,i+1) as {contiguous:number}).contiguous):i===lines.length-1));
  expect(permitted,row.name).toBe(row.accepted);
  const directory=mkdtempSync(join(tmpdir(),"scheduler-journal-"));
  try{
   const file=join(directory,"log.ndjson");
   writeFileSync(file,row.journal);
   const store=createFileSchedulerStoreV1(directory,SCHEDULER_POLICY_V1,{host:()=>({budgetMegabytes:10000})});
   const transaction=store.transact((_state,at)=>({events:[{type:"heartbeat",ticket:"absent",at}],result:0}));
   if(row.accepted){expect(await transaction).toBe(0);expect(readFileSync(file,"utf8").trimEnd().split("\n").map(line=>JSON.parse(line).n)).toEqual(row.name==="complete"?[1,2,3]:[1,2]);}
   else{await expect(transaction).rejects.toThrow();expect(readFileSync(file,"utf8")).toBe(row.journal);}
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});
