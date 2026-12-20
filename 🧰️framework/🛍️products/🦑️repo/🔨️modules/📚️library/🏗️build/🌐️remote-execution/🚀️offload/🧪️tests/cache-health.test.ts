import {expect,test} from "bun:test";
import Ajv from "ajv";
import {generateKeyPairSync} from "node:crypto";
import {createSealedFetchV1} from "../../../🌐️remote-cache/🔐️sealed/🟦️.ts";
import policy from "../🧬️schema/🔣️.json" with {type:"json"};
import {mkdtempSync,readFileSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cacheHealthTextV1,openOffloadSessionV1,probeCacheHealthV1} from "../🟦️.ts";
import {runRemoteOperationV1} from "../🛰️remote-operation/🔌️client/🟦️.ts";
import writeScope from "./store-write-scope.json" with {type:"json"};
import fixture from "./cache-health.json" with {type:"json"};
import sealed from "./cache-health-sealed.json" with {type:"json"};

test("the fleet health probe preserves only locally attributed sealed transport failures",async()=>{
 const key=generateKeyPairSync("ed25519").publicKey.export({type:"spki",format:"der"}).toString("base64url");
 const validate=new Ajv().compile(policy.definitions.CacheHealthHttp);
 for(const row of sealed.cases){
  let calls=0;
  const fetchResponse:typeof fetch=Object.assign(async():Promise<Response>=>{
   calls++;
   return new Response("private response body",{status:row.status,headers:{"x-semio-sealed-error":"server-key-unknown"}});
  },{preconnect:()=>undefined});
  const transport=row.mode==="plain"?fetchResponse:createSealedFetchV1({group:"g1",serverKey:()=>row.mode==="missing-key"?undefined:key,fetch:fetchResponse});
  const health=await probeCacheHealthV1("http://cache-fixture",new AbortController().signal,200,transport);
  expect<unknown>(health,row.name).toEqual(row.expected);
  expect(validate(health),row.name).toBe(true);
  expect(calls,row.name).toBe(row.calls);
  if(typeof health==="object"){
   expect(cacheHealthTextV1("en",health)).not.toContain("private response body");
   expect(cacheHealthTextV1("de",health)).not.toContain("private response body");
  }
 }
});

test("the content health probe distinguishes an HTTP reply, a deadline, cancellation and connection failure",async()=>{
 let response=200,requests=0,held=false;
 let releaseHeld:()=>void=()=>{};
 const pending=new Promise<void>(resolve=>{releaseHeld=resolve;});
 const cache=Bun.serve({port:0,hostname:"127.0.0.1",async fetch(request){
  expect(new URL(request.url).pathname).toBe("/healthz");
  expect(request.method).toBe("GET");
  requests++;
  if(held)await pending;
  return new Response("counterexample: this body must never become public detail",{status:response});
 }});
 try{
  for(const vector of fixture.cases){
   if(vector.response==="refused")continue;
   const before=requests;
   const signal=vector.response==="cancelled"?AbortSignal.abort():new AbortController().signal;
   held=vector.response==="held";
   if(typeof vector.response==="number")response=vector.response;
   const result=await probeCacheHealthV1(cache.url.origin,signal,held?35:2000);
   expect<unknown>(result).toEqual(vector.health);
   if(vector.response==="cancelled")expect(requests).toBe(before);
   if(typeof result==="object"&&vector.en&&vector.de){
    expect(cacheHealthTextV1("en",result)).toBe(vector.en);
    expect(cacheHealthTextV1("de",result)).toBe(vector.de);
   }
  }
 }finally{releaseHeld();cache.stop(true);}
 const refused=fixture.cases.find(row=>row.response==="refused")!;
 expect<unknown>(await probeCacheHealthV1("http://127.0.0.1:1",new AbortController().signal,2000)).toEqual(refused.health);
});

test("a named operation reports HTTP 503 in both languages and never offers a worker after session refusal",async()=>{
 const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
 const root=mkdtempSync(join(scratch,"offload-health-"));
 let probes=0,offered=false;
 const cache=Bun.serve({port:0,hostname:"127.0.0.1",fetch(request){
  expect(request.url).toEndWith("/healthz");
  probes++;
  return new Response("private response body",{status:503,headers:{"retry-after":"1"}});
 }});
 const environment={SEMIO_REMOTE_EXECUTION_ENDPOINT:"grpc://127.0.0.1:1",SEMIO_REMOTE_CACHE_ENDPOINT:cache.url.origin,SEMIO_REMOTE_CACHE_INSTANCE:"main"};
 const expected=fixture.cases[0]!;
 try{
  const run=()=>runRemoteOperationV1({root,memoRoot:root,environment,id:"leases status",arguments:{},target:{kind:"worker",name:"selected"},platform:"linux-x64",
   budget:{seconds:5,memoryMegabytes:64},language:"de",ports:{
    replica:{origin:"issuer",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),digest:()=>undefined,namedSetup:async()=>({ready:true,detail:""})},
    ship:async()=>{offered=true;throw Error("no authenticated cache session");},
    openSession:input=>openOffloadSessionV1({...input,ports:{probeMilliseconds:1900}}),
   }});
  for(let call=0;call<2;call++){
   const result=await run();
   expect(result.kind).toBe("fault");
   if(result.kind!=="fault")throw Error("Expected fault");
   expect(result.fault.code).toBe("unavailable");
   expect(result.fault.en).toContain(expected.en!);expect(result.fault.de).toContain(expected.de!);
   expect(result.fault.en).toContain("retry after 1 s");expect(result.fault.de).toContain("nach 1 s erneut");
   expect(JSON.stringify(result)).not.toContain("private response body");
  }
  expect(offered).toBe(false);expect(probes).toBe(2);
  const memo=await openOffloadSessionV1({root,workspace:root,environment,ports:{probeMilliseconds:1900}});
  expect(memo).toMatchObject({decline:"infrastructure",detail:"memo "+expected.en+"; retry after 1 s",health:{kind:"http",status:503,retryAfterSeconds:1}});
  expect(probes).toBe(2);
  const different=await openOffloadSessionV1({root,workspace:root,environment:{...environment,SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:1"}});
  expect(different).toMatchObject({decline:"infrastructure",health:{kind:"connection"}});
 }finally{cache.stop(true);rmSync(root,{recursive:true,force:true});}
});

test("a real 507 suppresses only its content endpoint and instance",async()=>{
 const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
 const root=mkdtempSync(join(scratch,"offload-write-"));
 const serve=()=>Bun.serve({port:0,hostname:"127.0.0.1",fetch:request=>new Response(null,{status:request.method==="PUT"?507:200})});
 const first=serve(),second=serve();
 const open=(endpoint:string,instance:string)=>openOffloadSessionV1({root,workspace:root,environment:{
  SEMIO_REMOTE_EXECUTION_ENDPOINT:"grpc://127.0.0.1:1",SEMIO_REMOTE_CACHE_ENDPOINT:endpoint,SEMIO_REMOTE_CACHE_INSTANCE:instance,
 }});
 try{
  const session=await open(first.url.origin,"main");
  if("decline" in session)throw Error(session.detail);
  const bytes=new TextEncoder().encode("a");
  await expect(session.content.write("main",{hash:"ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",size:1},bytes)).rejects.toMatchObject({status:507});
  const validate=new Ajv().compile(policy.definitions.StoreWriteRefusal);
  const observed=JSON.parse(readFileSync(join(root,"offload-store-full.json"),"utf8"));
  expect(validate(observed)).toBe(true);
  expect(validate({...observed,endpoint:first.url.origin})).toBe(false);
  expect(validate({...observed,store:"unscoped"})).toBe(false);
  for(const row of writeScope.cases){
   const next=await open(row.server==="first"?first.url.origin:second.url.origin,row.instance);
   expect("decline" in next).toBe(row.refused);
  }
  const receipt=join(root,"offload-store-full.json");
  for(const invalid of [{...observed,atMs:String(observed.atMs)},{...observed,unknown:true},{...observed,atMs:0},{...observed,atMs:Date.now()+60_000}]){
   writeFileSync(receipt,JSON.stringify(invalid));
   expect("decline" in await open(first.url.origin,"main")).toBe(false);
  }
 }finally{first.stop(true);second.stop(true);rmSync(root,{recursive:true,force:true});}
});

test("health and uploads use the transport issued to the same content endpoint",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"offload-route-"));
 const policy=writeScope.authorizedHealth,seen:{path:string;authorized:boolean}[]=[];
 const token="private-fixture-token";
 const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch(request){
  const authorized=request.headers.get("authorization")==="Bearer "+token;
  seen.push({path:new URL(request.url).pathname,authorized});
  return new Response(null,{status:authorized?policy.authorized:policy.unauthorized});
 }});
 try{
  const environment={SEMIO_REMOTE_EXECUTION_ENDPOINT:"grpc://127.0.0.1:1",SEMIO_REMOTE_CACHE_ENDPOINT:server.url.origin,SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_TOKEN:token};
  const session=await openOffloadSessionV1({root,workspace:root,environment});
  if("decline" in session)throw Error(session.detail);
  const digest="ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb";
  await session.content.write("main",{hash:digest,size:1},new Uint8Array([97]));
  expect(seen).toEqual([{path:policy.healthPath,authorized:true},{path:"/main/cas/"+digest,authorized:true}]);
 }finally{server.stop(true);rmSync(root,{recursive:true,force:true});}
});


test("health retry hints outside the remaining deadline use one request and closed neutral cases",async()=>{
 const validate=new Ajv().compile(policy.definitions.CacheHealthHttp);
 for(const row of fixture.retryHints){
  let requests=0;
  const transport=(async()=>{requests++;return new Response("private",{status:503,headers:{"retry-after":row.header}});}) as unknown as typeof fetch;
  const result=await probeCacheHealthV1("http://fixture",new AbortController().signal,100,transport);
  expect(requests).toBe(1);
  expect(result).toEqual({kind:"http",status:503,...row.seconds===null?{}:{retryAfterSeconds:row.seconds}});
  expect(validate(result)).toBe(true);
  if(row.seconds!==null&&typeof result==="object"){
   expect(cacheHealthTextV1("en",result)).toContain(`retry after ${row.seconds} s`);
   expect(cacheHealthTextV1("de",result)).toContain(`nach ${row.seconds} s erneut`);
  }
 }
 let requests=0;
 const result=await probeCacheHealthV1("http://fixture",AbortSignal.abort(),2000,(async()=>{requests++;return new Response(null);}) as unknown as typeof fetch);
 expect(result).toBe("cancelled");expect(requests).toBe(0);
});
