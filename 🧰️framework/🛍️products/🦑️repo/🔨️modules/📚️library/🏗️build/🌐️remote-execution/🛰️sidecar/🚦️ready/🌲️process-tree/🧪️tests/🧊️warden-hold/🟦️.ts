import {expect,test} from "bun:test";
import {readyStalledV1,readyWardenHoldsV1,readyWardenWaitLineV1,readyWardenWaitLiveV1,READY_TREE_POLICY_V1} from "../../🟦️.ts";

/** 🧊️ Contract: while the host warden holds a process of the stage tree suspended, the stage is not stalled; a hold of a process outside the tree, an absent warden record or an empty hold changes nothing. */
test("the warden holds the stage when one of its suspended processes is in the tree of the stage and not otherwise",()=>{
 const tree=new Set([100,101,102]);
 expect(readyWardenHoldsV1({suspended:[{pid:101}]},tree)).toBe(true);
 expect(readyWardenHoldsV1({suspended:[{pid:7},{pid:102}]},tree)).toBe(true);
 expect(readyWardenHoldsV1({suspended:[{pid:7}]},tree)).toBe(false);
 expect(readyWardenHoldsV1({suspended:[]},tree)).toBe(false);
 expect(readyWardenHoldsV1({absent:true},tree)).toBe(false);
 expect(readyWardenHoldsV1({suspended:[{pid:101}]},new Set())).toBe(false);
});

test("a stage that the warden holds is never stopped for silence, a stage that it does not hold is stopped at the stall stop",()=>{
 const stop=600_000;
 const decide=(held:boolean,quiet:number)=>readyStalledV1(held?0:quiet,undefined,false);
 expect(decide(false,stop-1)).toBe(false);
 expect(decide(false,stop)).toBe(true);
 expect(decide(true,10*stop)).toBe(false);
});


test("a fresh stage-owned warden wait is bounded and requires the actual current hold",async()=>{
 const {Database}=await import("bun:sqlite"),{default:fixture}=await import("./🔣️hold.json"),db=new Database(":memory:");
 const query=db.query("select ?1='reading' and ?2=1 and ?3=1 and ?4 is not null and ?5 is not null and ?6-?5<?7 and ?6-?4<?8 as live");
 try{
  for(const row of fixture.lines)expect(readyWardenWaitLineV1(row.line)).toBe(row.wait);
  for(const row of fixture.cases){const policy={...READY_TREE_POLICY_V1,capacityWaitFreshMilliseconds:5000,capacityWaitMaximumMilliseconds:100000};const value=readyWardenWaitLiveV1({phase:row.phase as never,owned:row.owned,hold:row.hold,sinceMs:row.since,logWrittenMs:row.written,nowMs:row.now,policy});expect(value,row.id).toBe(row.live);expect(value,row.id).toBe(Boolean((query.get(row.phase,Number(row.owned),Number(row.hold),row.since,row.written,row.now,5000,100000) as {live:number}).live));}
 }finally{db.close();}
});
