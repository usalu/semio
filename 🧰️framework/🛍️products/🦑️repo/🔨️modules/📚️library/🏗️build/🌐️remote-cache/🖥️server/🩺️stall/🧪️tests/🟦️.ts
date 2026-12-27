/** 🩺️ Contract: when slots are full and no exchange finishes for a bounded time, the server names the holders in English and German and gives their slots back, so a server whose work hangs answers again without a restart. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {CAS_LEASE_HEADER_V1} from "../../../../🗄️cas/📌️pins/🟦️.ts";
import {startRemoteCacheServerV1,type RemoteCacheServerV1} from "../../🟦️.ts";
import {createRemoteCacheStallWatchV1,type RemoteCacheStallHeldV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const python=testPythonV1(),scratch:string[]=[],servers:RemoteCacheServerV1[]=[];
afterAll(async()=>{for(const server of servers)await server.stop();for(const path of scratch)rmSync(path,{recursive:true,force:true});});

type ScenarioV1={name:string;ceiling:number;writeCeiling:number;stallMilliseconds:number;events:{at:number;op:string;id?:string;write?:boolean}[];expected:{at:number;released:string[]}[]};

async function play(scenario:ScenarioV1):Promise<{at:number;released:string[]}[]>{
 let now=0;const rows:{at:number;released:string[]}[]=[],held=new Map<string,RemoteCacheStallHeldV1>(),released:string[]=[],lines:string[]=[];
 const watch=createRemoteCacheStallWatchV1({ceiling:scenario.ceiling,writeCeiling:scenario.writeCeiling,policy:{stallMilliseconds:scenario.stallMilliseconds},now:()=>now,report:line=>lines.push(line)});
 for(const event of scenario.events){
  now=event.at;
  if(event.op==="hold"){const row=watch.hold({method:event.write===true?"PUT":"GET",path:"/main/cas/"+"a".repeat(64),peer:"10.0.0.1",write:event.write===true});held.set(event.id!,row);void row.evicted.then(()=>released.push(event.id!));}
  else if(event.op==="done")held.get(event.id!)?.done();
  else{watch.tick();await Bun.sleep(0);if(released.length>0)rows.push({at:now,released:released.splice(0)});}
 }
 for(const line of lines){expect(line).toContain("Stalled:");expect(line).toContain("Festgefahren:");expect(line).toContain("/main/cas/*");expect(line).toContain("10.0.0.1");}
 return rows;
}

for(const scenario of vectors.scenarios as ScenarioV1[])test(scenario.name,async()=>{expect(await play(scenario)).toEqual(scenario.expected);});

test.skipIf(!python)("an independent Python model releases the same holders at the same ticks",()=>{
 const answer=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 expect(JSON.parse(new TextDecoder().decode(answer.stdout)).results).toEqual(vectors.scenarios.map(row=>row.expected));
});

test("a server whose writes hang on the host store keeps answering reads, names the holders and gives their slots back",async()=>{
 const root=mkdtempSync(join(tmpdir(),"cache-stall-"));scratch.push(root);
 const host=createCasStoreV1({root:join(root,"cas")}),lines:string[]=[];
 const server=await startRemoteCacheServerV1({directory:join(root,"cache"),host:"127.0.0.1",port:0,maximumBytes:1<<30,maximumEntryBytes:1<<20,maximumAgeDays:1,defaultInstance:"main",tokens:{},maximumConcurrentRequests:8,hostStore:{...host,lease:()=>new Promise<void>(()=>{})},stall:{stallMilliseconds:3000,tickMilliseconds:50},report:line=>lines.push(line)});
 servers.push(server);
 const address=`${server.url}/main/cas/${"b".repeat(64)}`;
 const writes=Array.from({length:12},()=>fetch(address,{method:"HEAD",headers:{[CAS_LEASE_HEADER_V1]:"input"}}).then(response=>response.status));
 await Bun.sleep(100);
 const read=await fetch(address);
 expect(read.status).toBe(404);
 expect(lines.filter(line=>line.includes("Stalled:"))).toEqual([]);
 expect(await Promise.all(writes)).toEqual(Array.from({length:12},()=>503));
 expect(lines.filter(line=>line.includes("Stalled:")&&line.includes("HEAD /main/cas/*")&&line.includes("Festgefahren:")).length).toBeGreaterThan(0);
},40000);
