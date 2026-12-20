import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./prepare-child.json" with {type:"json"};

test("child preparation requires the current exact booking and its uninterrupted owner",()=>{
 using sql=new Database(":memory:");
 const judge=sql.query<{status:string},[string,number,number,number,number]>(`select case
  when ?4 or ?1 in ('preempted','missing') then 'stopped'
  when ?2<>?5 or ?3>?5 then 'refused' else 'prepared' end as status`);
 for(const row of fixture.cases)
  expect(judge.get(row.row,row.offered,row.minimum,Number(row.cancelled),fixture.paid)!.status,row.name).toBe(row.result);
});
