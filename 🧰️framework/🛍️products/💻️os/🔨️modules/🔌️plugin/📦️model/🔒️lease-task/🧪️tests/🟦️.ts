import{expect,test}from"bun:test";
import{captureComponentProductLeaseTaskV1}from"../🟦️.ts";
import*as api from"../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";

/** 🪢️ Pins that a product lease task captured before a contained attempt still runs its body inside the attempt that calls it, so a failure it reaches through the parent control retires with that attempt and the retry reruns. */
test("a captured product lease task keeps its work inside the contained attempt that calls it",async()=>{
 const events:string[]=[],stale=Error("stale source"),envelope=api.createScriptProcessEnvelope({version:1,owner:"fixture:lease-task",maximumElapsedMilliseconds:0},{fixture:"lease-task"},Date.now());
 await api.withScriptProcessEnvelope(envelope,async original=>{
  const parent=api.createIssuedResourceControlV1(original,"fixture:parent",0),withProductLeaseTask=captureComponentProductLeaseTaskV1();
  for(let attempt=1;attempt<=2;attempt++){
   const result=await api.withContainedIssuedResourceControlV1(parent,()=>withProductLeaseTask(()=>api.withIssuedResourceOperationV1(parent,async()=>{events.push("run:"+attempt);if(attempt===1)throw stale;return attempt;})));
   events.push(result.status);
  }
  await api.withIssuedResourceOperationV1(parent,async()=>{events.push("open");});
 });
 expect(events).toEqual(["run:1","failed","run:2","completed","open"]);
});
