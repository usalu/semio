import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash,generateKeyPairSync} from "node:crypto";
import {httpRemoteExecutionContentV1,RemoteExecutionContentErrorV1} from "../../../../🗄️content/🟦️.ts";
import {createSealedFetchV1,createSealedHandlerV1,exchangePrivateKeyV1} from "../../../../../🌐️remote-cache/🔐️sealed/🟦️.ts";
import {fleetSignedFetchV1} from "../../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import fixture from "./sealed-receive.json" with {type:"json"};
import delivery from "./sealed-delivery.json" with {type:"json"};

test("sealed WASM receive rejects an over-budget reply before collecting its whole body",async()=>{
 using sql=new Database(":memory:");
 const oracle=sql.query<{pulled:number},[number,number,number,number]>(`select
  case when ?4=1 then 0 else min(?3, cast(?2/?1 as integer)+1) end as pulled`);
 const {publicKey}=generateKeyPairSync("ed25519");
 const key=publicKey.export({type:"spki",format:"der"}).toString("base64url");
 for(const row of fixture){
  let pulls=0,cancels=0;
  const transport=createSealedFetchV1({group:"g1",serverKey:()=>key,fetch:Object.assign(async()=>{
   const response=new Response(new ReadableStream<Uint8Array>({
    pull(controller){if(pulls===row.count){controller.close();return;}pulls++;controller.enqueue(new Uint8Array(row.chunk));},
    cancel(){cancels++;},
   },{highWaterMark:0}),{status:200,headers:row.announced?{"content-length":String(row.chunk*row.count)}:{}});
   response.arrayBuffer=async()=>{throw Error("whole reply buffer used");};
   return response;
  },{preconnect:()=>{}})});
  const content=httpRemoteExecutionContentV1({endpoint:"https://cache.fixture",fetch:transport,retries:0});
  const result=await content.stream("",{hash:"a".repeat(64),size:row.declared}).catch(error=>error);
  expect(result,row.name).toBeInstanceOf(RemoteExecutionContentErrorV1);
  expect(result.status,row.name).toBe(413);
  expect(pulls,row.name).toBe(oracle.get(row.chunk,row.encodedBound,row.count,Number(row.announced))!.pulled);
  expect(cancels,row.name).toBe(1);
 }
});

test("sealed WASM receive keeps authenticated replies and the exact per-request plaintext limit",async()=>{
 const {publicKey,privateKey}=generateKeyPairSync("ed25519"),key=publicKey.export({type:"spki",format:"der"}).toString("base64url");
 const serve=createSealedHandlerV1({privateKey:exchangePrivateKeyV1(privateKey.export({type:"pkcs8",format:"der"}).toString("base64url")),group:"g1",maximumBytes:131072,handle:async input=>{
  const hash=new URL(input.url).pathname.split("/").at(-1)?.[0];
  return hash==="c"?new Response("Missing blob",{status:404}):new Response("wasm",{headers:{"content-length":"4"}});
 }});
 const transport=createSealedFetchV1({group:"g1",serverKey:()=>key,fetch:Object.assign(async(url:RequestInfo|URL,init?:RequestInit)=>{
  return (await serve(new Request(url,init)))!;
 },{preconnect:()=>{}})});
 const fetch=fleetSignedFetchV1({root:import.meta.dir,audience:"cache",fetch:transport});
 const content=httpRemoteExecutionContentV1({endpoint:"https://cache.fixture",fetch,retries:0});
 const [exact,overlong,missing]=await Promise.all([
  content.stream("",{hash:"a".repeat(64),size:4}),
  content.stream("",{hash:"b".repeat(64),size:1}).catch(error=>error),
  content.stream("",{hash:"c".repeat(64),size:1}),
 ]);
 expect(exact).toBeDefined();
 const received:number[]=[];for await(const bytes of exact!)received.push(...bytes);
 expect(new TextDecoder().decode(Uint8Array.from(received))).toBe("wasm");
 expect(overlong).toBeInstanceOf(RemoteExecutionContentErrorV1);
 expect(overlong.status).toBe(413);
 expect(missing).toBeUndefined();
});

test("the HTTP deadline cancels a quiet sealed receive",async()=>{
 const {publicKey}=generateKeyPairSync("ed25519"),key=publicKey.export({type:"spki",format:"der"}).toString("base64url");
 let cancelCount=0;
 const transport=createSealedFetchV1({group:"g1",serverKey:()=>key,fetch:Object.assign(async()=>new Response(new ReadableStream<Uint8Array>({
  async pull(controller){await Bun.sleep(200);try{controller.close();}catch{}},
  cancel(){cancelCount++;},
 },{highWaterMark:0})),{preconnect:()=>{}})});
 const content=httpRemoteExecutionContentV1({endpoint:"https://cache.fixture",fetch:transport,retries:0,timeoutSeconds:0.02});
 await expect(content.stream("",{hash:"a".repeat(64),size:64})).rejects.toThrow("Content store unreachable");
 expect(cancelCount).toBe(1);
});

test("caller cancellation aborts the pending sealed body read",async()=>{
 const {publicKey}=generateKeyPairSync("ed25519"),key=publicKey.export({type:"spki",format:"der"}).toString("base64url");
 const stop=new AbortController(),reason=Error("workspace stopped");
 let cancelCount=0;
 const transport=createSealedFetchV1({group:"g1",serverKey:()=>key,fetch:Object.assign(async()=>new Response(new ReadableStream<Uint8Array>({
  async pull(controller){stop.abort(reason);await Bun.sleep(50);try{controller.close();}catch{}},
  cancel(){cancelCount++;},
 },{highWaterMark:0})),{preconnect:()=>{}})});
 const content=httpRemoteExecutionContentV1({endpoint:"https://cache.fixture",fetch:transport,retries:0});
 await expect(content.stream("",{hash:"a".repeat(64),size:64},stop.signal)).rejects.toBe(reason);
 expect(cancelCount).toBe(1);
},1000);

test("sealed CAS hands authenticated bytes to Content without a whole-body copy",async()=>{
 using sql=new Database(":memory:");
 const parts=sql.query<{size:number},[number,number]>(`WITH RECURSIVE ranges(at) AS (
  SELECT 0 UNION ALL SELECT at+?2 FROM ranges WHERE at+?2<?1
 ) SELECT min(?2, ?1-at) AS size FROM ranges`);
 const {publicKey,privateKey}=generateKeyPairSync("ed25519"),key=publicKey.export({type:"spki",format:"der"}).toString("base64url");
 for(const row of delivery){
  const payload=Uint8Array.from({length:row.size},(_,index)=>(index*3+11)%251),digest={hash:createHash("sha256").update(payload).digest("hex"),size:row.size};
  const serve=createSealedHandlerV1({privateKey:exchangePrivateKeyV1(privateKey.export({type:"pkcs8",format:"der"}).toString("base64url")),group:"g1",maximumBytes:200000,handle:async()=>new Response(payload,{headers:{"content-length":String(row.size),"content-type":"application/octet-stream"}})});
  const transport=createSealedFetchV1({group:"g1",serverKey:()=>key,fetch:Object.assign(async(url:RequestInfo|URL,init?:RequestInit)=>(await serve(new Request(url,init)))!,{preconnect:()=>{}})});
  const signed=fleetSignedFetchV1({root:import.meta.dir,audience:"cache",fetch:transport});
  let headers:Headers|undefined;
  const content=httpRemoteExecutionContentV1({endpoint:"https://cache.fixture",retries:0,fetch:Object.assign(async(input:RequestInfo|URL,init?:RequestInit)=>{
   const response=await signed(input,init);headers=response.headers;return response;
  },{preconnect:()=>{}})});
  const stop=new AbortController(),reason=Error("consumer stopped during delivery");
  const stream=await content.stream("",digest,stop.signal);
  const it=stream![Symbol.asyncIterator](),expected=parts.all(row.size,row.chunkBytes).map(value=>value.size);
  const first=(await it.next()).value!;
  expect(first.byteLength,row.name).toBe(expected[0]);
  expect(first.buffer.byteLength,row.name).toBe(first.byteLength);
  expect(headers?.get("content-type"),row.name).toBe("application/octet-stream");
  if(row.mode==="abort"){
   stop.abort(reason);await expect(it.next()).rejects.toBe(reason);continue;
  }
  if(row.mode==="cancel"){
   await it.return?.(undefined);expect((await it.next()).done).toBe(true);continue;
  }
  const tally=[first.byteLength],hash=createHash("sha256").update(first);
  first.fill(0);
  for await(const bytes of stream!){expect(bytes.buffer.byteLength).toBe(bytes.byteLength);tally.push(bytes.byteLength);hash.update(bytes);}
  expect(tally,row.name).toEqual(expected);
  expect(hash.digest("hex"),row.name).toBe(digest.hash);
 }
});

test("sealed CAS empty reads and ordinary replies keep their existing body semantics",async()=>{
 const {publicKey,privateKey}=generateKeyPairSync("ed25519"),key=publicKey.export({type:"spki",format:"der"}).toString("base64url");
 const serve=createSealedHandlerV1({
  privateKey:exchangePrivateKeyV1(privateKey.export({type:"pkcs8",format:"der"}).toString("base64url")),group:"g1",maximumBytes:16384,
  handle:async input=>new URL(input.url).pathname.endsWith("/ordinary")?new Response("ordinary",{status:201,headers:{"content-type":"text/plain"}}):new Response(new Uint8Array(0),{status:200}),
 });
 const transport=createSealedFetchV1({group:"g1",serverKey:()=>key,fetch:Object.assign(async(url:RequestInfo|URL,init?:RequestInit)=>(await serve(new Request(url,init)))!,{preconnect:()=>{}})});
 const content=httpRemoteExecutionContentV1({endpoint:"https://cache.fixture",fetch:transport,retries:0});
 const empty=await content.stream("",{hash:"a".repeat(64),size:0});
 expect(empty).toBeDefined();
 expect((await empty![Symbol.asyncIterator]().next()).done).toBe(true);
 const ordinary=await transport("https://cache.fixture/ordinary");
 expect(ordinary.status).toBe(201);
 expect(ordinary.headers.get("content-type")).toBe("text/plain");
 expect(await ordinary.text()).toBe("ordinary");
});
