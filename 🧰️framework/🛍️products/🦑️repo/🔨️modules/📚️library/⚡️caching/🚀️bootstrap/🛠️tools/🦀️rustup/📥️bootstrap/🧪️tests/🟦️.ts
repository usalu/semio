import {expect, test} from "bun:test";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {downloadRustupBytesV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const run=(body:ReadableStream<Uint8Array>,accept:(data:Uint8Array)=>Promise<void>)=>withScriptProcessEnvelope(
 createScriptProcessEnvelope({version:1,owner:"test:rustup-stream-failure",maximumElapsedMilliseconds:5000},{},Date.now()),async original=>{
  const fetch=globalThis.fetch;
  globalThis.fetch=Object.assign(async()=>new Response(body),{preconnect:fetch.preconnect});
  try {return await downloadRustupBytesV1("https://static.rust-lang.org/dist/fixture",64,createIssuedResourceControlV1(original,"test:download",5000),accept);}
  finally {globalThis.fetch=fetch;}
 },
);

test("a failed stream keeps its original error when cancellation repeats it",async()=>{
 const primary=Error(fixture.source);
 const body=new ReadableStream<Uint8Array>({start(controller){controller.error(primary);}});
 await expect(run(body,async()=>undefined)).rejects.toBe(primary);
});

test("distinct cancellation failure keeps the archive write cause visible",async()=>{
 const primary=Error(fixture.consumer),secondary=Error(fixture.cleanup);
 const body=new ReadableStream<Uint8Array>({start(controller){controller.enqueue(Uint8Array.of(1));},cancel(){throw secondary;}});
 const observed=await run(body,async()=>{throw primary;}).catch(error=>error);
 expect(observed).toBeInstanceOf(AggregateError);
 expect(observed.message).toContain(fixture.consumer);
 expect(observed.cause).toBe(primary);
 expect(observed.errors).toEqual([primary,secondary]);
});
