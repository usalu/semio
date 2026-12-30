import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./dwg-classes-allocation-contract.json" with {type:"json"};
const db=new Database(":memory:");
db.exec("CREATE TABLE moves(step INTEGER, oldlen INTEGER); CREATE TABLE bytes(pos INTEGER, val INTEGER)");
const move=db.query("INSERT INTO moves VALUES(?,?)"), put=db.query("INSERT INTO bytes VALUES(?,?)");
const totals=db.query("SELECT coalesce(sum(oldlen),0) total, coalesce(max(oldlen),0) maximum FROM moves");
const read=db.query("SELECT val FROM bytes ORDER BY pos");
test("synthetic growth schedules show relocation separately from the copy quantum",()=>{
 for(const c of fixture.cases){
  db.exec("DELETE FROM moves; DELETE FROM bytes");
  let cap=0,n=0,stage=0,moved=0,max=0;const pages:number[][]=[];
  for(const [step,value] of fixture.bytes.entries()){
   if(c.kind==="vec" && n===cap){
    const target=c.capacity![stage++];if(target===undefined)throw Error("capacity");
    moved+=n;max=Math.max(max,n);move.run(step,n);cap=target;
   }
   if(c.kind==="segmented"){if(n % (c.page!) === 0)pages.push([]);pages.at(-1)!.push(value)}
   put.run(n++,value);
  }
  expect(moved).toBe(c.payloadRelocated);
  expect(max).toBe(c.maxRelocatedInTurn);
  expect(totals.get()).toEqual({total:moved,maximum:max});
  expect((read.all() as {val:number}[]).map(r=>r.val)).toEqual(fixture.bytes);
  if(c.kind==="segmented")expect(fixture.bytes.map((_,i)=>pages[Math.floor(i/c.page!)]![i%c.page!])).toEqual(fixture.bytes);
 }
 db.close();
});
