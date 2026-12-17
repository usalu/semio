import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./accounted-grants.json" with { type:"json" };
import { retainChargedHostGrantsV1 } from "../📖️status/🟦️.ts";

test("the live grant projection matches the independent SQLite owner oracle",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){
  db.run("drop table if exists grants");db.run("create table grants (ordinal integer, id text, operation text, boot integer, pid integer, start integer, lent integer, foreign_row integer)");
  const observed="observedStart" in row?row.observedStart:50;
  row.grants.forEach((g:any,i:number)=>db.run("insert into grants values (?,?,?,?,?,?,?,?)",[i,g.id,g.operation,g.bootAtMs??null,g.pid??null,g.startMs??null,Number(g.lentSinceMs!==undefined),Number(g.foreign!==undefined)]));
  const expected=db.query("select s.id from grants s where s.operation != 'unadmitted-run' or s.foreign_row=1 or s.lent=1 or s.boot <= 0 or s.pid <= 0 or s.start <= 0 or s.boot is null or s.pid is null or s.start is null or not exists (select 1 from grants e where e.operation != 'unadmitted-run' and e.foreign_row=0 and e.lent=0 and e.boot=s.boot and e.pid=s.pid and e.start=s.start and e.start=?) order by s.ordinal").all(observed) as {id:string}[];
  const actual=retainChargedHostGrantsV1(row.grants as never,()=>observed??undefined).map(g=>g.id);
  expect(actual,row.id).toEqual(row.expected);expect(actual,row.id).toEqual(expected.map(x=>x.id));
 }}finally{db.close();}
});
