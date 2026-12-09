import {expect,test} from "bun:test";
import {awaitCheckoutRevisionV1} from "../🟦️.ts";
import vectors from "./zero-wait.json" with {type:"json"};

/** 0️⃣ A zero wait is "do not wait", not "no time to look": the replica is observed exactly once and answered from that observation, against hand-written expectations. */
test("a zero wait observes the replica once and answers from it",async()=>{
 for(const row of vectors.cases){
  let observed=0,slept=0;
  const replica={origin:"g1-m06",cut:async()=>{observed+=1;return (row.have as Record<string,{segment:number;bytes:number}>|null)??undefined;},ready:async()=>({ready:true,detail:"ready"}),digest:()=>row.digest};
  const answer=await awaitCheckoutRevisionV1({replica,need:row.need,file:"f.ts",fileSha256:"d",waitMilliseconds:0,pollMilliseconds:1000,sleep:async()=>{slept+=1;}});
  expect(answer,row.name).toEqual(row.expected as never);
  expect(observed,row.name).toBe(1);
  expect(slept,row.name).toBe(0);
 }
});
