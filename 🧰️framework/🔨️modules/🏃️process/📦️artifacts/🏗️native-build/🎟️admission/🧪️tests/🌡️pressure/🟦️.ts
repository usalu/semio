/** 🌡️ Contract: a unit that ran under memory pressure (the host swapped while it ran, or its charged peak towers over its resident peak) is recorded as untrusted and never raises a prediction; the forecast reads trusted resident peaks only, so a poisoned ledger cannot hold a unit out of admission; a forecast beyond what the host can carry is replaced by the trusted estimate when that fits. The pure rules equal an independent Python oracle (`statistics.quantiles`) on every corpus case; the broker records the swap mark and admits a unit whose ledger is poisoned. */
import {spawnSync} from "node:child_process";
import {createConnection} from "node:net";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type UnitObservationV1} from "../../🟦️.ts";
import {forecastHistoryV1,forwardProgressBytesV1,unitPressuredV1} from "../../📒️learned-peaks/🟦️.ts";
import {predictPeakBytesV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json";

const MiB=1048576,GiB=1073741824,cold={kloc:0,component:null},key="semio-a@semio_a|host|release|lib";
const observation=(peakMiB:number,chargedMiB:number,pressured:boolean,index:number):UnitObservationV1=>({v:1,key,peakRssBytes:peakMiB*MiB,peakChargedBytes:chargedMiB*MiB,pressured,outputBytes:0,wallMs:1,cpuMs:1,remainingMs:0,atMs:index+1,lines:100});
const forecast=(rows:readonly (readonly [number,number,boolean])[])=>{const trusted=forecastHistoryV1(rows.map((row,index)=>observation(row[0],row[1],row[2],index)),100);return trusted.length?predictPeakBytesV1(trusted.map(row=>row.peakRssBytes),cold):null;};
const results={
 pressure:corpus.pressure.map(item=>unitPressuredV1(item)),
 forecast:corpus.forecast.map(item=>forecast(item.rows as [number,number,boolean][])),
 forwardProgress:corpus.forwardProgress.map(item=>forwardProgressBytesV1({predictedBytes:item.predictedMiB*MiB,trustedBytes:item.trustedMiB===null?null:item.trustedMiB*MiB,capacityBytes:item.capacityMiB*MiB})),
};

test("every corpus case equals its expected result and the independent Python oracle",()=>{
 for(const [index,item] of corpus.pressure.entries())expect(results.pressure[index],item.id).toBe(item.expected);
 const result=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual(results);
});

test("the poisoned ledger of the lifter crate predicts from its trusted resident peaks, far below the poisoned charged peaks",()=>{
 const poisoned=results.forecast[0]!;
 expect(poisoned).toBeLessThan(1*GiB);
 expect(results.forecast[1]).toBe(predictPeakBytesV1([300*MiB,310*MiB],cold));
 expect(results.forecast[2]).toBeNull();
});

const base=requests.requests.valid[0]! as unknown as AdmitRequestV1,unit:AdmitRequestV1={...base,pass:"check-00",crate:"pressure_unit",package:"pressure-unit",crateTypes:["lib"],target:"host",externs:[],pid:1,source:"/nonexistent/pressure.rs",manifestDir:"/nonexistent"};
const row=(unitKey:string,peakMiB:number,chargedMiB:number,pressured:boolean,index:number):UnitObservationV1=>({...observation(peakMiB,chargedMiB,pressured,index),key:unitKey,lines:0});
const ask=async(options:{history:(unitKey:string)=>UnitObservationV1[];parentMiB?:number;available?:number;cancels?:number})=>{
 const unitKey=unitKeyV1(unit,"release"),broker=await startAdmissionBrokerV1({physicalBytes:16*GiB,totalBytes:16*GiB,history:new Map([[unitKey,options.history(unitKey)]]),...options.parentMiB===undefined?{}:{parentMemoryAllowanceBytes:options.parentMiB*MiB},available:()=>options.available===undefined?undefined:options.available*MiB,warden:()=>"calm",cancels:()=>options.cancels===undefined?[]:[{command:`--crate-name ${unit.crate} `,megabytes:options.cancels}]});
 broker.registerPass({id:"check-00",profile:"release",target:"host"});
 const socket=createConnection(broker.endpoint);
 try{
  return await new Promise<"admitted"|"refused">((accept,reject)=>{
   socket.once("error",reject);
   socket.on("data",chunk=>{for(const line of String(chunk).split("\n").filter(Boolean)){const message=JSON.parse(line) as {op:string;admitted?:boolean};if(message.op==="refused")accept("refused");if(message.op==="verdict"&&message.admitted)accept("admitted");}});
   socket.write(JSON.stringify(unit)+"\n");
  });
 }finally{socket.destroy();await broker.close();}
};

test("a unit whose ledger is poisoned by pressured charged peaks is admitted by its trusted resident peaks on a host with 4 GiB free of 16 GiB",async()=>{
 const poisoned=(unitKey:string)=>[row(unitKey,220,220,false,0),row(unitKey,230,3392,true,1),row(unitKey,225,3267,true,2),row(unitKey,230,3478,true,3)];
 expect(await ask({history:poisoned,available:4096})).toBe("admitted");
});

test("a unit whose forecast is inflated beyond its grant is admitted at its trusted estimate and refused when its trusted history does not fit either",async()=>{
 const trusted=(unitKey:string)=>[row(unitKey,300,300,false,0),row(unitKey,310,310,false,1)];
 const heavy=(unitKey:string)=>[row(unitKey,3000,3000,false,0),row(unitKey,3100,3100,false,1)];
 expect(await ask({history:trusted,parentMiB:2048,cancels:3000})).toBe("admitted");
 expect(await ask({history:heavy,parentMiB:2048,cancels:3000})).toBe("refused");
});

test("the broker records a unit that ran while the host swapped as pressured and keeps its resident and charged peaks apart",async()=>{
 const pass={id:"wasm-release-00",profile:"release",target:"wasm32-wasip2"},request:AdmitRequestV1={...base,crate:"semio_a",package:"semio-a",crateTypes:["lib"],target:"host",externs:[],pid:1,emitsLink:true};
 let recorded:{peakRssBytes:number;peakChargedBytes?:number;pressured?:boolean}|undefined,completed=()=>{};const ended=new Promise<void>(accept=>{completed=accept;});
 const broker=await startAdmissionBrokerV1({physicalBytes:15*GiB,totalBytes:16*GiB,history:new Map(),available:()=>16*GiB,warden:()=>"calm",cancels:()=>[],onCompleted:done=>{recorded=done;completed();}});
 broker.registerPass(pass);
 try{
  const socket=createConnection(broker.endpoint);
  await new Promise<void>((accept,reject)=>{socket.on("error",reject);socket.on("connect",()=>{socket.write(JSON.stringify(request)+"\n");});socket.on("data",chunk=>{if(String(chunk).includes('"admitted":true'))accept();});});
  socket.write(JSON.stringify({v:1,op:"rss",bytes:220*MiB,chargedBytes:300*MiB})+"\n");
  await new Promise(accept=>setTimeout(accept,50));
  broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:512*MiB});
  socket.write(JSON.stringify({v:1,op:"done",exit:0,peakRssBytes:220*MiB,userMs:1,sysMs:1,startMs:1,endMs:2,rmetaMs:null})+"\n");
  await ended;
  expect(recorded).toMatchObject({peakRssBytes:220*MiB,peakChargedBytes:300*MiB,pressured:true});
 }finally{await broker.close();}
});
