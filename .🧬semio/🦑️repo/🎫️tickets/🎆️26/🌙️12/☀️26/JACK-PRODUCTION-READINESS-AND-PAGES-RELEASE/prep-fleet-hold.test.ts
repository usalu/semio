import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {nextHeldPreparationProbeV1} from "./prep-fleet-hold";
import rows from "./prep-fleet-hold.json" with {type:"json"};
for(const [name,now,until,attempted,kind,expected] of rows as [string,number,number,boolean,string,number|null][]){
 test(name,()=>{
  const db=new Database(":memory:");
  try{
   const row=db.query("select case when ?1<?2 and ?3=1 and ?4='test-file' then min(?1+180000,?2) end as next").get(now,until,+attempted,kind) as {next:number|null};
   const end=new Date(until).toISOString().slice(0,16)+"Z";
   const detail=kind+" is held back from all workers at the hub until "+end+": held for norm; run it on your own machine / other language";
   expect(row.next).toBe(expected);
   expect(nextHeldPreparationProbeV1({kind:"local",reason:"no-idle-machine",attempted,detail},now)??null).toBe(expected);
  }finally{db.close()}
 });
}
