/** 🎲️ Contract: the wait of a refused request is the hint or the doubling pause plus up to half of it at random. */
import {expect,test} from "bun:test";
import {httpRemoteExecutionContentV1} from "../../🗄️content/🟦️.ts";

const HASH="b".repeat(64);
const scripted=(answers:readonly Response[])=>{let calls=0;return{calls:()=>calls,fetch:(async()=>answers[Math.min(calls++,answers.length-1)]!.clone())as unknown as typeof fetch};};

test("the workers refused together do not come back together: the wait of a refused request is the hint plus up to half of it at random",async()=>{
 const waits=await Promise.all(Array.from({length:40},async()=>{
  const script=scripted([new Response("Busy\n",{status:503,headers:{"retry-after":"1"}}),new Response("",{status:200})]),store=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:2,retryAfterCapMilliseconds:200,fetch:script.fetch}),started=Date.now();
  await store.write("",{hash:HASH,size:1},new Uint8Array([1]));return Date.now()-started;
 }));
 expect(Math.min(...waits)).toBeGreaterThanOrEqual(190);
 expect(Math.max(...waits)-Math.min(...waits)).toBeGreaterThanOrEqual(25);
});
