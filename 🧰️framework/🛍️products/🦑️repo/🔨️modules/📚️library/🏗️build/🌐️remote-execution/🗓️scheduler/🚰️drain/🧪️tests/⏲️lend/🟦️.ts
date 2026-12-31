/** ⏲️ Law: a mark can be lent open for at most ten minutes. While the lend runs the machine takes compile units and plain actions and nothing with a gate class; without a renewal the mark holds again by itself with its reason, setter and end, also for a scheduler that starts anew; a reader that does not know the row keeps the machine shut.
 * A made-up fleet and clock; the marks lie in a temporary folder.
 * @see ../../🟦️.ts, ../../⌨️command/🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../../🗄️content/🟦️.ts";
import {requireRemoteExecutionShapeV1,type RemoteExecutionDigestV1,type RemoteExecutionPollAnswerV1} from "../../../../🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSnapshotV1} from "../../../🟦️.ts";
import * as drain from "../../🟦️.ts";
import {runSchedulerDrainCommandV1} from "../../⌨️command/🟦️.ts";
import cases from "./🔣️.json";

type Job={tied?:string;klass?:string;runs:string;expect:string;to?:string[]};
type Case={id:string;marks:[string,number,number][];lends:[string,number,number][];held:string[];opened:[string,string][];atSeconds:number;jobs:Job[]};
const table=cases.cases as unknown as Case[];
const START=1_800_000_000_000,folder=mkdtempSync(join(tmpdir(),"drain-lend-"));
afterAll(()=>rmSync(folder,{recursive:true,force:true}));
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const blobs=new Map<string,Uint8Array>();
const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:sha(bytes),size:bytes.length};blobs.set(digest.hash,bytes);return digest;};
const content={has:async(_:string,hash:string)=>blobs.has(hash),missing:async(_:string,digests:readonly RemoteExecutionDigestV1[])=>digests.filter(digest=>!blobs.has(digest.hash)),read:async(_:string,digest:RemoteExecutionDigestV1)=>blobs.get(digest.hash),readActionResult:async()=>undefined,writeActionResult:async()=>{}} as unknown as RemoteExecutionContentV1;
const hub=()=>({originId:"g1-server"});
const until=async(done:()=>boolean,step:string=""):Promise<void>=>{for(const end=Date.now()+5_000;!done();await Bun.sleep(5))if(Date.now()>end)throw Error(`not reached: ${step}`);};
const row=(origin:string,set:number,end:number,reason:string="disk swap")=>({origin,reason,setBy:"ueli",setAtMs:START+set*1000,untilMs:START+end*1000});
let jobs=0;

/** 🎭️ A hub with a scheduler on a made-up clock that follows the mark file `name`. */
function fleet(name:string,workers:readonly string[]=cases.workers,clock:{seconds:number}={seconds:0}){
 const path=join(folder,name),now=()=>START+clock.seconds*1000;
 const scheduler=new RemoteExecutionSchedulerV1({content,now,drains:drain.schedulerDrainReaderV1({path,say:()=>{},everyMs:0}),unmatchedSeconds:100_000,lingerSeconds:0.01,leaseSeconds:100_000,maximumAttempts:3,defaultActionSeconds:100_000,maximumActionSeconds:100_000,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:100_000,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0});
 const ids=new Map(workers.map(origin=>[origin,scheduler.register({version:1,name:origin,host:"h",platform:"linux-x64",runtime:"test",capacity:{cores:8,memoryMegabytes:32768},origin,startedMs:START,properties:[{name:"semio-pin",value:origin},{name:"semio-offload-format",value:"argv-1"},{name:"semio-offload-format",value:"command-1"},{name:"semio-operation",value:"graph"},{name:"semio-operation",value:"test"}],concurrency:9,sandbox:"isolated-root",confinement:"none",network:"unenforced"} as never).id])),stop=new AbortController();
 const took=new Map<string,string>(),tasks=new Map<string,string>();
 const poll=(origin:string)=>{void scheduler.poll(ids.get(origin)!,60_000,stop.signal).then((answer:RemoteExecutionPollAnswerV1)=>{if(answer.task!==null){took.set(answer.task.action.hash,origin);tasks.set(answer.task.action.hash,answer.task.id);}});};
 const submit=({tied,klass,runs}:Readonly<{tied?:string;klass?:string;runs:string}>)=>{
  const command=put(encodeProtobufV1(REAPI_V1.command,{arguments:["t",name,String(jobs++)]})),step=runs==="unit"||runs==="command";
  const properties=[{name:"semio-origin",value:"requester"},...step?[{name:"semio-offload-format",value:runs==="command"?"command-1":"argv-1"}]:[{name:"semio-operation",value:runs}],...tied===undefined?[]:[{name:"semio-pin",value:tied}],...klass===undefined?[]:[{name:"semio-need-class",value:klass}],{name:"semio-peak-mb",value:"64"}];
  const action=put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},input_root_digest:{hash:sha(new Uint8Array()),size_bytes:0},do_not_cache:true,platform:{properties}}));
  const rows:RemoteExecutionSnapshotV1[]=[];
  void(async()=>{for await(const snapshot of scheduler.execute({instance:"main",action,skipCacheLookup:false},stop.signal))rows.push(snapshot);})();
  return {action,rows,settled:()=>until(()=>rows.length>0&&rows.at(-1)!.stage!=="CACHE_CHECK"),last:()=>rows.at(-1)!,worker:()=>took.get(action.hash)};
 };
 const running=(origin:string,action:RemoteExecutionDigestV1)=>scheduler.heartbeat(ids.get(origin)!,[tasks.get(action.hash)!]).cancel;
 const finish=(origin:string,action:RemoteExecutionDigestV1)=>scheduler.report(ids.get(origin)!,tasks.get(action.hash)!,{version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")});
 const serves=(origin:string)=>{scheduler.acceptLoad({version:1,origin,platform:{key:"k",os:"linux",arch:"x64",toolchain:null,target:null},capacity:{cores:8,memoryMegabytes:32768},running:0,queued:0,pressure:"normal",freeMegabytes:20000,load:0,headroom:true,need:{admits:true,availableMegabytes:20000,floorMegabytes:2048,swapOutMegabytesPerSecond:null,warden:null,background:[]},wallMs:now(),worker:{state:"idle",concurrency:9,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}}} as never);};
 const command=(...args:string[])=>{const lines:string[]=[],result=runSchedulerDrainCommandV1(args,{root:folder,environment:{},write:line=>{lines.push(line);},path,machine:hub,now});return {lines,rows:result.result.rows};};
 return {path,clock,scheduler,poll,submit,serves,running,finish,command,close:()=>{stop.abort();scheduler.close();}};
}
const flags=["--reason","disk swap","--for","2h","--by","ueli"];

test("the case table and the independent model agree",()=>{
 const run=spawnSync(testPythonV1()!,["-I",join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🔣️.json")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 expect(JSON.parse(run.stdout)).toEqual(Object.fromEntries(table.map(item=>[item.id,item.jobs.map(({tied:_,klass:__,runs:___,...expected})=>expected)])));
});

for(const [at,item] of table.entries())test(`the scheduler: ${item.id}`,async()=>{
 const workers=[...new Set([...cases.workers,...item.lends.map(([origin])=>origin)])],hubFleet=fleet(`case-${at}.json`,workers);
 try{
  writeFileSync(hubFleet.path,JSON.stringify({version:1,rows:[...item.marks.map(([origin,set,end])=>row(origin,set,end)),...item.lends.map(([origin,set,end])=>row(`lend.${origin}`,set,end)),...item.held.map(klass=>row(`class.${klass}`,0,7200)),...item.opened.map(([origin,klass])=>row(`open.${klass}.${origin}`,0,7200))]}));
  for(const origin of workers)hubFleet.serves(origin);
  hubFleet.clock.seconds=item.atSeconds;
  for(const origin of workers)hubFleet.poll(origin);
  for(const job of item.jobs){
   const asked=hubFleet.submit(job);await asked.settled();hubFleet.scheduler.sweep();
   const label=`${job.tied??"free"} ${job.runs} ${job.klass??""} ${job.expect}`;
   if(job.expect==="assigned"){await until(()=>asked.worker()!==undefined,label);expect(job.to,label).toContain(asked.worker()!);hubFleet.poll(asked.worker()!);}
   else if(job.expect==="waits"){await Bun.sleep(10);expect([asked.last().stage,asked.worker()],label).toEqual(["QUEUED",undefined]);}
   else{
    await until(()=>asked.last().stage==="COMPLETED",label);
    expect(asked.last().outcome!.status.message,label).toContain(job.expect==="held"?"held back":"disk swap");
    expect(asked.worker(),label).toBeUndefined();
   }
  }
 }finally{hubFleet.close();}
},30_000);

test("lend needs a mark, lasts at most ten minutes, never outlives the mark, is renewed by another lend and ended by set and clear",()=>{
 const hubFleet=fleet("command.json"),{command}=hubFleet,origins=(...args:string[])=>command(...args).rows.map(item=>item.origin),lend=(span:string,origin:string="m14")=>command("lend",origin,`--for=${span}`,"--by","watcher","--language","en");
 try{
  expect(()=>lend("5m"),"no mark, nothing to lend").toThrow(/m14 is not drained.*m14 ist nicht gesperrt/su);
  command("set","m14",...flags);command("set","all","--only","typecheck",...flags);
  for(const span of ["0m","11m","1h"])expect(()=>lend(span),span).toThrow(/at most 10 minutes.*höchstens 10 Minuten/su);
  expect(()=>lend("5m","class.typecheck")).toThrow(/is not drained/u);
  for(const args of [["lend","all","--for=5m"],["lend","m14"],["lend","m14","--for=5m","--only","typecheck"],["lend","m14","--until","2027-01-01T00:00:00Z"]])expect(()=>command(...args),args.join(" ")).toThrow();
  expect(()=>runSchedulerDrainCommandV1(["lend","m14","--for=5m"],{root:folder,environment:{},write:()=>{},path:hubFleet.path,machine:()=>({originId:"m14"})})).toThrow(/hub only/u);
  const before=command("show").rows.find(item=>item.origin==="m14")!;
  const first=lend("5m");
  expect(first.lines[0]).toStartWith("m14 is lent open");
  expect(first.rows.find(item=>item.origin==="lend.m14")).toEqual({origin:"lend.m14",reason:"disk swap",setBy:"watcher",setAtMs:START,untilMs:START+300_000});
  expect(first.rows.find(item=>item.origin==="m14"),"the mark is untouched").toEqual(before);
  hubFleet.clock.seconds=200;
  expect(lend("10m").rows.filter(item=>item.origin==="lend.m14").map(item=>item.untilMs),"renewed").toEqual([START+800_000]);
  expect(command("show","--language","en").lines.some(line=>line.startsWith("m14 lent open for compile units and plain actions until"))).toBe(true);
  expect(command("show","--language","de").lines.some(line=>line.startsWith("m14 bis")&&line.includes("offen geliehen"))).toBe(true);
  expect(origins("set","m14",...flags),"a mark set again ends the lend").toEqual(["class.typecheck","m14"]);
  lend("5m");expect(origins("clear","m14")).toEqual(["class.typecheck"]);
  command("set","m14","--reason","short","--for","2m","--by","ueli");
  expect(lend("10m").rows.find(item=>item.origin==="lend.m14")!.untilMs,"not past the mark").toBe(START+320_000);
  expect(origins("clear","all")).toEqual(["class.typecheck"]);
 }finally{hubFleet.close();}
});

test("the file a lend writes holds the closed rows only, so a reader that does not know it keeps the machine shut",()=>{
 const hubFleet=fleet("older.json");
 try{
  hubFleet.command("set","m14",...flags);hubFleet.command("lend","m14","--for=5m","--by","watcher");
  const file=JSON.parse(readFileSync(hubFleet.path,"utf8")) as {rows:Record<string,unknown>[]};
  for(const item of file.rows)expect(Object.keys(item).sort()).toEqual(["origin","reason","setAtMs","setBy","untilMs"]);
  expect(file.rows.map(item=>item.origin)).toEqual(["m14","lend.m14"]);
  writeFileSync(hubFleet.path,JSON.stringify({version:1,rows:[{...file.rows[0],openUntilMs:START+300_000}]}));
  const read=drain.readSchedulerDrainsV1(hubFleet.path);
  expect([read.rows.length,read.problem===undefined],"a field on the row would damage the whole file and open every machine").toEqual([0,false]);
 }finally{hubFleet.close();}
});

test("without a renewal the mark holds again with its reason, also for a scheduler that starts anew",async()=>{
 const clock={seconds:0},first=fleet("restart.json",["m14"],clock);
 first.command("set","m14",...flags);first.command("lend","m14","--for=5m","--by","watcher");first.close();
 const second=fleet("restart.json",["m14"],clock);
 try{
  second.serves("m14");second.poll("m14");
  clock.seconds=299;
  const inside=second.submit({tied:"m14",runs:"unit"});await until(()=>inside.worker()==="m14","lent after the restart");
  const queued=second.submit({tied:"m14",runs:"unit"});await queued.settled();
  expect(queued.last().stage).toBe("QUEUED");
  clock.seconds=300;second.scheduler.sweep();
  await until(()=>queued.last().stage==="COMPLETED","the queued unit is told");
  expect(queued.last().outcome!.refusal).toMatchObject({predicate:"drained",worker:"m14"});
  expect(queued.last().outcome!.status.message).toContain(`drained at the hub until ${drain.schedulerDrainTimeV1(START+7200_000)}: disk swap`);
 }finally{second.close();}
});

test("a unit that runs when the lend ends is neither cancelled nor lost, it finishes there, and no new one comes",async()=>{
 const hubFleet=fleet("ending.json",["m14"]);
 try{
  hubFleet.serves("m14");hubFleet.poll("m14");hubFleet.command("set","m14",...flags);hubFleet.command("lend","m14","--for=5m","--by","watcher");
  const unit=hubFleet.submit({tied:"m14",runs:"unit"});await until(()=>unit.worker()==="m14","the unit runs while the machine is lent");
  hubFleet.clock.seconds=300;hubFleet.scheduler.sweep();hubFleet.poll("m14");
  expect(hubFleet.running("m14",unit.action),"nothing to abandon").toEqual([]);
  const tied=hubFleet.submit({tied:"m14",runs:"unit"}),free=hubFleet.submit({runs:"unit"});await tied.settled();await free.settled();hubFleet.scheduler.sweep();
  await until(()=>tied.last().stage==="COMPLETED","the tied newcomer is told");
  expect(tied.last().outcome!.refusal).toMatchObject({predicate:"drained",worker:"m14"});
  expect([unit.last().stage,free.last().stage,tied.worker(),free.worker()]).toEqual(["EXECUTING","QUEUED",undefined,undefined]);
  expect(hubFleet.finish("m14",unit.action),"its result is taken").toBe(true);
  await until(()=>unit.last().stage==="COMPLETED","the unit has ended");
  expect([unit.last().outcome!.status.code,unit.last().outcome!.actionResult===null]).toEqual([0,false]);
  await Bun.sleep(20);
  expect([free.last().stage,free.worker()],"a free place after the end brings nothing new").toEqual(["QUEUED",undefined]);
 }finally{hubFleet.close();}
});

test("the live table keeps the mark as the reason of a lent machine, says until when it is lent, and senders read it as open until then",()=>{
 const hubFleet=fleet("table.json",["m14"]),machine=()=>(hubFleet.scheduler.fleetLoad() as unknown as {machines:{worker:{state:string;why?:{code:string;en:string;de:string}};claim:{idle:boolean;claimable:boolean}}[]}).machines[0]!;
 const seen=()=>[machine().worker.state,machine().claim.claimable,hubFleet.scheduler.status().workers[0]!.draining,hubFleet.scheduler.idleFor("requester",64).candidates];
 try{
  hubFleet.serves("m14");hubFleet.poll("m14");hubFleet.command("set","m14",...flags);
  const shut=machine().worker.why!.en;
  expect(seen()).toEqual(["refusing",false,true,0]);
  hubFleet.command("lend","m14","--for=5m","--by","watcher");
  const lent=machine().worker.why!;
  requireRemoteExecutionShapeV1("WorkerWhy",lent,"closed");
  expect(lent.en).toBe(`${shut}; lent open for compile units and plain actions until ${drain.schedulerDrainTimeV1(START+300_000)}`);
  expect(lent.de).toContain("offen geliehen");
  expect(seen()).toEqual(["idle",true,false,1]);
  hubFleet.clock.seconds=300;
  expect([machine().worker.why!.en,...seen()]).toEqual([shut,"refusing",false,true,0]);
 }finally{hubFleet.close();}
});
