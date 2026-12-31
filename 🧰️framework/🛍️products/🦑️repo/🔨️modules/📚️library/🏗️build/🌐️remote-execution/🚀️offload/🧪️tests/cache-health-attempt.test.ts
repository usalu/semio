/** 🩺️ Contract: one silent attempt of the cache health probe does not use up the whole deadline: it is asked again with a new connection after `cacheHealthAttemptMilliseconds`, and only a cache that stays silent to the deadline is reported as a timeout. */
import {expect,test} from "bun:test";
import offload from "../🧬️schema/🔣️.json" with {type:"json"};
import {probeCacheHealthV1} from "../🟦️.ts";

const warm=async():Promise<void>=>{const probe=Bun.serve({port:0,hostname:"127.0.0.1",fetch:()=>new Response("ok")});try{for(let round=0;round<3;round++)await (await fetch(probe.url.origin)).text();}finally{probe.stop(true);}};
const serve=(silentFirst:number)=>{let requests=0;const server=Bun.serve({port:0,hostname:"127.0.0.1",async fetch(request){if(requests++<silentFirst)return await new Promise<Response>(()=>{});return new Response('{"status":"ok"}',{status:200,headers:{connection:request.headers.get("connection")??"keep-alive"}});}});return{server,requests:()=>requests};};

test("the authored attempt is shorter than the shortest authored probe deadline",()=>{
 expect(offload.policy.limits.cacheHealthAttemptMilliseconds).toBeGreaterThanOrEqual(1000);
 expect(offload.policy.limits.cacheHealthAttemptMilliseconds).toBeLessThanOrEqual(offload.policy.timeouts.requestMilliseconds);
});

test("a silent first attempt is asked again with a new connection and the cache is then healthy",async()=>{
 await warm();const cache=serve(1);
 try{
  const verdict=await probeCacheHealthV1(cache.server.url.origin,new AbortController().signal,6000,fetch,{attemptMilliseconds:300});
  expect(verdict).toBe("healthy");expect(cache.requests()).toBe(2);
 }finally{cache.server.stop(true);}
});

test("a cache that stays silent is asked again every attempt until the deadline and then reported as a timeout",async()=>{
 await warm();const cache=serve(1000);
 try{
  const began=performance.now(),verdict=await probeCacheHealthV1(cache.server.url.origin,new AbortController().signal,900,fetch,{attemptMilliseconds:250});
  expect(verdict).toEqual({kind:"timeout"});expect(cache.requests()).toBeGreaterThanOrEqual(3);expect(performance.now()-began).toBeLessThan(2500);
 }finally{cache.server.stop(true);}
});

test("a cache that answers every request later than one attempt lasts is heard: the first request stays open beside the second, and whatever is open ends with the verdict",async()=>{
 await warm();let requests=0,left=0;const server=Bun.serve({port:0,hostname:"127.0.0.1",async fetch(request){requests++;request.signal.addEventListener("abort",()=>{left++;},{once:true});await Bun.sleep(600);return new Response("{}",{status:200});}});
 try{
  expect(await probeCacheHealthV1(server.url.origin,new AbortController().signal,10000,fetch,{attemptMilliseconds:250})).toBe("healthy");
  expect(requests).toBeGreaterThanOrEqual(2);for(let waited=0;left<requests-1&&waited<3000;waited+=25)await Bun.sleep(25);expect(left).toBe(requests-1);
 }finally{server.stop(true);}
});
