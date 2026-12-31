/** 🔁️ Contract: a head unit within the grant of its build waits on no budget that cannot change; it runs once the growth the broker asked for ended, never after a pending growth is renewed for ever.
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`) */
import {expect,test} from "bun:test";
import {createConnection} from "node:net";
import {Database} from "bun:sqlite";
import {startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type GrantGrowthPortV1,type GrowthHostV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json";

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(crate:string):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid:1});
const history=(units:Readonly<Record<string,number>>)=>new Map<string,readonly UnitObservationV1[]>(Object.entries(units).map(([crate,peak])=>{
 const key=unitKeyV1(unit(crate),pass.profile);
 return [key,[{v:1,key,peakRssBytes:peak*MiB,peakChargedBytes:peak*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]];
}));
const local:GrowthHostV1={origin:"laptop",totalMegabytes:16384,floorMegabytes:2048,interactiveReserveMegabytes:2048,budgetBasisPoints:9000,availableMegabytes:9000};
const connect=(endpoint:string,request:AdmitRequestV1)=>{
 const socket=createConnection(endpoint),replies:Record<string,unknown>[]=[],queue:Record<string,unknown>[]=[],readers:((reply:Record<string,unknown>)=>void)[]=[];
 let partial="";
 socket.on("error",()=>undefined);
 socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){const reply=JSON.parse(partial.slice(0,next));partial=partial.slice(next+1);const reader=readers.shift();replies.push(reply);if(reader)reader(reply);else queue.push(reply);}});
 return {socket,replies,next:()=>queue.length?Promise.resolve(queue.shift()!):new Promise<Record<string,unknown>>(accept=>readers.push(accept))};
};
const port=(growth:string,grown:()=>void):GrantGrowthPortV1=>({local:()=>local,fleet:()=>[],acquire:ask=>growth==="short"?(grown(),Promise.resolve({granted:true,megabytes:ask.extraMegabytes,release:()=>undefined})):growth==="silent"?new Promise(()=>undefined):new Promise(accept=>setTimeout(()=>accept({granted:false,reason:"timeout"}),ask.waitMilliseconds))});

for(const row of corpus.cases)test(`a unit that fits the grant but not the budget left by the driver overhead runs while nothing runs: ${row.name}`,async()=>{
 let overhead=corpus.overheadMiB,broker!:Awaited<ReturnType<typeof startAdmissionBrokerV1>>;const clock=Date.now();broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history({onboarding:corpus.peakMiB,mesh:corpus.secondPeakMiB,blocker:corpus.blockerMiB}),parentMemoryAllowanceBytes:corpus.grantMiB*MiB,growth:port(row.growth,()=>{overhead+=300;broker.observe({nonRustcBytes:overhead*MiB,swapOutBytesPerSecond:null});}),now:()=>Math.floor(clock+performance.now()),available:()=>undefined,warden:()=>"calm",cancels:()=>[],waits:{progressMilliseconds:20,publishMilliseconds:20},bounds:{stallMilliseconds:400,growthGraceMilliseconds:20},growthPolicy:{overheadWaitMilliseconds:60}});
 broker.registerPass(pass);
 const blocker=connect(broker.endpoint,{...unit("blocker"),pid:3});
 expect(await blocker.next()).toMatchObject({op:"verdict",admitted:true});
 const first=connect(broker.endpoint,unit("onboarding")),second=connect(broker.endpoint,{...unit("mesh"),pid:2});
 expect(await first.next()).toMatchObject({op:"verdict",admitted:false});
 const keep=setInterval(()=>broker.observe({nonRustcBytes:overhead*MiB,swapOutBytesPerSecond:null}),5);
 broker.observe({nonRustcBytes:overhead*MiB,swapOutBytesPerSecond:null});
 blocker.socket.destroy();
 try{
  const started=Date.now();
  while(!first.replies.some(reply=>reply.admitted===true)&&Date.now()-started<3000)await new Promise(done=>setTimeout(done,20));
  const answer=first.replies.find(reply=>reply.admitted===true);
  expect(answer,row.name).toMatchObject({op:"verdict",admitted:true});
  expect(Date.now()-started,row.name).toBeLessThan(2000);
 }finally{clearInterval(keep);blocker.socket.destroy();first.socket.destroy();second.socket.destroy();await broker.close();}
});


test("the only compiler that has just grown can account for driver overhead on the next tick", async () => {
 const row = corpus.earlyGrowth, asks: number[] = [];
 const growth: GrantGrowthPortV1 = {
  local: () => local,
  fleet: () => [],
  acquire: async ({extraMegabytes}) => {
   asks.push(extraMegabytes);
   return {granted: true, megabytes: extraMegabytes, release: () => undefined};
  },
 };
 const broker = await startAdmissionBrokerV1({
  physicalBytes: 16 * 1024 * MiB,
  history: history({first: row.peakMiB}),
  parentMemoryAllowanceBytes: row.grantMiB * MiB,
  growth, now: () => 10_000, available: () => undefined, warden: () => "calm", cancels: () => [],
  waits: {progressMilliseconds: row.progressMilliseconds, publishMilliseconds: 10},
 });
 broker.registerPass(pass);
 broker.observe({nonRustcBytes: row.overheadMiB * MiB, swapOutBytesPerSecond: null});
 const client = connect(broker.endpoint, unit("first"));
 const db = new Database(":memory:");
 try {
  const started = Date.now();
  while (!client.replies.some(reply => reply.admitted === true) && Date.now() - started < 900) {
   await new Promise(resolve => setTimeout(resolve, 10));
  }
  expect(client.replies.some(reply => reply.admitted === true)).toBe(true);
  expect(asks).toHaveLength(2);
  const ceiling = row.grantMiB + asks[0]!;
  const oracle = db.query("SELECT (?1 + ?2) - ?1 AS gap").get(ceiling, row.overheadMiB) as {gap: number};
  expect(asks[1]).toBe(oracle.gap);
 } finally {
  db.close();
  client.socket.destroy();
  await broker.close();
 }
});


for(const sample of corpus.headroomSamples)test(`reuses the overhead timeout with a ${sample.name}`, async () => {
 let availableMegabytes:number|undefined=2100, asks=0;
 const growth: GrantGrowthPortV1={local:()=>({...local,availableMegabytes}),fleet:()=>[],acquire:async()=>{asks++;return {granted:false,reason:"timeout"};}};
 const broker=await startAdmissionBrokerV1({physicalBytes:16384*MiB,history:history({first:256,second:256,third:256}),parentMemoryAllowanceBytes:768*MiB,growth,available:()=>undefined,warden:()=>"calm",cancels:()=>[],growthPolicy:{overheadWaitMilliseconds:30},bounds:{growthGraceMilliseconds:20}});
 broker.registerPass(pass); broker.observe({nonRustcBytes:1041*MiB,swapOutBytesPerSecond:null});
 const clients: ReturnType<typeof connect>[]=[];
 const run=async(name:string)=>{const c=connect(broker.endpoint,unit(name));clients.push(c);const start=Date.now();while(!c.replies.some(r=>r.admitted===true)&&Date.now()-start<2000)await new Promise(r=>setTimeout(r,5));expect(c.replies.some(r=>r.admitted===true)).toBe(true);c.socket.destroy();await new Promise(r=>setTimeout(r,30));};
 const db=new Database(":memory:");
 const retry=(available:number|null)=>(db.query("SELECT CASE WHEN ?1 - 2048 - 2048 > 1041 THEN 1 ELSE 0 END AS retry").get(available) as {retry:number}).retry;
 try {
  await run("first");
  expect(asks).toBe(1);
  availableMegabytes=sample.availableMegabytes??undefined;
  await run("second");
  expect(asks).toBe(1+retry(sample.availableMegabytes));
  availableMegabytes=9000;
  await run("third");
  expect(asks).toBe(1+retry(sample.availableMegabytes)+retry(availableMegabytes));
 } finally {db.close();for(const c of clients)c.socket.destroy();await broker.close();}
});


for (const row of corpus.retryCases) test(`overhead retry decision: ${row.name}`, async () => {
 const fixture=corpus.reusedTimeout, asks:number[]=[], db=new Database(":memory:"); let clock=10000;
 const growth:GrantGrowthPortV1={local:()=>({...local,availableMegabytes:2100}),fleet:()=>[],acquire:async ask=>{asks.push(ask.extraMegabytes);return {granted:false,reason:"timeout"};}};
 const broker=await startAdmissionBrokerV1({physicalBytes:16384*MiB,history:history({first:row.firstPeakMiB,next:row.nextPeakMiB}),parentMemoryAllowanceBytes:fixture.grantMiB*MiB,growth,now:()=>clock,available:()=>undefined,warden:()=>"calm",cancels:()=>[],growthPolicy:{overheadWaitMilliseconds:30,retryWaitMilliseconds:fixture.waitMilliseconds},bounds:{growthGraceMilliseconds:20}});
 broker.registerPass(pass);broker.observe({nonRustcBytes:fixture.overheadMiB*MiB,swapOutBytesPerSecond:null});
 const clients:ReturnType<typeof connect>[]=[];
 const send=async(name:string)=>{const c=connect(broker.endpoint,unit(name));clients.push(c);const start=Date.now();while(!c.replies.some(r=>r.admitted===true||r.op==="refused")&&Date.now()-start<2000)await new Promise(r=>setTimeout(r,5));expect(c.replies.some(r=>r.admitted===true||r.op==="refused")).toBe(true);c.socket.destroy();await new Promise(r=>setTimeout(r,20));};
 try {
  await send("first");expect(asks.length).toBe(1);const before=asks.length;clock+=row.advanceMilliseconds;await send("next");
  const oracle=db.query("SELECT CASE WHEN ?1 >= ?2 OR ?3 < ?4 OR ?3 > ?5 THEN 1 ELSE 0 END AS additional").get(row.advanceMilliseconds,fixture.waitMilliseconds,row.nextPeakMiB,row.firstPeakMiB,fixture.grantMiB) as {additional:number};
  expect(oracle.additional).toBe(row.expectedAdditional);expect(asks.length-before).toBe(oracle.additional);
 } finally {db.close();for(const c of clients)c.socket.destroy();await broker.close();}
});
