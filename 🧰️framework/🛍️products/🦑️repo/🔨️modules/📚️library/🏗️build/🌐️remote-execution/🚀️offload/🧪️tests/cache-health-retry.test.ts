import {expect,test} from "bun:test";
import Ajv from "ajv";
import {probeCacheHealthV1} from "../🟦️.ts";
import fixture from "./cache-health-retry.json" with {type:"json"};
import schema from "./cache-health-retry.schema.json" with {type:"json"};

test("the independent JSON schema accepts the closed retry cases",()=>{
 const validate=new Ajv().compile(schema);
 expect(validate(fixture)).toBe(true);
 expect(validate({...fixture,unknown:true})).toBe(false);
});

for(const row of fixture.cases)test(`health retry: ${row.id}`,async()=>{
 let requests=0,timer:ReturnType<typeof setTimeout>|undefined;
 const abort=new AbortController();
 const cache=Bun.serve({port:0,hostname:"127.0.0.1",fetch(request){
  expect(new URL(request.url).pathname).toBe("/healthz");
  expect(request.method).toBe("GET");
  if(requests===0&&row.abortMs!==null)timer=setTimeout(()=>abort.abort(),row.abortMs);
  const status=row.responses[Math.min(requests++,row.responses.length-1)]!;
  return new Response(null,{status,headers:status===503&&row.retryAfter!==null?{"retry-after":row.retryAfter}:{}});
 }});
 const started=performance.now();
 try{
  const actual=await probeCacheHealthV1(cache.url.origin,abort.signal,row.deadlineMs);
  if(!["http","http-bare","healthy","cancelled"].includes(row.expected))throw Error("Unknown expected health outcome");
  expect(actual).toEqual(row.expected==="http"?{kind:"http",status:503,retryAfterSeconds:1}:row.expected==="http-bare"?{kind:"http",status:503}:row.expected);
  expect(requests).toBe(row.requests);
  if(row.id==="busy-then-healthy")expect(performance.now()-started).toBeGreaterThanOrEqual(900);
  if(row.id==="busy-no-hint-then-healthy")expect(performance.now()-started).toBeGreaterThanOrEqual(1900);
  if(row.id==="abort-during-delay")expect(performance.now()-started).toBeLessThan(800);
 }finally{if(timer!==undefined)clearTimeout(timer);cache.stop(true);}
});
