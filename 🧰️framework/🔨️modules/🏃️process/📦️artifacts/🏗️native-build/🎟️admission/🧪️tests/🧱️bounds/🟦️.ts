/** 🧱️ Contract: under a verified parent grant the broker owns the whole machine above the host capacity floor, so the grant alone bounds its units and a growth of the grant lifts them; without a grant it keeps the admission reserve and the share of its cores.
 * @see ../../🟦️.ts (`admissionBoundsV1`)
 * @see ../../🧬️schema/🔣️.json (`Bounds`) */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {admissionBoundsV1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type GrantGrowthPortV1,type GrowthHostV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json";
import {createConnection} from "node:net";

const MiB=1<<20;
for(const row of corpus.cases)test(`bounds: ${row.name}`,()=>{
 const total=row.totalMiB*MiB,db=new Database(":memory:");
 try{
  const oracle=row.granted
   ?{physical:total,reserve:row.floorMiB*MiB}
   :db.query("SELECT r+((?1-r)*?3)/?4 AS physical,r AS reserve FROM (SELECT MIN(?2*1048576,(?1*?5)/10000) AS r)").get(total,row.maximumReserveMiB,row.tokens,row.parallelism,row.reserveBasisPoints) as {physical:number;reserve:number};
  const bounds=admissionBoundsV1(total,row.tokens,row.parallelism,row.granted);
  expect(bounds.physicalBytes).toBe(oracle.physical);
  expect(bounds.reserveBytes).toBe(oracle.reserve);
 }finally{db.close();}
});

const base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(crate:string,pid:number):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid});
const history=(units:Readonly<Record<string,number>>)=>new Map<string,readonly UnitObservationV1[]>(Object.entries(units).map(([crate,peak])=>{const key=unitKeyV1(unit(crate,1),pass.profile);return [key,[{v:1,key,peakRssBytes:peak*MiB,peakChargedBytes:peak*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]];}));
const local:GrowthHostV1={origin:"g1",totalMegabytes:32768,floorMegabytes:4096,interactiveReserveMegabytes:8192,budgetBasisPoints:10000,availableMegabytes:16000};
const connect=(endpoint:string,request:AdmitRequestV1)=>{const socket=createConnection(endpoint),replies:Record<string,unknown>[]=[];let partial="";socket.on("error",()=>undefined);socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){replies.push(JSON.parse(partial.slice(0,next)));partial=partial.slice(next+1);}});return {socket,replies};};

test("the 2026-12-12 install: five 256 MiB units under a 3763 MiB grant and 2402 MiB of driver overhead on a 32 GiB host run together, the grant grows once for the rest",async()=>{
 const asks:number[]=[],bounds=admissionBoundsV1(32768*MiB,1,10,true);
 const growth:GrantGrowthPortV1={local:()=>local,fleet:()=>[],acquire:async ask=>{asks.push(ask.extraMegabytes);return {granted:true,megabytes:ask.extraMegabytes,release:()=>undefined};}};
 const broker=await startAdmissionBrokerV1({physicalBytes:bounds.physicalBytes,reserveBytes:bounds.reserveBytes,parentMemoryAllowanceBytes:3763*MiB,growth,history:history({a:100,b:100,c:100,d:100,e:100}),available:()=>16000*MiB,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 const keep=setInterval(()=>broker.observe({nonRustcBytes:2402*MiB,swapOutBytesPerSecond:null}),5);
 broker.observe({nonRustcBytes:2402*MiB,swapOutBytesPerSecond:null});
 const clients=["a","b","c","d","e"].map((crate,index)=>connect(broker.endpoint,unit(crate,10+index)));
 try{
  const started=Date.now();
  while(clients.some(client=>!client.replies.some(reply=>reply.admitted===true))&&Date.now()-started<3000)await new Promise(done=>setTimeout(done,10));
  expect(clients.map(client=>client.replies.some(reply=>reply.admitted===true))).toEqual([true,true,true,true,true]);
  expect(asks.length).toBeLessThanOrEqual(1);
 }finally{clearInterval(keep);for(const client of clients)client.socket.destroy();await broker.close();}
});

test("without the grant bounds the same five units stay capped by the share of one core of ten",async()=>{
 const bounds=admissionBoundsV1(32768*MiB,1,10,false);
 const broker=await startAdmissionBrokerV1({physicalBytes:bounds.physicalBytes,reserveBytes:bounds.reserveBytes,history:history({a:100,b:100,c:100,d:100,e:100}),available:()=>16000*MiB,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 const keep=setInterval(()=>broker.observe({nonRustcBytes:2402*MiB,swapOutBytesPerSecond:null}),5);
 broker.observe({nonRustcBytes:2402*MiB,swapOutBytesPerSecond:null});
 const clients=["a","b","c","d","e"].map((crate,index)=>connect(broker.endpoint,unit(crate,10+index)));
 try{
  await new Promise(done=>setTimeout(done,600));
  expect(clients.filter(client=>client.replies.some(reply=>reply.admitted===true)).length).toBeLessThan(5);
 }finally{clearInterval(keep);for(const client of clients)client.socket.destroy();await broker.close();}
});
