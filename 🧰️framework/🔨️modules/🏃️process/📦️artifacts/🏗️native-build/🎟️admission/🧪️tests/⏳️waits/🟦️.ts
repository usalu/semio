/** ⏳️ Contract: a waiting compile unit is never silent: the broker prints what it waits for and for how long (English and German) and publishes the rows of every waiting unit; a grant growth waits beside the units that fit, not in front of them.
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`, `formatWaitV1`) */
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import {createConnection} from "node:net";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {ADMISSION_POLICY_V1,formatWaitV1,startAdmissionBrokerV1,waitNameV1,waitValuesV1,unitKeyV1,type AdmitRequestV1,type GrantGrowthPortV1,type GrowthHostV1,type UnitObservationV1,type UnitWaitV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json";

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(crate:string):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid:1});
const history=(units:Readonly<Record<string,number>>)=>new Map<string,readonly UnitObservationV1[]>(Object.entries(units).map(([crate,peak])=>{
 const key=unitKeyV1(unit(crate),pass.profile);
 return [key,[{v:1,key,peakRssBytes:peak*MiB,peakChargedBytes:peak*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]];
}));
const connect=(endpoint:string,request:AdmitRequestV1)=>{
 const socket=createConnection(endpoint),queue:Record<string,unknown>[]=[],readers:((reply:Record<string,unknown>)=>void)[]=[];
 let partial="";
 socket.setTimeout(8000);
 socket.on("error",()=>undefined);
 socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){const reply=JSON.parse(partial.slice(0,next));partial=partial.slice(next+1);const reader=readers.shift();if(reader)reader(reply);else queue.push(reply);}});
 return {socket,next:()=>queue.length?Promise.resolve(queue.shift()!):new Promise<Record<string,unknown>>(accept=>{readers.push(accept);})};
};
const admitted=async(client:ReturnType<typeof connect>)=>{for(;;){const reply=await client.next();if(reply.admitted===true)return reply;}};
const eventually=async(check:()=>boolean)=>{const started=Date.now();while(!check()&&Date.now()-started<4000)await new Promise(done=>setTimeout(done,10));return check();};

test("the status lines of waiting units equal the independent Python oracle in both languages",()=>{
 const result=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url)),fileURLToPath(new URL("../../🧬️schema/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual(corpus.lines);
 for(const language of ["en","de"] as const)expect(corpus.rows.map(item=>formatWaitV1(language,"row",{pid:4242,text:formatWaitV1(language,waitNameV1(item.row as UnitWaitV1),{...waitValuesV1(item.row as UnitWaitV1),seconds:item.row.seconds+Math.max(0,Math.round((item.now-item.published)/1000))})})),language).toEqual(corpus.lines[language]);
});

test("every waiting text exists in English and German with the same placeholders",()=>{
 const en=schema.definitions.Messages.const.en.waits,de=schema.definitions.Messages.const.de.waits,holes=(text:string)=>[...text.matchAll(/\{([a-z]+)\}/gu)].map(row=>row[1]).sort();
 expect(Object.keys(de).sort()).toEqual(Object.keys(en).sort());
 for(const name of Object.keys(en) as (keyof typeof en)[]){expect(holes(de[name]),name).toEqual(holes(en[name]));expect(formatWaitV1("en",name,{}),name).not.toBe(formatWaitV1("de",name,{}));}
});

test("a unit queued behind a running unit prints its wait in both languages and is published until it runs",async()=>{
 const lines:string[]=[],published:(readonly UnitWaitV1[])[]=[];
 const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,history:history({first:600,second:600}),available:()=>undefined,warden:()=>"calm",cancels:()=>[],log:line=>lines.push(line),onWaits:rows=>published.push(rows),waits:{publishMilliseconds:20,progressMilliseconds:40}});
 broker.registerPass(pass);
 const first=connect(broker.endpoint,unit("first")),second=connect(broker.endpoint,unit("second"));
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:true});
  expect(await second.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await eventually(()=>published.some(rows=>rows.some(row=>row.unit==="second"&&row.reason==="queue"&&row.place===1&&row.count===1&&row.running===1)))).toBe(true);
  expect(await eventually(()=>lines.some(line=>line.includes("unit second waits in the broker queue (place 1 of 1)")&&line.includes(" / Einheit second wartet in der Warteschlange des Brokers (Platz 1 von 1)")))).toBe(true);
  first.socket.destroy();
  expect(await second.next()).toMatchObject({op:"verdict",admitted:true});
  expect(await eventually(()=>published.at(-1)?.length===0)).toBe(true);
 }finally{first.socket.destroy();second.socket.destroy();await broker.close();}
});

test("a unit held back by the host memory guard or swap rate while nothing runs publishes the guard reason, a real stall with a calm host still publishes idle",async()=>{
 const held=async(level:"calm"|"guard",swapping:boolean,available:number)=>{
  const published:(readonly UnitWaitV1[])[]=[];
  const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,history:history({first:300}),available:()=>available*MiB,warden:()=>level,cancels:()=>[],onWaits:rows=>published.push(rows),waits:{publishMilliseconds:20,progressMilliseconds:40}});
  broker.registerPass(pass);
  broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:swapping?ADMISSION_POLICY_V1.swapOutBytesPerSecond+1:null});
  const first=connect(broker.endpoint,unit("first"));
  try{
   expect(await first.next()).toMatchObject({op:"verdict",admitted:false});
   await eventually(()=>published.some(rows=>rows.some(row=>row.unit==="first"&&row.running===0)));
   return published.flat().filter(row=>row.unit==="first"&&row.running===0).map(row=>row.reason);
  }finally{first.socket.destroy();await broker.close();}
 };
 expect(new Set(await held("calm",true,900))).toEqual(new Set(["guard"]));
 expect(new Set(await held("guard",false,900))).toEqual(new Set(["guard"]));
 expect(new Set(await held("calm",false,10))).toEqual(new Set(["idle"]));
});

test("a grant growth is a published wait beside the units that fit, which run meanwhile",async()=>{
 const published:(readonly UnitWaitV1[])[]=[],host:GrowthHostV1={origin:"g1-server",totalMegabytes:32768,availableMegabytes:3000,floorMegabytes:2048,interactiveReserveMegabytes:4096,budgetBasisPoints:9000};
 let signal:AbortSignal|undefined;
 const port:GrantGrowthPortV1={local:()=>host,fleet:()=>[],acquire:ask=>new Promise(accept=>{signal=ask.signal;ask.signal.addEventListener("abort",()=>accept({granted:false,reason:"cancelled"}),{once:true});})};
 const broker=await startAdmissionBrokerV1({physicalBytes:32*1024*MiB,history:history({big:4894,small:200}),parentMemoryAllowanceBytes:1536*MiB,growth:port,available:()=>undefined,warden:()=>"calm",cancels:()=>[],onWaits:rows=>published.push(rows),waits:{publishMilliseconds:20,progressMilliseconds:40}});
 broker.registerPass(pass);
 const big=connect(broker.endpoint,unit("big")),small=connect(broker.endpoint,unit("small"));
 try{
  expect(await big.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await small.next()).toMatchObject({op:"verdict",admitted:true});
  expect(await eventually(()=>published.some(rows=>rows.some(row=>row.unit==="big"&&row.reason==="growth")))).toBe(true);
  big.socket.destroy();
  expect(await eventually(()=>signal?.aborted===true)).toBe(true);
 }finally{big.socket.destroy();small.socket.destroy();await broker.close();}
});

test("the driver's own memory above the grant is grown by the difference, not waited out: the unit that fits the grant alone runs at once",async()=>{
 const asks:number[]=[],host:GrowthHostV1={origin:"g1-server",totalMegabytes:32768,availableMegabytes:20000,floorMegabytes:2048,interactiveReserveMegabytes:4096,budgetBasisPoints:9000};
 const port:GrantGrowthPortV1={local:()=>host,fleet:()=>[],acquire:async ask=>{asks.push(ask.extraMegabytes);return{granted:true,release:()=>undefined};}};
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history({first:256}),parentMemoryAllowanceBytes:1333*MiB,growth:port,available:()=>undefined,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:1500*MiB,swapOutBytesPerSecond:null});
 const first=connect(broker.endpoint,unit("first"));
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await first.next()).toMatchObject({op:"verdict",admitted:true});
  expect(asks).toHaveLength(1);
  expect(asks[0]).toBe(Math.ceil((Math.ceil(1.15*256*MiB)+1500*MiB-1333*MiB)/MiB));
 }finally{first.socket.destroy();await broker.close();}
});

test("a unit that stalls because the driver grew after it arrived is rescued by a further growth, never left idle",async()=>{
 const asks:number[]=[],host:GrowthHostV1={origin:"g1-server",totalMegabytes:32768,availableMegabytes:20000,floorMegabytes:2048,interactiveReserveMegabytes:4096,budgetBasisPoints:9000};
 const port:GrantGrowthPortV1={local:()=>host,fleet:()=>[],acquire:async ask=>{asks.push(ask.extraMegabytes);return{granted:true,release:()=>undefined};}};
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history({first:1500}),parentMemoryAllowanceBytes:2000*MiB,growth:port,available:()=>undefined,warden:()=>"calm",cancels:()=>[],waits:{publishMilliseconds:20,progressMilliseconds:40}});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:ADMISSION_POLICY_V1.swapOutBytesPerSecond+1});
 const first=connect(broker.endpoint,unit("first"));
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:false});
  broker.observe({nonRustcBytes:1000*MiB,swapOutBytesPerSecond:null});
  expect(await first.next()).toMatchObject({op:"verdict",admitted:true});
  expect(asks).toHaveLength(1);
  expect(asks[0]).toBe(Math.ceil((Math.ceil(1.15*1500*MiB)+1000*MiB-2000*MiB)/MiB));
 }finally{first.socket.destroy();await broker.close();}
});

test("a queue whose whole budget is held by work outside it says so and then drains by its order: only the first unit waits out the stall bound, every next one runs as soon as nothing runs",async()=>{
 const lines:string[]=[],published:(readonly UnitWaitV1[])[]=[];let clock=1_000_000;
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,reserveBytes:0,history:history({first:600,second:600,third:600}),parentMemoryAllowanceBytes:1000*MiB,now:()=>clock,available:()=>undefined,warden:()=>"calm",cancels:()=>[],log:line=>lines.push(line),onWaits:rows=>published.push(rows),waits:{publishMilliseconds:20,progressMilliseconds:40}});
 broker.registerPass(pass);
 const hold=()=>broker.observe({nonRustcBytes:1000*MiB,swapOutBytesPerSecond:null});
 hold();
 expect(broker.stats().budgetBytes).toBe(0);
 const first=connect(broker.endpoint,unit("first")),second=connect(broker.endpoint,{...unit("second"),pid:2}),third=connect(broker.endpoint,{...unit("third"),pid:3});
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await second.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await third.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await eventually(()=>published.some(rows=>rows.some(row=>row.unit==="first"&&row.reason==="exclusive"&&row.foreignMegabytes===1000&&row.budgetMegabytes===0&&row.running===0)))).toBe(true);
  clock+=100;hold();
  expect(await eventually(()=>lines.some(line=>line.includes("behind work the queue does not order: 1000 MB")&&line.includes(" / Einheit first wartet")&&line.includes("hinter Arbeit, die die Warteschlange nicht ordnet")))).toBe(true);
  expect(broker.stats()).toMatchObject({running:0,waiting:3});
  clock+=ADMISSION_POLICY_V1.bounds.stallMilliseconds;hold();
  expect(await admitted(first)).toMatchObject({op:"verdict",admitted:true});
  expect(broker.stats()).toMatchObject({running:1,waiting:2});
  first.socket.destroy();
  expect(await admitted(second)).toMatchObject({op:"verdict",admitted:true});
  expect(broker.stats()).toMatchObject({running:1,waiting:1});
  second.socket.destroy();
  expect(await admitted(third)).toMatchObject({op:"verdict",admitted:true});
  expect(lines.filter(line=>line.includes("selected for the next solo admission check"))).toHaveLength(1);
 }finally{first.socket.destroy();second.socket.destroy();third.socket.destroy();await broker.close();}
});

test("when the work outside the queue ends, the order of the queue is back to the budget: the drain by order stops",async()=>{
 let clock=1_000_000;
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,reserveBytes:0,history:history({first:600,second:600,third:600}),parentMemoryAllowanceBytes:1000*MiB,now:()=>clock,available:()=>undefined,warden:()=>"calm",cancels:()=>[],waits:{publishMilliseconds:20,progressMilliseconds:40}});
 broker.registerPass(pass);
 const hold=()=>broker.observe({nonRustcBytes:1000*MiB,swapOutBytesPerSecond:null});
 hold();
 const first=connect(broker.endpoint,unit("first")),second=connect(broker.endpoint,{...unit("second"),pid:2}),third=connect(broker.endpoint,{...unit("third"),pid:3});
 try{
  expect(await first.next()).toMatchObject({admitted:false});
  clock+=ADMISSION_POLICY_V1.bounds.stallMilliseconds;hold();
  expect(await admitted(first)).toMatchObject({admitted:true});
  clock+=ADMISSION_POLICY_V1.nonRustcWindowMs+1;
  broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:null});
  first.socket.destroy();
  expect(await admitted(second)).toMatchObject({admitted:true});
  expect(broker.stats()).toMatchObject({running:1,waiting:1});
  await new Promise(done=>setTimeout(done,150));
  expect(broker.stats()).toMatchObject({running:1,waiting:1});
 }finally{first.socket.destroy();second.socket.destroy();third.socket.destroy();await broker.close();}
});

test("a wrapper asks whether a process of its tree still waits for admission: true while the unit is queued, false once it runs or for any other process",async()=>{
 const validate=new Ajv({strict:false,allErrors:true});validate.addSchema({...schema,$id:"admission"});
 const ask=(endpoint:string,pids:readonly number[])=>new Promise<Record<string,unknown>>(done=>{
  const request={v:1,op:"queue",pass:pass.id,pids},socket=createConnection(endpoint);let text="";
  expect(validate.validate("admission#/definitions/QueueRequestV1",request)).toBe(true);
  socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
  socket.on("data",chunk=>{text+=chunk;if(text.includes("\n")){socket.destroy();done(JSON.parse(text));}});
 });
 const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,history:history({first:600,second:600}),available:()=>undefined,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 const first=connect(broker.endpoint,{...unit("first"),pid:11}),second=connect(broker.endpoint,{...unit("second"),pid:22});
 try{
  expect(await first.next()).toMatchObject({admitted:true});
  expect(await second.next()).toMatchObject({admitted:false});
  const reply=await ask(broker.endpoint,[22,23]);
  expect(validate.validate("admission#/definitions/QueueV1",reply)).toBe(true);
  expect(reply).toEqual({v:1,op:"queued",waiting:true});
  expect(await ask(broker.endpoint,[11])).toEqual({v:1,op:"queued",waiting:false});
  expect(await ask(broker.endpoint,[])).toEqual({v:1,op:"queued",waiting:false});
  first.socket.destroy();
  expect(await second.next()).toMatchObject({admitted:true});
  expect(await ask(broker.endpoint,[22])).toEqual({v:1,op:"queued",waiting:false});
 }finally{first.socket.destroy();second.socket.destroy();await broker.close();}
});
