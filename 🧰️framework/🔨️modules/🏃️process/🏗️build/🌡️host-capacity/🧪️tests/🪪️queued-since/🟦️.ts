/** 🪪️ Contract: a caller that must be admitted several times in a row (the test files of one landing gate) keeps its place in the line. A request that carries `queuedSinceMs` queues at that time, at most `queuedSinceMaximumMilliseconds` before it arrived, so a later arrival never overtakes it; the order the real gate admits equals the order the independent Python reading names, and a request without the field still queues when it arrives.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as sleep} from "node:timers/promises";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostSampleV1} from "../../🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import vectorsFile from "./🔣️.json";

const vectors:Readonly<{maximumMilliseconds:number;arrivals:readonly {id:string;arriveMs:number;sinceAgoMs?:number}[]}>=vectorsFile;

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),vectorFile=fileURLToPath(new URL("./🔣️.json",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle,vectorFile]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {order:string[];queuedAt:Record<string,number>};})();
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,load:{...decisionFixture.policy.load,overrideAfterMilliseconds:150},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"hc-since-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10});
const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const request=(id:string,over:object={})=>({id,operation:"run",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:8000,perJobMegabytes:0,cpuPerJob:1,...over});
const options=(directory:string,over:Partial<HostCapacityOptionsV1>):HostCapacityOptionsV1=>({directory,policy,request:request(newHostCapacityIdV1()),control:control(),environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0}),...over});
const queued=(directory:string):string[]=>{try{return readdirSync(join(directory,"queue")).filter(name=>name.endsWith(".json")).sort();}catch{return [];}};
const until=async(condition:()=>boolean,milliseconds=20000):Promise<void>=>{const limit=Date.now()+milliseconds;while(!condition()){if(Date.now()>limit)throw Error("condition not reached");await sleep(5);}};

test("requests that carry the time they first queued are admitted in the order the independent reading names, never overtaken by later arrivals, and the age they claim is capped by the protocol",async()=>{
 const directory=fresh(),order:string[]=[],ids=new Map<string,string>(),maximum=vectors.maximumMilliseconds;let release:()=>void=()=>undefined;
 const holder=withHostCapacityV1(options(directory,{request:request("holder-"+newHostCapacityIdV1())}),()=>new Promise<void>(accept=>{release=accept;}));
 await until(()=>readdirSync(join(directory,"grants")).length>0);
 const began=Date.now(),jobs=vectors.arrivals.map(async row=>{
  await sleep(row.arriveMs);
  const id=newHostCapacityIdV1(),since=row.sinceAgoMs===undefined?{}:{queuedSinceMs:Date.now()-row.sinceAgoMs};ids.set(id,row.id);
  return withHostCapacityV1(options(directory,{request:request(id,since),pid:process.ppid}),async()=>{order.push(row.id);await sleep(10);});
 });
 await until(()=>queued(directory).length===vectors.arrivals.length);
 const names=queued(directory).map(name=>({at:Number(name.slice(0,15)),id:ids.get(name.slice(16,-5))!}));
 const first=Math.min(...names.map(row=>row.at));
 for(const row of names){
  const arrival=vectors.arrivals.find(item=>item.id===row.id)!;
  if(arrival.sinceAgoMs===undefined)continue;
  const floor=began+arrival.arriveMs-maximum;
  expect(row.at,row.id+" is queued no earlier than the protocol maximum allows").toBeGreaterThanOrEqual(floor);
  if(arrival.sinceAgoMs<=maximum)expect(Math.abs(row.at-(began+arrival.arriveMs-arrival.sinceAgoMs)),row.id+" is queued at the time it claims").toBeLessThan(2000);
 }
 expect(names.sort((left,right)=>left.at-right.at).map(row=>row.id)).toEqual(expected.order);
 expect(first).toBeLessThan(began);
 release();await holder;await Promise.all(jobs);
 expect(order).toEqual(expected.order);
 expect(readdirSync(join(directory,"queue"))).toEqual([]);
},60000);

test("a request whose claimed time lies in the future queues when it arrives",async()=>{
 const directory=fresh();let release:()=>void=()=>undefined;
 const holder=withHostCapacityV1(options(directory,{request:request("holder-"+newHostCapacityIdV1())}),()=>new Promise<void>(accept=>{release=accept;}));
 await until(()=>readdirSync(join(directory,"grants")).length>0);
 const before=Date.now(),waiter=withHostCapacityV1(options(directory,{request:request(newHostCapacityIdV1(),{queuedSinceMs:before+600000}),pid:process.ppid}),async()=>undefined);
 await until(()=>queued(directory).length===1);
 const at=Number(queued(directory)[0]!.slice(0,15));
 expect(at).toBeGreaterThanOrEqual(before);expect(at).toBeLessThan(before+60000);
 release();await holder;await waiter;
},60000);
