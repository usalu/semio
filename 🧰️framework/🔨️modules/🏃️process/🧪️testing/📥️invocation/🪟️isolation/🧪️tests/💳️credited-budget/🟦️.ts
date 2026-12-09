import{expect,test}from"bun:test";
import{withCreditedBodyBudgetV1}from"../../🟦️.ts";
import{beginAdmissionWaitV1}from"../../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
const delay=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const work=async(milliseconds:number)=>{const end=performance.now()+milliseconds;while(performance.now()<end)await delay(2);};

/** 🧪️ The body budget pauses while the process waits for admission and charges only the time spent working. */
test("a body that queues for capacity longer than its budget and then works under its budget passes",async()=>{
 const budget=80;
 const value=await withCreditedBodyBudgetV1(budget,async()=>{const end=beginAdmissionWaitV1();await delay(budget*3);end();await work(budget/4);return "done";},10);
 expect(value).toBe("done");
});
test("a body that works longer than its budget fails, also after it queued",async()=>{
 const budget=80;
 await expect(withCreditedBodyBudgetV1(budget,async()=>{await work(budget*3);return "late";},10)).rejects.toThrow("deadline exhausted");
 await expect(withCreditedBodyBudgetV1(budget,async()=>{const end=beginAdmissionWaitV1();await delay(budget*2);end();await work(budget*3);return "late";},10)).rejects.toThrow("deadline exhausted");
});
test("a body that never ends while it waits is not charged, and a closed budget is refused",async()=>{
 const end=beginAdmissionWaitV1();let settled=false;
 const run=withCreditedBodyBudgetV1(40,async()=>{await delay(200);settled=true;return 1;},10);
 await expect(run).resolves.toBe(1);end();expect(settled).toBe(true);
 await expect(withCreditedBodyBudgetV1(0,async()=>1)).rejects.toThrow();
});
