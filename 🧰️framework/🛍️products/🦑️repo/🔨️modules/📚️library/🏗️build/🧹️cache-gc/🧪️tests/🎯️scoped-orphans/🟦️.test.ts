import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {cacheArgumentsV1} from "../../⌨️command/🟦️.ts";
import {runGlobalOrphanSweepsV1} from "../../⌨️command/🧹️orphan-scope/🟦️.ts";

test("orphan sweeps follow scope and dry-run vectors",async()=>{
 const rows=JSON.parse(readFileSync(new URL("./cases.json",import.meta.url),"utf8")) as {id:string;scoped:boolean;dry:boolean;sweeps:number;args:string[]}[];
 const db=new Database(":memory:");
 try{
  const oracle=db.query("select case when ? or ? then 0 else 2 end as sweeps");
  for(const row of rows){
   let called=0;
   await runGlobalOrphanSweepsV1(cacheArgumentsV1(row.args),async()=>{called++},async()=>{called++});
   const expected=(oracle.get(Number(row.scoped),Number(row.dry)) as {sweeps:number}).sweeps;
   expect(called,row.id).toBe(row.sweeps);
   expect(called,row.id).toBe(expected);
  }
 }finally{db.close();}
});
