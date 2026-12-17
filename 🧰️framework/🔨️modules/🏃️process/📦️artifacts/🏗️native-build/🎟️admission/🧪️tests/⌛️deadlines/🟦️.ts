/** ⌛️ Contract: every request to the admission broker ends in a verdict, never in silence. A waiting unit hears from the broker every heartbeat, a unit that waits with nothing running runs alone after the stall bound, a unit older than the queue bound is refused only when it can never run (above the whole memory of the machine, or beyond the grant of its build) and otherwise holds the admission door until it runs alone, a grant growth that never answers ends at its own bound, and the Rust scheduler's silence bound and attempts equal the policy.
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`, `Policy.bounds`)
 * @see ../../🦀️.rs (`ADMISSION_SILENCE`, `admit_with_retries`) */
import {readFileSync} from "node:fs";
import {createConnection} from "node:net";
import {expect,test} from "bun:test";
import {ADMISSION_POLICY_V1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type GrantGrowthPortV1,type GrowthHostV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(crate:string):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid:1});
const history=(units:Readonly<Record<string,number>>)=>new Map<string,readonly UnitObservationV1[]>(Object.entries(units).map(([crate,peak])=>{
 const key=unitKeyV1(unit(crate),pass.profile);
 return [key,[{v:1,key,peakRssBytes:peak*MiB,peakChargedBytes:peak*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]];
}));
const connect=(endpoint:string,request:Record<string,unknown>)=>{
 const socket=createConnection(endpoint),replies:Record<string,unknown>[]=[],readers:((reply:Record<string,unknown>|undefined)=>void)[]=[];
 let partial="",closed=false;
 socket.setTimeout(8000);
 socket.on("error",()=>undefined);
 socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
 socket.on("close",()=>{closed=true;for(const reader of readers.splice(0))reader(undefined);});
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){const reply=JSON.parse(partial.slice(0,next));partial=partial.slice(next+1);replies.push(reply);const reader=readers.shift();if(reader)reader(reply);}});
 return {socket,replies,next:()=>new Promise<Record<string,unknown>|undefined>(accept=>{const pending=replies.length>seen?replies[seen]:undefined;if(pending){seen++;accept(pending);return;}if(closed){accept(undefined);return;}readers.push(reply=>{if(reply)seen++;accept(reply);});})};
 var seen=0;
};
const eventually=async(check:()=>boolean,limit=6000)=>{const started=Date.now();while(!check()&&Date.now()-started<limit)await new Promise(done=>setTimeout(done,10));return check();};
const common={available:()=>undefined,warden:()=>"calm" as const,cancels:()=>[]};

test("the Rust scheduler's silence bound and attempts equal the policy",()=>{
 const source=readFileSync(new URL("../../🦀️.rs",import.meta.url),"utf8"),silence=/const ADMISSION_SILENCE: Duration = Duration::from_millis\(([\d_]+)\);/u.exec(source)?.[1],attempts=/const ADMISSION_ATTEMPTS: u32 = (\d+);/u.exec(source)?.[1];
 expect(Number(silence?.replaceAll("_",""))).toBe(ADMISSION_POLICY_V1.bounds.silenceMilliseconds);
 expect(Number(attempts)).toBe(ADMISSION_POLICY_V1.bounds.attempts);
 expect(ADMISSION_POLICY_V1.bounds.heartbeatMilliseconds*2).toBeLessThan(ADMISSION_POLICY_V1.bounds.silenceMilliseconds);
 expect(ADMISSION_POLICY_V1.bounds.predictMilliseconds+ADMISSION_POLICY_V1.bounds.heartbeatMilliseconds).toBeLessThan(ADMISSION_POLICY_V1.bounds.silenceMilliseconds);
});

test("a unit that waits with nothing running (the driver holds the whole grant) is heard from and then runs alone, never silent for ever",async()=>{
 const lines:string[]=[],broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,parentMemoryAllowanceBytes:512*MiB,history:history({first:100}),...common,log:line=>lines.push(line),waits:{publishMilliseconds:20,progressMilliseconds:60000},bounds:{heartbeatMilliseconds:60,stallMilliseconds:250}});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:512*MiB,swapOutBytesPerSecond:null});
 const first=connect(broker.endpoint,unit("first"));
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await eventually(()=>first.replies.some(reply=>reply.admitted===true))).toBe(true);
  expect(first.replies.filter(reply=>reply.admitted===false).length).toBeGreaterThanOrEqual(2);
  expect(lines.some(line=>line.includes("unit first waited")&&line.includes("with no unit running")&&line.includes(" / Einheit first wartete"))).toBe(true);
  expect(broker.stats()).toMatchObject({running:1,waiting:0});
 }finally{first.socket.destroy();await broker.close();}
});

test("two units that each exceed the budget run one after the other: the stall bound forces one at a time, never both beside each other",async()=>{
 const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:512*MiB,history:history({first:600,second:600}),...common,waits:{publishMilliseconds:20,progressMilliseconds:60000},bounds:{heartbeatMilliseconds:60,stallMilliseconds:100}});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:null});
 const first=connect(broker.endpoint,unit("first")),second=connect(broker.endpoint,unit("second"));
 try{
  expect(await eventually(()=>first.replies.some(reply=>reply.admitted===true)||second.replies.some(reply=>reply.admitted===true))).toBe(true);
  await new Promise(done=>setTimeout(done,600));
  expect(broker.stats()).toMatchObject({running:1,waiting:1});
  const [winner,loser]=first.replies.some(reply=>reply.admitted===true)?[first,second]:[second,first];
  expect(loser.replies.some(reply=>reply.admitted===true)).toBe(false);
  winner.socket.write(JSON.stringify({v:1,op:"done",exit:0,peakRssBytes:600*MiB,userMs:1,sysMs:1,startMs:1,endMs:2,rmetaMs:null})+"\n");
  expect(await eventually(()=>loser.replies.some(reply=>reply.admitted===true))).toBe(true);
 }finally{first.socket.destroy();second.socket.destroy();await broker.close();}
});

test("a unit queued behind a running unit gets a heartbeat of the broker at every bound",async()=>{
 const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,history:history({first:600,second:600}),...common,waits:{publishMilliseconds:20,progressMilliseconds:60000},bounds:{heartbeatMilliseconds:60}});
 broker.registerPass(pass);
 const first=connect(broker.endpoint,unit("first")),second=connect(broker.endpoint,unit("second"));
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:true});
  expect(await second.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await eventually(()=>second.replies.length>=4)).toBe(true);
  expect(second.replies.every(reply=>reply.op==="verdict"&&reply.admitted===false)).toBe(true);
 }finally{first.socket.destroy();second.socket.destroy();await broker.close();}
});

test("a unit older than the queue bound that fits the machine is never refused: it holds the admission door, no other unit is admitted, and it runs alone once the running one is done",async()=>{
 const lines:string[]=[],broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,history:history({first:600,second:600,third:100}),...common,log:line=>lines.push(line),waits:{publishMilliseconds:20,progressMilliseconds:60000},bounds:{heartbeatMilliseconds:60,queueMilliseconds:300}});
 broker.registerPass(pass);
 const first=connect(broker.endpoint,unit("first")),second=connect(broker.endpoint,unit("second"));
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:true});
  expect(await eventually(()=>lines.some(line=>line.includes("unit second waited")&&line.includes("holds the admission door")&&line.includes(" / Einheit second wartete")&&line.includes("Zulassungstür")))).toBe(true);
  const third=connect(broker.endpoint,unit("third"));
  expect(await eventually(()=>broker.stats().waiting===2)).toBe(true);
  await new Promise(done=>setTimeout(done,400));
  expect(second.replies.some(reply=>reply.op==="refused")).toBe(false);
  expect([second,third].some(row=>row.replies.some(reply=>reply.admitted===true))).toBe(false);
  first.socket.destroy();
  expect(await eventually(()=>second.replies.some(reply=>reply.admitted===true))).toBe(true);
  expect(lines.some(line=>line.includes("is refused"))).toBe(false);
  third.socket.destroy();
 }finally{first.socket.destroy();second.socket.destroy();await broker.close();}
});

test("a unit above the whole memory of the machine is refused at once as beyond the host, in both languages in the log; a unit that only does not fit now is not",async()=>{
 const lines:string[]=[],broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,totalBytes:1024*MiB,history:history({huge:2048,fits:500}),...common,log:line=>lines.push(line),waits:{publishMilliseconds:20,progressMilliseconds:60000},bounds:{heartbeatMilliseconds:60,queueMilliseconds:600000}});
 broker.registerPass(pass);
 const huge=connect(broker.endpoint,unit("huge")),fits=connect(broker.endpoint,unit("fits"));
 try{
  expect(await eventually(()=>huge.replies.some(reply=>reply.op==="refused"))).toBe(true);
  expect(huge.replies.at(-1)).toMatchObject({v:1,op:"refused",reason:"beyond-host",allowanceBytes:1024*MiB});
  expect((huge.replies.at(-1) as {predictedBytes:number}).predictedBytes).toBeGreaterThan(1024*MiB);
  expect(lines.some(line=>line.includes("unit huge needs about ")&&line.includes(" MB but this machine carries 1024 MB in all")&&line.includes(" / Einheit huge braucht etwa "))).toBe(true);
  expect(await eventually(()=>fits.replies.some(reply=>reply.admitted===true))).toBe(true);
  expect(fits.replies.some(reply=>reply.op==="refused")).toBe(false);
 }finally{huge.socket.destroy();fits.socket.destroy();await broker.close();}
});

test("a grant growth whose gate never answers (it ignores its signal) ends at its bound, the waiter is withdrawn and the unit still gets its verdict",async()=>{
 const host:GrowthHostV1={origin:"g1-server",totalMegabytes:32768,availableMegabytes:20000,floorMegabytes:2048,interactiveReserveMegabytes:4096,budgetBasisPoints:9000};
 let asks=0,signal:AbortSignal|undefined;
 const port:GrantGrowthPortV1={local:()=>host,fleet:()=>[],acquire:ask=>{asks++;signal=ask.signal;return new Promise(()=>undefined);}};
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history({first:256}),parentMemoryAllowanceBytes:1333*MiB,growth:port,...common,waits:{publishMilliseconds:20,progressMilliseconds:60000},growthPolicy:{overheadWaitMilliseconds:100,progressMilliseconds:50},bounds:{growthGraceMilliseconds:100,stallMilliseconds:300}});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:1500*MiB,swapOutBytesPerSecond:null});
 const first=connect(broker.endpoint,unit("first"));
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:false});
  expect(await eventually(()=>first.replies.some(reply=>reply.admitted===true))).toBe(true);
  expect(asks).toBe(1);
  expect(signal?.aborted).toBe(true);
  expect(first.replies.filter(reply=>reply.admitted===false).length).toBeGreaterThanOrEqual(2);
 }finally{first.socket.destroy();await broker.close();}
});

test("a fleet-only pass says so in its headroom probe, so that the wrapper never waits outside the slot for a refusal",async()=>{
 const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,history:history({}),...common});
 broker.registerPass({...pass,id:"fleet-pass",placement:"fleet-only"});
 const probe=connect(broker.endpoint,{...unit("first"),pass:"fleet-pass",op:"probe"});
 try{expect(await probe.next()).toEqual({v:1,op:"headroom",wait:true,fleetOnly:true});}finally{probe.socket.destroy();await broker.close();}
});


test("managed Wasm finals are refused only when their grant cannot carry them; one that fits the grant runs alone, at once when the foreign work leaves room for it and after the stall bound otherwise, whatever the physical room is",async()=>{
 const {default:Ajv}=await import("ajv"),{Database}=await import("bun:sqlite"),schema=await Bun.file(new URL("./wasm-schema.json",import.meta.url)).json(),cases=await Bun.file(new URL("./wasm-cases.json",import.meta.url)).json();
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const wire=await Bun.file(new URL("../../🧬️schema/🔣️.json",import.meta.url)).json(),validRefusal=new Ajv({strict:true}).compile(wire.definitions.RefusalV1);
 const db=new Database(":memory:");
 try{for(const row of cases){
  const request={...unit("wasm_final"),target:"wasm32-wasip2",crateTypes:["cdylib"],primary:true,emitsLink:true},key=unitKeyV1(request,pass.profile),rows=new Map<string,readonly UnitObservationV1[]>([[key,[{v:1,key,peakRssBytes:100*MiB,peakChargedBytes:100*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]]]);
  const predictedMegabytes=256;
  const oracle=db.query("select case when ?1 + ?2 < ?4 then 'parent-memory' else 'alone' end reason, case when ?1 + ?2 - ?3 < ?4 then 'stall' else 'at-once' end wait").get(row.grant,row.growthMegabytes??0,row.overhead,predictedMegabytes) as {reason:string;wait:string};
  expect(oracle.reason,row.name).toBe(row.reason);
  if(row.reason==="alone")expect(oracle.wait,row.name).toBe(row.wait);
  let asks=0,released=0,availableNow=row.available;
  const amounts:number[]=[];
  const growth:GrantGrowthPortV1={local:()=>({origin:"test",totalMegabytes:32768,availableMegabytes:20000,floorMegabytes:2048,interactiveReserveMegabytes:4096,budgetBasisPoints:9000}),fleet:()=>[],acquire:async request=>{
   asks++;
   if(row.growthMegabytes===undefined)return {granted:false,reason:"timeout"};
   amounts.push(request.extraMegabytes);
   return {granted:true,megabytes:request.extraMegabytes,release:()=>{released++;}};
  }};
  const broker=await startAdmissionBrokerV1({physicalBytes:15*1024*MiB,reserveBytes:0,totalBytes:16*1024*MiB,parentMemoryAllowanceBytes:row.grant*MiB,history:rows,growth,available:()=>availableNow*MiB,warden:()=>"calm",cancels:()=>[],waits:{publishMilliseconds:20,progressMilliseconds:40},growthPolicy:{overheadWaitMilliseconds:20},bounds:{heartbeatMilliseconds:40,stallMilliseconds:80,queueMilliseconds:300}});
  broker.registerPass(pass);broker.observe({nonRustcBytes:row.overhead*MiB,swapOutBytesPerSecond:null});const client=connect(broker.endpoint,request);
  try{
   if(row.reason==="alone"){
    if(row.wait==="stall"){
     await new Promise(done=>setTimeout(done,20));
     expect(client.replies.some(reply=>reply.admitted===true),row.name).toBe(false);
    }
    expect(await eventually(()=>client.replies.some(reply=>reply.admitted===true)),row.name).toBe(true);
    expect(client.replies.some(reply=>reply.op==="refused"),row.name).toBe(false);
    client.socket.destroy();
    expect(await eventually(()=>released===(row.growthMegabytes===undefined?0:1)),row.name).toBe(true);
   }else{
    expect(await eventually(()=>client.replies.some(reply=>reply.op==="refused")),row.name).toBe(true);
    expect(client.replies.some(reply=>reply.admitted===true),row.name).toBe(false);
    expect(client.replies.at(-1),row.name).toMatchObject({op:"refused",reason:row.reason,predictedBytes:predictedMegabytes*MiB});
    expect(validRefusal(client.replies.at(-1)),row.name).toBe(true);
   }
   if(row.growthMegabytes!==undefined){expect(amounts).toEqual([row.growthMegabytes]);expect(released).toBe(1);}
  }finally{client.socket.destroy();await broker.close();}
 }}finally{db.close();}
});


test("a cold managed Wasm final with no grant room gets a bounded refusal",async()=>{
 const request={...unit("cold_wasm"),target:"wasm32-wasip2",crateTypes:["cdylib"],primary:true,emitsLink:true};
 const broker=await startAdmissionBrokerV1({physicalBytes:15*1024*MiB,parentMemoryAllowanceBytes:1*MiB,history:new Map(),available:()=>0,warden:()=>"calm",cancels:()=>[],bounds:{predictMilliseconds:100}});broker.registerPass(pass);const client=connect(broker.endpoint,request);
 try{expect(await eventually(()=>client.replies.some(reply=>reply.op==="refused"))).toBe(true);expect(client.replies.some(reply=>reply.admitted===true)).toBe(false);expect(client.replies.at(-1)).toMatchObject({op:"refused",reason:"parent-memory"});}finally{client.socket.destroy();await broker.close();}
});
