/** 🧱️ Contract: a unit that gets no grant growth in time is never refused for it. It holds the admission door and runs alone once the free memory covers its estimate; a refusal is terminal only above the whole host; and the peak hint of a package is the measured peak of a finished unit, never a forecast or the estimate of a refusal.
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`)
 * @see ../../../../../🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts (`writeCargoPeakHintV1`) */
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createConnection} from "node:net";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {readCargoPeakHintV1} from "../../../../../🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {ADMISSION_POLICY_V1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type GrantGrowthPortV1,type GrowthHostV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json";

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(crate:string,pid=1):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid,emitsLink:true});
const history=(crate:string,peak:number)=>{const key=unitKeyV1(unit(crate),pass.profile);return new Map<string,readonly UnitObservationV1[]>([[key,[{v:1,key,peakRssBytes:peak*MiB,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]]]);};
const connect=(endpoint:string,request:AdmitRequestV1)=>{
 const socket=createConnection(endpoint),replies:Record<string,unknown>[]=[];
 let partial="";
 socket.on("error",()=>undefined);
 socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){replies.push(JSON.parse(partial.slice(0,next)));partial=partial.slice(next+1);}});
 return {socket,replies};
};
const eventually=async(check:()=>boolean,milliseconds=6000)=>{const started=Date.now();while(!check()&&Date.now()-started<milliseconds)await new Promise(done=>setTimeout(done,10));return check();};
const settled=(replies:Record<string,unknown>[])=>replies.some(reply=>reply.op==="refused"||reply.admitted===true);

test("the oracle and the law agree on every row of the corpus",()=>{
 const result=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual(corpus.cases.map(row=>row.expected));
 expect(corpus.headroomBasisPoints).toBe(Math.round(ADMISSION_POLICY_V1.headroom*10000));
 expect(corpus.host.marginBasisPoints).toBe(ADMISSION_POLICY_V1.available.marginBasisPoints);
 for(const row of corpus.cases)expect(Math.ceil(row.peakMegabytes*corpus.headroomBasisPoints/10000),row.name).toBe(row.needMegabytes);
});

for(const row of corpus.cases)test(row.name,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"grant-timeout-")),asks:number[]=[];
 let available:number|undefined=row.availableMegabytes===null?undefined:row.availableMegabytes*MiB;
 const host:GrowthHostV1={origin:"g1-m01",totalMegabytes:corpus.host.totalMegabytes,floorMegabytes:corpus.host.floorMegabytes,interactiveReserveMegabytes:corpus.host.interactiveReserveMegabytes,budgetBasisPoints:corpus.host.budgetBasisPoints,...row.availableMegabytes===null?{}:{availableMegabytes:row.availableMegabytes}};
 const port:GrantGrowthPortV1={local:()=>host,fleet:()=>[],acquire:async ask=>{asks.push(ask.extraMegabytes);return {granted:false,reason:"timeout"};}};
 const broker=await startAdmissionBrokerV1({hintDirectory:directory,physicalBytes:corpus.host.totalMegabytes*MiB,totalBytes:corpus.host.totalMegabytes*MiB,history:history("big",row.peakMegabytes),parentMemoryAllowanceBytes:row.grantMegabytes*MiB,growth:port,available:()=>available,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 const client=connect(broker.endpoint,unit("big"));
 try{
  if(row.expected.first==="held"){
   expect(await eventually(()=>asks.length===1)).toBe(true);
   await new Promise(done=>setTimeout(done,1500));
   expect(settled(client.replies),"a unit that got no growth is neither refused nor admitted while the free memory is short").toBe(false);
   expect(broker.stats()).toMatchObject({running:0,waiting:1});
   const second=connect(broker.endpoint,unit("small",2));
   await new Promise(done=>setTimeout(done,500));
   expect(second.replies.some(reply=>reply.admitted===true),"the held unit keeps the door: nothing is admitted ahead of it").toBe(false);
   second.socket.destroy();
   available=(row.availableAfterMegabytes??0)*MiB;
  }
  expect(await eventually(()=>settled(client.replies)),JSON.stringify(client.replies)).toBe(true);
  const last=client.replies.at(-1)!;
  if(row.expected.final==="refused"){
   expect(last).toMatchObject({op:"refused",reason:row.expected.reason});
   expect((last as {allowanceBytes:number}).allowanceBytes,"the refusal names the largest memory a machine holds").toBeGreaterThan(0);
   expect(client.replies.some(reply=>reply.admitted===true)).toBe(false);
   expect(readCargoPeakHintV1(directory,"linked","big")).toBeUndefined();
   return;
  }
  expect(last).toMatchObject({op:"verdict",admitted:true});
  expect(broker.stats().running).toBe(1);
  expect(readCargoPeakHintV1(directory,"linked","big"),"a forecast is never remembered as a peak").toBe(row.expected.hintBeforeDone??undefined);
  client.socket.write(JSON.stringify({v:1,op:"done",exit:0,peakRssBytes:row.doneMegabytes!*MiB,userMs:1,sysMs:1,startMs:1,endMs:2,rmetaMs:null})+"\n");
  expect(await eventually(()=>broker.stats().running===0)).toBe(true);
  expect(readCargoPeakHintV1(directory,"linked","big"),"the measured peak is remembered").toBe(row.expected.hintAfterDone??undefined);
 }finally{client.socket.destroy();await broker.close();rmSync(directory,{recursive:true,force:true});}
});

test("a vanished client cancels the wait of a held unit and leaves no hint",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"grant-timeout-")),row=corpus.cases[1]!;
 const host:GrowthHostV1={origin:"g1-m01",...corpus.host,availableMegabytes:3000};
 const port:GrantGrowthPortV1={local:()=>host,fleet:()=>[],acquire:async()=>({granted:false,reason:"timeout"})};
 const broker=await startAdmissionBrokerV1({hintDirectory:directory,physicalBytes:corpus.host.totalMegabytes*MiB,totalBytes:corpus.host.totalMegabytes*MiB,history:history("big",row.peakMegabytes),parentMemoryAllowanceBytes:row.grantMegabytes*MiB,growth:port,available:()=>3000*MiB,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 const client=connect(broker.endpoint,unit("big"));
 try{
  expect(await eventually(()=>broker.stats().waiting===1)).toBe(true);
  client.socket.destroy();
  expect(await eventually(()=>broker.stats().waiting===0)).toBe(true);
  expect(readCargoPeakHintV1(directory,"linked","big")).toBeUndefined();
 }finally{client.socket.destroy();await broker.close();rmSync(directory,{recursive:true,force:true});}
});
