import{expect,test}from "bun:test";
import cases from "./drain-ports-cases-dec13.json";
import{driveImageDrainV1,imageDrainPlanV1}from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚰️drain/🟦️.ts";
test("drain queues only eligible images in order without touching live leases",async()=>{
 for(const row of cases.cases){
  const calls:string[]=[],controller=new AbortController();
  const plan=imageDrainPlanV1(row.images);expect(plan.map(x=>x.partition),row.name).toEqual(row.expected);
  const text=await driveImageDrainV1("unused",{signal:controller.signal} as never,{images:()=>row.images,queue:async step=>{calls.push(step.partition);return row.outcomes[step.partition as keyof typeof row.outcomes] as "busy"|"drained"}});
  expect(calls,row.name).toEqual(row.expected);
  for(const name of row.expected)expect(text).toContain("Image "+name);
 }
});

test("cancellation before an eligible turn issues no queue",async()=>{
 const controller=new AbortController(),reason=Error("stopped"),calls:string[]=[];controller.abort(reason);
 await expect(driveImageDrainV1("unused",{signal:controller.signal} as never,{images:()=>cases.cases[0]!.images,queue:async step=>{calls.push(step.partition);return "drained"}})).rejects.toBe(reason);
 expect(calls).toEqual([]);
});
