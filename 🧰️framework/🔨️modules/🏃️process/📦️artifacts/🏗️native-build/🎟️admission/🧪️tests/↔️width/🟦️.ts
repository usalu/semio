/** ↔️ Contract: a unit that waits only because the grant of its build holds one unit at a time gets a wider grant from the host while the host has room, up to the declared width; a host without room or under its memory guard lends nothing and the waiting unit keeps its place unchanged; what was lent goes back once no unit waits, and at once under pressure as soon as one unit is left.
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`) */
import {expect,test} from "bun:test";
import {createConnection} from "node:net";
import {Database} from "bun:sqlite";
import {ADMISSION_POLICY_V1,decideGrantGrowthV1,requireGrowthPolicyV1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type GrantGrowthPortV1,type GrowthHostV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(index:number):AdmitRequestV1=>({...base,crate:"unit_"+index,package:"unit_"+index,crateTypes:["lib"],target:"host",externs:[],pid:process.pid});
const local:GrowthHostV1={origin:"laptop",totalMegabytes:16384,floorMegabytes:2048,interactiveReserveMegabytes:0,budgetBasisPoints:9000,availableMegabytes:14000};
const until=async(check:()=>boolean,milliseconds:number)=>{const started=Date.now();while(!check()&&Date.now()-started<milliseconds)await new Promise(done=>setTimeout(done,5));return check();};
type Pool={lent:number;room:number};
async function build(row:(typeof corpus.cases)[number],fault:"none"|"throws"|"silent"|"late"="none",pool:Pool={lent:0,room:row.roomMiB}){
 let asks=0,warden:"calm"|"guard"=row.warden as "calm"|"guard";
 const growth:GrantGrowthPortV1={local:()=>local,fleet:()=>[],acquire:async ask=>{asks++;if(fault==="throws")throw Error("the capacity gate broke");if(fault==="silent")return new Promise(()=>undefined);if(fault==="late")await new Promise(done=>setTimeout(done,150));if(pool.lent+ask.extraMegabytes>pool.room){await new Promise(done=>setTimeout(done,ask.waitMilliseconds));return{granted:false,reason:"timeout"};}pool.lent+=ask.extraMegabytes;return{granted:true,megabytes:ask.extraMegabytes,release:()=>{pool.lent-=ask.extraMegabytes;}};}};
 const history=new Map<string,readonly UnitObservationV1[]>(Array.from({length:row.units},(_,index)=>{const key=unitKeyV1(unit(index),pass.profile);return[key,[{v:1,key,peakRssBytes:row.peakMiB*MiB/1.15,peakChargedBytes:0,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]] as const;}));
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history,parentMemoryAllowanceBytes:row.grantMiB*MiB,growth,available:()=>14000*MiB,warden:()=>warden,wardenTrigger:()=>null,wardenShedding:()=>false,cancels:()=>[],growthPolicy:{widthDelayMilliseconds:20,widthWaitMilliseconds:20,widthRetryMilliseconds:50,widthIdleMilliseconds:60,widthMaximumUnits:corpus.maximumUnits},bounds:{growthGraceMilliseconds:20}});
 broker.registerPass(pass);broker.observe({nonRustcBytes:row.foreignMiB*MiB,swapOutBytesPerSecond:0});
 const clients=Array.from({length:row.units},(_,index)=>{const state={admitted:false,closed:false},socket=createConnection(broker.endpoint);let partial="";socket.on("error",()=>undefined);socket.on("connect",()=>socket.write(JSON.stringify(unit(index))+"\n"));socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){if(JSON.parse(partial.slice(0,next)).admitted===true)state.admitted=true;partial=partial.slice(next+1);}});return{state,finish(){state.closed=true;socket.destroy();}};});
 return{broker,clients,lent:()=>pool.lent,asks:()=>asks,guard:()=>{warden="guard";broker.observe({nonRustcBytes:row.foreignMiB*MiB,swapOutBytesPerSecond:0});},live:()=>clients.filter(client=>client.state.admitted&&!client.state.closed).length,close:async()=>{for(const client of clients)client.finish();await broker.close();}};
}

for(const row of corpus.cases)test(`${row.running} unit(s) run at once when ${row.name}`,async()=>{
 const run=await build(row);using db=new Database(":memory:");
 try{
  const holds=(db.query("with recursive n(k) as (select 1 union all select k+1 from n where k<?1) select max(k) as units from n where k=1 or (?2+k*?3<=?4) or (?5='calm' and k<=?6 and ?2+k*?3-?4<=?7)").get(row.units,row.foreignMiB,row.peakMiB,row.grantMiB,row.warden,corpus.maximumUnits,row.roomMiB) as {units:number}).units;
  expect(holds).toBe(row.running);
  expect(await until(()=>run.live()===row.running,1500)).toBe(true);
  await new Promise(done=>setTimeout(done,250));
  expect(run.live()).toBe(row.running);
  if(row.warden!=="calm")expect(run.asks()).toBe(0);
  if(row.running===1&&row.warden==="calm"){run.clients.find(client=>client.state.admitted)!.finish();expect(await until(()=>run.live()===1,1500)).toBe(true);}
 }finally{await run.close();}
},8000);

test("the lent memory goes back once no unit waits and when the broker closes",async()=>{
 const row=corpus.cases[0]!,run=await build(row);
 try{
  expect(await until(()=>run.live()===2,1500)).toBe(true);expect(run.lent()).toBeGreaterThan(0);
  run.clients[0]!.finish();
  expect(await until(()=>run.lent()===0,1500)).toBe(true);expect(run.live()).toBe(1);
 }finally{await run.close();}
 const again=await build(row);await until(()=>again.live()===2,1500);await again.close();expect(again.lent()).toBe(0);
},8000);

test("under pressure the lent memory goes back as soon as one unit is left although another waits",async()=>{
 const run=await build({...corpus.cases[0]!,units:3,roomMiB:600+300});
 try{
  expect(await until(()=>run.live()===2,1500)).toBe(true);run.guard();
  run.clients.find(client=>client.state.admitted)!.finish();
  expect(await until(()=>run.lent()===0,1500)).toBe(true);
 }finally{await run.close();}
},8000);

for(const fault of ["throws","silent"] as const)test(`units run one after the other when the request for more memory ${fault==="throws"?"fails":"is never answered"}`,async()=>{
 const run=await build({...corpus.cases[0]!,units:3},fault);
 try{
  for(let left=3;left>0;left--){expect(await until(()=>run.live()===1,1500)).toBe(true);await new Promise(done=>setTimeout(done,80));expect(run.live()).toBe(1);run.clients.find(client=>client.state.admitted&&!client.state.closed)!.finish();}
  expect(run.asks()).toBeGreaterThan(0);expect(run.clients.every(client=>client.state.admitted)).toBe(true);
 }finally{await run.close();}
},8000);

test("memory lent to a build that has ended meanwhile goes straight back",async()=>{
 const pool={lent:0,room:4000},run=await build({...corpus.cases[0]!},"late",pool);
 expect(await until(()=>run.asks()>0,1500)).toBe(true);await run.close();
 await new Promise(done=>setTimeout(done,300));expect(pool.lent).toBe(0);
},8000);

test("two builds that compete for room for one more unit both finish and never borrow more than there is",async()=>{
 const pool={lent:0,room:700},row={...corpus.cases[0]!,units:3},builds=await Promise.all([build(row,"none",pool),build(row,"none",pool)]);let most=0;
 const watch=setInterval(()=>{most=Math.max(most,pool.lent);},1);
 try{
  expect(await until(()=>builds.some(run=>run.live()===2),1500)).toBe(true);expect(builds.map(run=>run.live()).sort()).toEqual([1,2]);
  for(let step=0;step<200&&builds.some(run=>run.clients.some(client=>!client.state.closed));step++){for(const run of builds)run.clients.find(client=>client.state.admitted&&!client.state.closed)?.finish();await new Promise(done=>setTimeout(done,20));}
  expect(builds.every(run=>run.clients.every(client=>client.state.admitted))).toBe(true);expect(most).toBeLessThanOrEqual(pool.room);
  expect(await until(()=>pool.lent===0,1500)).toBe(true);
 }finally{clearInterval(watch);for(const run of builds)await run.close();}
},12000);

test("an unknown memory need is not measured: it never leaves this host and never asks for memory",()=>{
 using db=new Database(":memory:");
 for(const row of corpus.unknownNeeds){
  const need=Number("needMiB" in row?row.needMiB:undefined);
  expect((db.query("select coalesce(?1>?2,0) as above").get(Number.isNaN(need)?null:need,corpus.cases[0]!.grantMiB) as {above:number}).above,row.name).toBe(0);
  expect(decideGrantGrowthV1({needMegabytes:need,grantMegabytes:corpus.cases[0]!.grantMiB,local,fleet:undefined}),row.name).toEqual({kind:"fits"});
 }
});

test("a policy that lacks a limit is refused by its name",()=>{
 expect(requireGrowthPolicyV1(ADMISSION_POLICY_V1.growth)).toBe(ADMISSION_POLICY_V1.growth);
 for(const key of ["widthStepBytes","toleranceBasisPoints","waitMilliseconds"] as const){
  const {[key]:_,...rest}=ADMISSION_POLICY_V1.growth;
  expect(()=>requireGrowthPolicyV1(rest),key).toThrow("native-build.admission.growth-policy-key-missing");
  expect(()=>requireGrowthPolicyV1(rest),key).toThrow(key);
 }
});
