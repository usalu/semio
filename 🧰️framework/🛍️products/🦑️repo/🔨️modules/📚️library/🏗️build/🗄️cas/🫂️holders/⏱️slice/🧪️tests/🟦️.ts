import {expect,test} from "bun:test";
import {join} from "node:path";
import {runCasSlicedV1,CAS_SLICE_POLICY_V1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

/** ⏱️ Contract: store work that runs in a serving process gives the event loop a turn by the clock after at most `sliceMilliseconds`, whatever one step costs, and the turns equal the independent Python model.
 * @see ../🟦️.ts */
test("the turns of sliced work equal the vectors and the independent Python model",async()=>{
 const got:number[]=[];
 for(const row of cases.cases){
  let now=0,index=0;
  got.push(await runCasSlicedV1(row.costs,cost=>{now+=cost;index++;},{now:()=>now,turn:async()=>{}},{sliceMilliseconds:row.sliceMilliseconds}));
 }
 const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]).stdout.toString()) as number[];
 expect(got).toEqual(oracle);
 expect(got).toEqual(cases.cases.map(row=>row.expectedTurns));
});

test("the slice bound is the authored one and an aborted run stops before its next step",async()=>{
 expect(CAS_SLICE_POLICY_V1.sliceMilliseconds).toBe(20);
 const stop=new AbortController();let steps=0;
 await expect(runCasSlicedV1([1,2,3],()=>{steps++;if(steps===1)stop.abort();},{now:()=>0,turn:async()=>{},signal:stop.signal})).rejects.toBeDefined();
 expect(steps).toBe(1);
});
