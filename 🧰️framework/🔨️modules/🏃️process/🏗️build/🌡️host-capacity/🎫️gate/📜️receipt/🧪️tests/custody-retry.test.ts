import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./custody-retry.json" with {type:"json"};

test("custody retry vectors agree with an independent SQLite decision",()=>{
 const db=new Database(":memory:");
 try{
  const decide=db.query("SELECT CASE WHEN ? IN ('none','would-block') THEN CASE WHEN ? < 100 THEN 'retry' ELSE 'timeout' END ELSE ? END AS result");
  for(const row of fixture.cases)expect((decide.get(row.kind,row.elapsed,row.kind) as {result:string}).result,row.id).toBe(row.expected);
 }finally{db.close();}
});
