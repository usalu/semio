import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {startRemoteCacheServerV1} from "../../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const MIB=1048576,auth={authorization:"Bearer t"},sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const start=async(ceiling:number,admission:Record<string,number>={})=>{const base=mkdtempSync(join(tmpdir(),"rcache-pressure-"));scratch.push(base);return startRemoteCacheServerV1({directory:join(base,"cache"),host:"127.0.0.1",port:0,maximumBytes:2**31,maximumEntryBytes:2**26,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"t"},validation:"off",maximumConcurrentRequests:ceiling,admission,startupScan:"await"});};

test("a refused upload leaves its connection clean: twenty refused PUTs of 8 MiB on the client's reused connections are all answered 503 with a retry-after, none is answered 400",async()=>{
 const server=await start(1,{waitMilliseconds:20,queuePercentOfCeiling:1,retryAfterMinSeconds:1,retryAfterMaxSeconds:4});
 let finish!:()=>void;const open=new Promise<void>(done=>{finish=done;});
 const stream=new ReadableStream<Uint8Array>({async start(controller){controller.enqueue(new Uint8Array(1024));await open;controller.close();}});
 const bytes=new Uint8Array(8*MIB).fill(7),holder=fetch(`${server.url}/main/cas/${sha(new Uint8Array(0)).replace(/./u,"f")}`,{method:"PUT",headers:auth,body:stream}).catch(()=>undefined);
 await new Promise(done=>setTimeout(done,150));
 try{
  const statuses:number[]=[],hints=new Set<string>();
  for(let index=0;index<20;index++){const response=await fetch(`${server.url}/main/cas/${sha(new Uint8Array([index]))}`,{method:"PUT",headers:auth,body:bytes});statuses.push(response.status);hints.add(response.headers.get("retry-after")??"");await response.text();}
  expect(statuses.filter(status=>status===400),"no refusal poisons the connection").toEqual([]);
  expect(new Set(statuses)).toEqual(new Set([503]));
  for(const hint of hints)expect(Number(hint)).toBeGreaterThanOrEqual(1),expect(Number(hint)).toBeLessThanOrEqual(4);
 }finally{finish();await holder;await server.stop();}
});

test("requests above the ceiling wait their turn instead of being refused: forty reads at a ceiling of two with a queue of fifty are all answered, none with 503",async()=>{
 const server=await start(2,{waitMilliseconds:5000,queuePercentOfCeiling:2500});
 try{
  const bytes=new Uint8Array(64*1024).fill(3),digest=sha(bytes);
  expect((await fetch(`${server.url}/main/cas/${digest}`,{method:"PUT",headers:auth,body:bytes})).status).toBe(200);
  const answers=await Promise.all(Array.from({length:40},()=>fetch(`${server.url}/main/cas/${digest}`,{headers:auth}).then(async response=>{await response.arrayBuffer();return response.status;})));
  expect(new Set(answers)).toEqual(new Set([200]));
 }finally{await server.stop();}
});
