import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./dwg-classes-outer-turn.json" with {type:"json"};
const db=new Database(":memory:");
const query=db.query("SELECT CASE WHEN ?3 IS NULL THEN ?1 ELSE min(?1, ?2 * ?3) END AS steps, CASE WHEN ?3 IS NULL OR ?1 <= ?2 * ?3 THEN 'complete' ELSE 'cancelled' END AS result");
function model(row:any){
 let steps=0,turns=0,completed=false,remainingTicket=row.total;
 while(steps<row.total){
  if(row.cancelAfter!==null&&turns===row.cancelAfter)return {steps,result:"cancelled"};
  for(let fuel=0;fuel<row.fuel&&steps<row.total;fuel++){if(remainingTicket<=0)throw Error("renewed ticket");remainingTicket--;steps++}
  turns++;
 }
 completed=true;return {steps,result:completed?"complete":"cancelled"};
}
test("inline and paged share paid outer-turn cancellation boundaries",()=>{
 for(const c of fixture.cases){
  expect(model(c)).toEqual(c.expected);
  expect(query.get(c.total,c.fuel,c.cancelAfter)).toEqual(c.expected);
 }
 db.close();
});
