/** 🧑‍✈️ Contract: a unit whose grant grew exactly to its estimate asks again for the driver's share of the grant, so it fits beside the driver and is never demoted to a solo run because the first growth ignored the driver (the 620 MB estimate in a 620 MB grant of 2026-12-16).
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`) */
import {expect,test} from "bun:test";
import {createConnection} from "node:net";
import {startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type GrantGrowthPortV1,type GrowthHostV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(crate:string):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid:1});
const host:GrowthHostV1={origin:"laptop",totalMegabytes:16384,floorMegabytes:2048,interactiveReserveMegabytes:2048,budgetBasisPoints:9000,availableMegabytes:9000};

test("a grant that grew exactly to the estimate grows again by the driver's share and the unit runs beside the driver without a solo demotion",async()=>{
 const key=unitKeyV1(unit("share"),pass.profile),asks:number[]=[],lines:string[]=[],replies:Record<string,unknown>[]=[];
 const growth:GrantGrowthPortV1={local:()=>host,fleet:()=>[],acquire:async({extraMegabytes})=>{asks.push(extraMegabytes);return {granted:true,megabytes:extraMegabytes,release:()=>undefined};}};
 const history=new Map<string,readonly UnitObservationV1[]>([[key,[{v:1,key,peakRssBytes:620*MiB,peakChargedBytes:620*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]]]);
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history,parentMemoryAllowanceBytes:430*MiB,growth,now:()=>10_000,available:()=>undefined,warden:()=>"calm",cancels:()=>[],log:line=>lines.push(line),waits:{progressMilliseconds:20,publishMilliseconds:10}});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:85*MiB,swapOutBytesPerSecond:null});
 const socket=createConnection(broker.endpoint);let partial="";
 socket.on("error",()=>undefined);socket.on("connect",()=>socket.write(JSON.stringify(unit("share"))+"\n"));
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){replies.push(JSON.parse(partial.slice(0,next)));partial=partial.slice(next+1);}});
 try{
  const started=Date.now();
  while(!replies.some(reply=>reply.admitted===true)&&Date.now()-started<3000)await new Promise(done=>setTimeout(done,10));
  expect(replies.some(reply=>reply.admitted===true)).toBe(true);
  expect(asks).toHaveLength(2);expect(asks[1]).toBe(85);
  expect(lines.some(line=>line.includes("beside the driver"))).toBe(false);
 }finally{socket.destroy();await broker.close();}
});
