import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

test("close gate vectors match independent SQLite rule",()=>{
 const rows=JSON.parse(readFileSync(new URL("./close-gate.json",import.meta.url),"utf8")).cases;
 const db=new Database(":memory:");
 try{
  const query=db.query("select ? and not ? and ? is not null and ? not in ('Layout.Admission','Layout.CloseAdmission') as blocked");
  for(const row of rows){
   const actual=query.get(Number(row.mounted),Number(row.failure),row.stage,row.stage) as {blocked:number};
   expect(Boolean(actual.blocked),row.id).toBe(row.blocked);
  }
 }finally{db.close();}
});
