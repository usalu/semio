import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {createServer} from "node:net";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./growth-needed.json" with {type:"json"};
import {awaitBrokerHeadroomV1,readBrokerHeadroomV1} from "../../🛰️broker/🟦️.ts";

test("growth preview bypasses only the local slot wait",async()=>{
 const db=new Database(":memory:"),root=mkdtempSync(join(tmpdir(),"headroom-growth-"));
 try{for(const row of fixture.cases){
  const reply={v:1,op:"headroom",wait:row.wait,...row.growthNeeded===undefined?{}:{growthNeeded:row.growthNeeded}};
  const valid=(db.query("select (?1 is null or ?1=1) valid").get(row.growthNeeded===undefined?null:Number(row.growthNeeded)) as {valid:number}).valid===1;
  expect(valid,row.name).toBe(row.valid);expect(Boolean(readBrokerHeadroomV1(reply)),row.name).toBe(valid);
  const endpoint=join(root,row.name+".sock"),server=createServer(socket=>socket.once("data",()=>socket.end(JSON.stringify(reply)+"\n")));await new Promise<void>(done=>server.listen(endpoint,done));
  try{const facts={crate:"fixture"} as never,started=Date.now();expect(await awaitBrokerHeadroomV1({SEMIO_BUILD_BROKER:endpoint,SEMIO_BUILD_PASS:"pass"},facts,{maximumWaitMilliseconds:40,pauseMilliseconds:5}),row.name).toBe(row.outcome);if(row.outcome==="growth")expect(Date.now()-started).toBeLessThan(500);}
  finally{await new Promise<void>(done=>server.close(()=>done()));}
 }}finally{db.close();rmSync(root,{recursive:true,force:true});}
});


test("actual broker requests growth only after a no-slot preview",async()=>{
 const base=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission"),{startAdmissionBrokerV1,unitKeyV1}=await import(join(base,"🟦️.ts")),{awaitCompileAdmissionV1}=await import("../../⏳️admit/🟦️.ts"),requests=await import(join(base,"🧪️tests/🧫️fixtures/🔣️.json")),MiB=1048576;
 const pass={id:"wasm-release-00",profile:"release",target:"host"},request={...requests.default.requests.valid[0],pass:pass.id,crate:"growth_fixture",package:"growth_fixture",target:"host",crateTypes:["lib"],externs:[],pid:process.pid},key=unitKeyV1(request,pass.profile),history=new Map([[key,[{v:1,key,peakRssBytes:1400*MiB,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]]]);
 let asks=0;const growth={local:()=>({origin:"test",totalMegabytes:32768,availableMegabytes:20000,floorMegabytes:2048,interactiveReserveMegabytes:4096,budgetBasisPoints:9000}),fleet:()=>[],acquire:async(ask:any)=>{asks++;return{granted:true,megabytes:ask.extraMegabytes,release:()=>{}}}};
 const broker=await startAdmissionBrokerV1({physicalBytes:16384*MiB,totalBytes:32768*MiB,parentMemoryAllowanceBytes:1152*MiB,history,growth,available:()=>20000*MiB,warden:()=>"calm",cancels:()=>[]});broker.registerPass(pass);
 const root=mkdtempSync(join(tmpdir(),"growth-slot-"));try{
  const {v,op,pass:passId,pid,...facts}=request,started=Date.now();
  const outcome=await awaitCompileAdmissionV1({root,slots:1,crate:request.crate,since:started,environment:{SEMIO_BUILD_BROKER:broker.endpoint,SEMIO_BUILD_PASS:pass.id},facts,alone:false,report:()=>{},event:()=>{},bounds:{headroomMaximumWaitMilliseconds:200,headroomPauseMilliseconds:5}});
  expect(outcome.slot).toBeUndefined();expect(outcome.timedOut).toBeUndefined();expect(asks).toBe(0);expect(Date.now()-started).toBeLessThan(500);
  const {createConnection}=await import("node:net"),socket=createConnection(broker.endpoint);
  try{const verdict=new Promise<any>((resolve,reject)=>{let text="";socket.on("error",reject);socket.on("data",chunk=>{text+=chunk;for(const line of text.split("\n"))if(line){const value=JSON.parse(line);if(value.admitted===true)resolve(value);}});});socket.on("connect",()=>socket.write(JSON.stringify({...request,op:"admit"})+"\n"));expect((await verdict).admitted).toBe(true);expect(asks).toBeGreaterThan(0);}finally{socket.destroy();}
 }finally{await broker.close();rmSync(root,{recursive:true,force:true});}
});
