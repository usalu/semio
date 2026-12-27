import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./accounted-grants.json" with { type:"json" };
import { retainChargedHostGrantsV1 } from "../📖️status/🟦️.ts";

test("the live grant projection matches the independent SQLite owner oracle",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){
  db.run("drop table if exists grants");db.run("create table grants (ordinal integer, id text, operation text, boot integer, pid integer, start integer, lent integer, foreign_row integer, priority text, retained integer, reserved integer)");
  const observed="observedStart" in row?row.observedStart:50;
  row.grants.forEach((g:any,i:number)=>db.run("insert into grants values (?,?,?,?,?,?,?,?,?,?,?)",[i,g.id,g.operation,g.bootAtMs??null,g.pid??null,g.startMs??null,Number(g.lentSinceMs!==undefined),Number(g.foreign!==undefined),g.priority??null,Number(g.retainReservation===true),g.reservedMegabytes??0]));
  const expected=db.query("select s.id from grants s where not (s.operation='unadmitted-run' and s.foreign_row=0 and s.lent=0 and coalesce(s.boot,0)>0 and coalesce(s.pid,0)>0 and coalesce(s.start,0)>0 and (exists (select 1 from grants e where e.operation!='unadmitted-run' and e.foreign_row=0 and e.lent=0 and e.boot=s.boot and e.pid=s.pid and e.start=s.start and e.start IS ?1) or (coalesce(s.priority,'')='lent' and s.retained=1 and s.start IS ?1 and exists (select 1 from grants e where e.operation='unadmitted-run' and e.foreign_row=0 and e.lent=0 and e.priority='lent' and e.retained=1 and e.boot=s.boot and e.pid=s.pid and e.start=s.start and (e.reserved>s.reserved or (e.reserved=s.reserved and e.ordinal<s.ordinal)))))) order by s.ordinal").all(observed) as {id:string}[];
  const approximate="approximateStart" in row?row.approximateStart:observed;
  const actual=retainChargedHostGrantsV1(row.grants as never,()=>approximate??undefined,()=>observed??undefined).map(g=>g.id);
  expect(actual,row.id).toEqual(row.expected);expect(actual,row.id).toEqual(expected.map(x=>x.id));
 }}finally{db.close();}
});
