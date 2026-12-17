import{test,expect}from"bun:test";
import{rmSync}from"node:fs";
import{sealedEntryOfV1,readSealedPointerV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1}from"../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}from"../../🧪️tests/🧫️fixtures/🟦️.ts";

test("the due hook runs under the lock before the first capture of a promotion and never for a fresh tree",async()=>{
 const root=makeFixtureWorkspaceV1(),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),events:string[]=[];
 try{
  const run=()=>resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,loader:fixtureLoaderV1,capture:async signal=>{events.push("capture");return fixtureCaptureV1(root)(signal);},load:async()=>({ok:true as const,milliseconds:0}),due:async()=>{events.push("due");}});
  expect((await run()).status).toBe("promoted");
  expect(events.slice(0,2)).toEqual(["due","capture"]);
  events.length=0;
  expect((await run()).status).toBe("fresh");
  expect(events).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a refused due hook stops the promotion before any capture and keeps the pointer",async()=>{
 const root=makeFixtureWorkspaceV1(),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1);let captured=false;
 try{
  await expect(resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,loader:fixtureLoaderV1,capture:async signal=>{captured=true;return fixtureCaptureV1(root)(signal);},due:async()=>{throw new RangeError("fixture capacity refused");}})).rejects.toThrow("fixture capacity refused");
  expect(captured).toBe(false);expect(readSealedPointerV1(entry)).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
