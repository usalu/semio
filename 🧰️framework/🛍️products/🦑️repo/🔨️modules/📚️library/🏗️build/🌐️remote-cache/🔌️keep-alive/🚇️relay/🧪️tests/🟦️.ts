import {afterAll,beforeAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createKeepAliveFetchV1} from "../../🟦️.ts";
import {cacheRelaySocketPathV1,cacheTransportV1,createRelayFetchV1,startCacheRelayV1} from "../🟦️.ts";
import vectors from "../../🧪️tests/🔣️.json" with {type:"json"};

const oracle=`${import.meta.dir}/../../🧪️tests/🐍️.py`;
let server:Bun.Subprocess<"ignore","pipe","inherit">,base="",scratch="",directory="";
type Seen={method:string;target:string;bodyBytes:number;bodySha256:string;headers:Record<string,string>};
const log=async():Promise<{connections:number;requests:Seen[]}>=>(await fetch(base+"/__log")).json() as Promise<{connections:number;requests:Seen[]}>;
const reset=async():Promise<void>=>{await (await fetch(base+"/__reset")).arrayBuffer();};

beforeAll(async()=>{
 directory=mkdtempSync(join(tmpdir(),"relay-"));
 scratch=join(directory,"vectors.json");
 await Bun.write(scratch,JSON.stringify(vectors));
 server=Bun.spawn(["python3","-I",oracle,"serve",scratch],{stdout:"pipe",stderr:"inherit"});
 const reader=server.stdout.getReader(),first=await reader.read();
 base=`http://127.0.0.1:${(JSON.parse(new TextDecoder().decode(first.value)) as {port:number}).port}`;
});
afterAll(()=>{server.kill();rmSync(directory,{recursive:true,force:true});});

/** 🚇️ Contract: the socket name of a workspace is the one the independent Python model derives (user and root hashed, a short path the operating system accepts, a named pipe on Windows). */
test("the relay socket names equal the Python model",()=>{
 const answer=Bun.spawnSync(["python3","-I",oracle,"paths",scratch]);
 expect(answer.stderr.toString()).toBe("");
 const model=JSON.parse(answer.stdout.toString()) as string[];
 for(const [index,row] of vectors.relayPaths.entries()){
  const got=cacheRelaySocketPathV1(row.root,{platform:row.platform as NodeJS.Platform,temporary:row.temporary,user:row.user});
  expect({row:index,got}).toEqual({row:index,got:model[index]!});
  if(row.platform!=="win32")expect(got.length).toBeLessThanOrEqual(104);
 }
 expect(new Set(model).size).toBe(model.length);
});

/** 🚇️ Contract: a request sent through the relay reaches the server as the client wrote it (method, target, headers, body bytes) and the answer comes back unchanged; an origin the relay does not serve is refused (421) and the relay fetch then sends it directly. */
test("the relay forwards untouched, refuses a foreign origin and the client falls back",async()=>{
 const path=join(directory,"a.sock"),relay=await startCacheRelayV1({path,upstreams:()=>[base]}),direct=createKeepAliveFetchV1(),through=createRelayFetchV1({path,direct});
 try{
  for(const method of ["GET","HEAD","DELETE"]){
   await reset();
   const answer=await through(base+"/hit?x=1",{method,headers:{"x-token":"abc"}});
   expect({method,status:answer.status,answer:answer.headers.get("x-answer")}).toEqual({method,status:200,answer:"one"});
   expect(method==="HEAD"?"":await answer.text()).toBe(method==="HEAD"?"":"hello äö");
   const {requests}=await log(),seen=requests.at(-1)!;
   expect({method:seen.method,target:seen.target,token:seen.headers["x-token"]}).toEqual({method,target:"/hit?x=1",token:"abc"});
  }
  const body=new Uint8Array(3_000_000).fill(5);
  await reset();
  const put=await through(base+"/a/cas/1",{method:"PUT",body,headers:{authorization:"Bearer q"}});
  expect(put.status).toBe(200);await put.arrayBuffer();
  const seen=(await log()).requests.at(-1)!;
  expect({bytes:seen.bodyBytes,digest:seen.bodySha256,authorization:seen.headers.authorization}).toEqual({bytes:body.length,digest:createHash("sha256").update(body).digest("hex"),authorization:"Bearer q"});
  const big=await through(base+"/big");
  expect((await big.arrayBuffer()).byteLength).toBe(3145728);
  const counted=relay.stats();
  expect(counted.forwarded).toBeGreaterThanOrEqual(5);
  const foreign=await createKeepAliveFetchV1({socketPath:path})("http://example.invalid:81/x");
  expect(foreign.status).toBe(421);await foreign.arrayBuffer();
  expect(relay.stats().refused).toBe(1);
  const refused=createRelayFetchV1({path,direct,now:()=>Date.now()});
  const other=Bun.serve({port:0,hostname:"127.0.0.1",fetch:()=>new Response("direct")});
  expect(await (await refused(`http://127.0.0.1:${other.port}/y`)).text()).toBe("direct");
  expect(relay.stats().refused).toBe(2);
  other.stop(true);
 }finally{await relay.stop();direct.close();}
});

test("without a relay the client goes direct at once, and again when the relay vanishes",async()=>{
 const path=join(directory,"b.sock"),direct=createKeepAliveFetchV1(),through=createRelayFetchV1({path,direct});
 expect(await (await through(base+"/hit")).text()).toBe("hello äö");
 const relay=await startCacheRelayV1({path,upstreams:()=>[base]});
 expect(await (await through(base+"/hit")).text()).toBe("hello äö");
 expect(relay.stats().forwarded).toBe(1);
 await relay.stop();
 expect(existsSync(path)).toBe(false);
 expect(await (await through(base+"/hit")).text()).toBe("hello äö");
 const stale=createRelayFetchV1({path,direct,exists:()=>true,now:(()=>{let at=0;return ()=>at+=1;})()});
 expect(await (await stale(base+"/a/cas/zz",{method:"PUT",body:new Uint8Array(10)})).text()).toBe("ok");
 direct.close();
});

test("concurrent requests fall back when a relay disappears before connecting",async()=>{
 const vector=vectors.relayUnavailable;
 const code=`
 import {cacheRelaySocketPathV1,createRelayFetchV1} from ${JSON.stringify(import.meta.resolve("../🟦️.ts"))};
 const vector=JSON.parse(process.argv.at(-1)),path=cacheRelaySocketPathV1("unbound-relay-test-"+process.pid);
 let direct=0,unhandled=0;
 process.on("uncaughtException",error=>{
  if(++unhandled===1)console.error(error);
  if(unhandled>8)process.exit(3);
 });
 const fetch=createRelayFetchV1({path,clientSockets:vector.clientSockets,exists:()=>true,direct:async()=>{
  ++direct;
  return new Response("direct");
 }});
 const deadline=setTimeout(()=>process.exit(4),3000);
 await Promise.all(Array.from({length:vector.requests},()=>fetch("http://127.0.0.1:9/item")));
 await new Promise(resolve=>setTimeout(resolve,100));
 clearTimeout(deadline);
 console.log(JSON.stringify({direct,unhandled}));`;
 const processResult=Bun.spawn([process.execPath,"--eval",code,JSON.stringify(vector)],{stdout:"pipe",stderr:"pipe"});
 const [status,output,errors]=await Promise.all([processResult.exited,processResult.stdout.text(),processResult.stderr.text()]);
 expect({status,errors}).toEqual({status:0,errors:""});
 expect(JSON.parse(output)).toEqual(vector.expect);
});

test("a successor takes the socket over and the relay binds again when its file vanished",async()=>{
 const path=join(directory,"c.sock"),first=await startCacheRelayV1({path,upstreams:()=>[base]}),second=await startCacheRelayV1({path,upstreams:()=>[base]});
 const through=createRelayFetchV1({path,direct:createKeepAliveFetchV1()});
 expect(await (await through(base+"/hit")).text()).toBe("hello äö");
 expect(second.stats().forwarded).toBe(1);
 await first.stop();
 expect(existsSync(path)).toBe(false);
 const deadline=Date.now()+8000;
 while(!existsSync(path)&&Date.now()<deadline)await new Promise(resolve=>setTimeout(resolve,100));
 expect(existsSync(path)).toBe(true);
 expect(await (await through(base+"/hit")).text()).toBe("hello äö");
 expect(second.stats().forwarded).toBe(2);
 await second.stop();
});

test("a relay answers while the cache is down by closing the connection, like a direct call would fail",async()=>{
 const path=join(directory,"d.sock"),relay=await startCacheRelayV1({path,upstreams:()=>["http://127.0.0.1:9"]});
 await expect(createKeepAliveFetchV1({socketPath:path})("http://127.0.0.1:9/x")).rejects.toThrow();
 expect(relay.stats().failed).toBe(1);
 await relay.stop();
});

test("the transport is the shared pool unless a short-lived process asks for the relay, and the switch turns it off",()=>{
 expect(cacheTransportV1({})).toBe(cacheTransportV1({}));
 expect(cacheTransportV1({},{root:directory})).toBe(cacheTransportV1({}));
 const relayed=cacheTransportV1({},{root:directory,shortLived:true});
 expect(relayed).not.toBe(cacheTransportV1({}));
 expect(cacheTransportV1({SEMIO_CACHE_RELAY:"off"},{root:directory,shortLived:true})).toBe(cacheTransportV1({}));
});

/** 🚇️ Contract: a host that runs many short-lived processes opens as many connections to the cache as the relay's pool, not one per process. 120 processes with one request each: directly the cache sees 120 connections, through the relay at most as many as the processes that run at the same time. */
test("120 one-request processes: the cache sees a bounded number of connections through the relay",async()=>{
 const path=join(directory,"e.sock"),relay=await startCacheRelayV1({path,upstreams:()=>[base]});
 const script=join(directory,"one.ts");
 await Bun.write(script,`import {createRelayFetchV1} from ${JSON.stringify(import.meta.dir+"/../🟦️.ts")};import {createKeepAliveFetchV1} from ${JSON.stringify(import.meta.dir+"/../../🟦️.ts")};
const go=process.argv[3]==="relay"?createRelayFetchV1({path:process.argv[2]!,direct:createKeepAliveFetchV1()}):createKeepAliveFetchV1();
const r=await go(process.argv[4]+"/small");await r.arrayBuffer();process.exit(r.status===200?0:1);`);
 const run=async(mode:"relay"|"direct"):Promise<number>=>{
  await reset();
  let next=0,failed=0;
  await Promise.all(Array.from({length:16},async()=>{for(;;){if(next++>=120)return;const child=Bun.spawn(["bun",script,path,mode,base],{stdout:"inherit",stderr:"inherit"});if(await child.exited!==0)failed++;}}));
  expect(failed).toBe(0);
  return (await log()).connections;
 };
 const direct=await run("direct"),relayed=await run("relay");
 await relay.stop();
 expect(direct).toBe(120);
 expect(relayed).toBeLessThanOrEqual(16);
 expect(relayed).toBeLessThan(direct);
},120000);
