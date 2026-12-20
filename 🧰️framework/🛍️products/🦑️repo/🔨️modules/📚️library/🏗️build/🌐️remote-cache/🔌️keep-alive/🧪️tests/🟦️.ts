import {afterAll,beforeAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {createKeepAliveFetchV1,KEEP_ALIVE_POLICY_V1,sharedKeepAliveFetchV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

type Spec={text:string}|{fill:number;length:number};
type Wire={name:string;method:string;target:string;headers?:Record<string,string>;body?:Spec;bodyText?:string;stream?:{chunks:number;fill:number;length:number;undeclared?:boolean};expect:{status:number;body:Spec;answerHeader?:string;contentLength?:string;retryAfter?:string;seen:{method:string;bodyBytes:number;contentLength?:string;authorization?:string;xLease?:string}}};
type Reuse={name:string;target:string;requests:number;parallel:number;cancelBody?:boolean;maximumSockets?:number;exactly?:number;atMost?:number;atLeast?:number};
type Seen={method:string;target:string;bodyBytes:number;bodySha256:string;headers:Record<string,string>};

const bytesOf=(spec:Spec):Uint8Array=>"text" in spec?new TextEncoder().encode(spec.text):new Uint8Array(spec.length).fill(spec.fill);
const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
let server:Bun.Subprocess<"ignore","pipe","inherit">,base="",scratch="";

const log=async():Promise<{connections:number;requests:Seen[]}>=>(await fetch(base+"/__log")).json() as Promise<{connections:number;requests:Seen[]}>;
const reset=async():Promise<void>=>{await (await fetch(base+"/__reset")).arrayBuffer();};

beforeAll(async()=>{
 scratch=`${process.env.TMPDIR??"/tmp"}/keep-alive-${process.pid}.json`;
 await Bun.write(scratch,JSON.stringify(vectors));
 server=Bun.spawn(["python3","-I",`${import.meta.dir}/🐍️.py`,"serve",scratch],{stdout:"pipe",stderr:"inherit"});
 const reader=server.stdout.getReader(),first=await reader.read();
 base=`http://127.0.0.1:${(JSON.parse(new TextDecoder().decode(first.value)) as {port:number}).port}`;
});
afterAll(async()=>{server.kill();await Bun.file(scratch).delete().catch(()=>{});});

const request=(row:Wire):{init:RequestInit}=>{
 const init:RequestInit={method:row.method,...row.headers===undefined?{}:{headers:row.headers}};
 if(row.body!==undefined)init.body=bytesOf(row.body) as unknown as BodyInit;
 if(row.bodyText!==undefined)init.body=row.bodyText;
 if(row.stream!==undefined){
  const {chunks,fill,length,undeclared}=row.stream,source=new Uint8Array(length).fill(fill);let sent=0;
  init.body=new ReadableStream<Uint8Array>({pull(controller){if(sent===chunks)controller.close();else{sent++;controller.enqueue(source);}}});
  (init as {duplex:string}).duplex="half";
  if(undeclared!==true)init.headers={...row.headers,"content-length":String(chunks*length)};
 }
 return {init};
};
const expectedDigest=(row:Wire):string=>row.body!==undefined?sha(bytesOf(row.body)):row.bodyText!==undefined?sha(new TextEncoder().encode(row.bodyText)):row.stream!==undefined?sha(new Uint8Array(row.stream.chunks*row.stream.length).fill(row.stream.fill)):sha(new Uint8Array(0));

/** 🔌️ Contract: for every wire vector the keep-alive client puts on the wire what the vector says (the Python server of the oracle parses it), receives what the vector says, and agrees with Bun's own `fetch` (a third-party client) on status, headers and body. */
test("every wire vector is what the oracle server sees and what Bun's fetch sees",async()=>{
 const pool=createKeepAliveFetchV1();
 try{
  for(const row of vectors.wire as unknown as Wire[]){
   const ours:{status:number;body:Uint8Array;answer:string|null;length:string|null;retry:string|null;seen:Seen}[]=[];
   for(const client of [pool,fetch] as const){
    await reset();
    const response=await client(base+row.target,request(row).init),body=new Uint8Array(await response.arrayBuffer()),{requests}=await log(),seen=requests[requests.length-1]!;
    ours.push({status:response.status,body,answer:response.headers.get("x-answer"),length:response.headers.get("content-length"),retry:response.headers.get("retry-after"),seen});
   }
   const [mine,theirs]=ours as [typeof ours[number],typeof ours[number]];
   const want=row.expect;
   expect({name:row.name,status:mine.status}).toEqual({name:row.name,status:want.status});
   expect({name:row.name,body:Buffer.from(mine.body).toString("hex")}).toEqual({name:row.name,body:Buffer.from(bytesOf(want.body)).toString("hex")});
   expect({name:row.name,answer:mine.answer}).toEqual({name:row.name,answer:want.answerHeader??null});
   if(want.contentLength!==undefined)expect({name:row.name,length:mine.length}).toEqual({name:row.name,length:want.contentLength});
   if(want.retryAfter!==undefined)expect({name:row.name,retry:mine.retry}).toEqual({name:row.name,retry:want.retryAfter});
   expect({name:row.name,method:mine.seen.method,bytes:mine.seen.bodyBytes,digest:mine.seen.bodySha256}).toEqual({name:row.name,method:want.seen.method,bytes:want.seen.bodyBytes,digest:expectedDigest(row)});
   if(want.seen.contentLength!==undefined)expect({name:row.name,length:mine.seen.headers["content-length"]}).toEqual({name:row.name,length:want.seen.contentLength});
   if(want.seen.authorization!==undefined)expect(mine.seen.headers.authorization).toBe(want.seen.authorization);
   if(want.seen.xLease!==undefined)expect(mine.seen.headers["x-semio-lease"]).toBe(want.seen.xLease);
   for(const [name,value] of Object.entries(row.headers??{}))expect({name:row.name,header:mine.seen.headers[name]}).toEqual({name:row.name,header:value});
   expect({name:row.name,target:mine.seen.target}).toEqual({name:row.name,target:theirs.seen.target});
   expect({name:row.name,status:theirs.status,body:Buffer.from(theirs.body).toString("hex"),answer:theirs.answer}).toEqual({name:row.name,status:mine.status,body:Buffer.from(mine.body).toString("hex"),answer:mine.answer});
   expect({name:row.name,digest:theirs.seen.bodySha256}).toEqual({name:row.name,digest:mine.seen.bodySha256});
  }
 }finally{pool.close();}
});

/** 🔌️ Contract: the pool reuses a connection for sequential requests, drains a small unread body and closes a large one, never opens more than its bound, and survives a server that closes silently. */
test("every reuse vector opens the number of connections the vector says",async()=>{
 for(const row of vectors.reuse as unknown as Reuse[]){
  const pool=createKeepAliveFetchV1({maximumSockets:row.maximumSockets??KEEP_ALIVE_POLICY_V1.maximumSocketsPerOrigin});
  await reset();
  let next=0,failed=0;
  await Promise.all(Array.from({length:row.parallel},async()=>{
   for(;;){
    const index=next++;if(index>=row.requests)return;
    try{
     const response=await pool(base+row.target);
     if(row.cancelBody===true){const reader=response.body!.getReader();await reader.read();await reader.cancel();}
     else await response.arrayBuffer();
     if(response.status!==200)failed++;
    }catch{failed++;}
   }
  }));
  if(row.cancelBody===true)await new Promise(resolve=>setTimeout(resolve,50));
  const {connections}=await log(),stats=pool.stats();
  pool.close();
  expect({name:row.name,failed}).toEqual({name:row.name,failed:0});
  if(row.exactly!==undefined)expect({name:row.name,connections}).toEqual({name:row.name,connections:row.exactly});
  if(row.atMost!==undefined)expect({name:row.name,ok:connections<=row.atMost}).toEqual({name:row.name,ok:true});
  if(row.atLeast!==undefined)expect({name:row.name,ok:connections>=row.atLeast}).toEqual({name:row.name,ok:true});
  expect({name:row.name,requests:stats.requests}).toEqual({name:row.name,requests:row.requests});
  expect({name:row.name,sockets:stats.sockets<=connections+stats.retried}).toEqual({name:row.name,sockets:true});
 }
});

test("a request waiting for a socket is aborted by its signal and frees its place",async()=>{
 const pool=createKeepAliveFetchV1({maximumSockets:1});
 const first=await pool(base+"/big"),waiting=new AbortController(),queued=pool(base+"/small",{signal:waiting.signal});
 await new Promise(resolve=>setTimeout(resolve,20));
 expect(pool.stats().queued).toBe(1);
 waiting.abort(new Error("gave up"));
 await expect(queued).rejects.toThrow("gave up");
 expect(pool.stats().queued).toBe(0);
 await first.body!.cancel();
 const third=await pool(base+"/small");
 expect((await third.arrayBuffer()).byteLength).toBe(1024);
 pool.close();
});

test("an abort during the body ends the body with the signal's reason and frees the socket",async()=>{
 const pool=createKeepAliveFetchV1({maximumSockets:1}),controller=new AbortController(),response=await pool(base+"/big",{signal:controller.signal});
 const reader=response.body!.getReader();await reader.read();
 controller.abort(new DOMException("deadline","TimeoutError"));
 await expect((async()=>{for(;;){const step=await reader.read();if(step.done)return;}})()).rejects.toThrow();
 expect(pool.stats().active).toBe(0);
 expect((await (await pool(base+"/small")).arrayBuffer()).byteLength).toBe(1024);
 pool.close();
});

test("a refused connection rejects, frees its slot and the shared pool is one per process",async()=>{
 const pool=createKeepAliveFetchV1({maximumSockets:2});
 for(let index=0;index<4;index++)await expect(pool("http://127.0.0.1:9/never")).rejects.toThrow();
 expect(pool.stats().active).toBe(0);
 pool.close();
 expect(sharedKeepAliveFetchV1()).toBe(sharedKeepAliveFetchV1());
});

test("a body the pool cannot send goes to the fallback, or is refused without one",async()=>{
 const form=new FormData();form.append("a","b");
 await expect(createKeepAliveFetchV1()(base+"/x",{method:"POST",body:form})).rejects.toThrow("text, bytes, blob and stream");
 let said="";
 const pool=createKeepAliveFetchV1({fallback:(async(input:RequestInfo|URL)=>{said=String(input);return new Response("fallback");}) as typeof fetch});
 expect(await (await pool(base+"/x",{method:"POST",body:form})).text()).toBe("fallback");
 expect(said).toBe(base+"/x");
 pool.close();
});

test("a process that used the pool ends at once, idle sockets do not keep it alive",async()=>{
 const started=performance.now(),child=Bun.spawn(["bun","-e",`import {sharedKeepAliveFetchV1} from ${JSON.stringify(import.meta.dir+"/../🟦️.ts")};const r=await sharedKeepAliveFetchV1()(${JSON.stringify(base+"/small")});await r.arrayBuffer();`],{stdout:"inherit",stderr:"inherit"});
 expect(await child.exited).toBe(0);
 expect(performance.now()-started).toBeLessThan(15000);
});
