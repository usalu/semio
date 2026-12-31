/** 🎟️ Law: a pass lets the one remote operation that carries its token through the drain mark of the machine it names, once, while the mark stays for everybody else; it ends by itself, is used up when the job is handed over, survives no restart as unused once used, and a reader that does not know it keeps the machine shut.
 * A made-up fleet, clock and randomness; the marks and the ledger lie in a temporary folder.
 * @see ../🟦️.ts, ../../⌨️command/🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../../🗄️content/🟦️.ts";
import {remoteExecutionMatchPropertiesV1,type RemoteExecutionDigestV1,type RemoteExecutionPollAnswerV1} from "../../../../🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSnapshotV1} from "../../../🟦️.ts";
import {readSchedulerDrainsV1,schedulerDrainProblemV1,schedulerDrainReaderV1} from "../../🟦️.ts";
import {runSchedulerDrainCommandV1} from "../../⌨️command/🟦️.ts";
import {SCHEDULER_DRAIN_PASS_V1,schedulerDrainPassCarriedV1,schedulerDrainPassDigestV1,schedulerDrainPassFolderV1,schedulerDrainPassLedgerV1,schedulerDrainPassMarkV1,schedulerDrainPassTakenV1,schedulerDrainPassWorkerV1} from "../🟦️.ts";
import cases from "./🔣️.json";

type Step=Readonly<{do:string;origin?:string;seconds?:number;token?:string;minutes?:number;expect?:string;job?:string;pin?:string;kind?:string;by?:string;klass?:string}>;

const START=1_800_000_000_000,folder=mkdtempSync(join(tmpdir(),"drain-pass-"));
afterAll(()=>rmSync(folder,{recursive:true,force:true}));
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const blobs=new Map<string,Uint8Array>();
const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:sha(bytes),size:bytes.length};blobs.set(digest.hash,bytes);return digest;};
const content={has:async(_:string,hash:string)=>blobs.has(hash),missing:async(_:string,digests:readonly RemoteExecutionDigestV1[])=>digests.filter(digest=>!blobs.has(digest.hash)),read:async(_:string,digest:RemoteExecutionDigestV1)=>blobs.get(digest.hash),readActionResult:async()=>undefined,writeActionResult:async()=>{}} as unknown as RemoteExecutionContentV1;
const until=async(done:()=>boolean,step:string=""):Promise<void>=>{for(const end=Date.now()+20_000;!done();await Bun.sleep(5))if(Date.now()>end)throw Error(`not reached: ${step}`);};
const bytesOf=(name:string)=>Buffer.alloc(SCHEDULER_DRAIN_PASS_V1.tokenBytes,name.charCodeAt(0));
const tokenOf=(name:string)=>bytesOf(name).toString("hex");
let jobs=0;

/** 🎭️ A hub with a scheduler on a made-up clock that follows the mark file and the ledger `name`; `restart` replaces the scheduler. */
function fleet(name:string,workers:Readonly<Record<string,boolean>>=cases.workers,withLedger:boolean=true){
 const path=join(folder,name,"marks.json"),clock={seconds:0},events:string[]=[],out:string[]=[],took=new Map<string,string>(),ids=new Map<string,string>();
 const now=()=>START+clock.seconds*1000;
 let scheduler:RemoteExecutionSchedulerV1,stop=new AbortController();
 const serves=(origin:string,headroom:boolean=true)=>{scheduler.acceptLoad({version:1,origin,platform:{key:"k",os:"linux",arch:"x64",toolchain:null,target:null},capacity:{cores:8,memoryMegabytes:32768},running:0,queued:0,pressure:"normal",freeMegabytes:headroom?20000:100,load:0,headroom,need:{admits:headroom,availableMegabytes:headroom?20000:100,floorMegabytes:2048,swapOutMegabytesPerSecond:null,warden:null,background:[]},wallMs:now(),worker:{state:"idle",concurrency:2,running:0,sandbox:"isolated-root",confinement:"none",network:"unenforced"},offloadedIn:0,offloadedOut:0,refused:0,counters:{}} as never);};
 const register=(origin:string,process:string=origin,startedMs:number=START)=>{const base=[{name:"semio-pin",value:origin},{name:"semio-operation",value:"graph"},{name:"semio-operation",value:"test"}],id=scheduler.register({version:1,name:process,origin,startedMs,properties:workers[origin]?schedulerDrainPassWorkerV1(base):base,concurrency:2,sandbox:"isolated-root",confinement:"none",network:"unenforced"} as never).id;ids.set(process,id);return id;};
 const start=()=>{
  stop=new AbortController();
  scheduler=new RemoteExecutionSchedulerV1({content,now,drains:schedulerDrainReaderV1({path,say:()=>{},everyMs:0}),...withLedger?{passes:schedulerDrainPassLedgerV1(path)}:{},onEvent:event=>{events.push(`${event.stage} ${event.detail}`);},unmatchedSeconds:30,lingerSeconds:0.01,leaseSeconds:100_000,maximumAttempts:3,defaultActionSeconds:100_000,maximumActionSeconds:100_000,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:100_000,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0});
  for(const origin of Object.keys(workers)){register(origin);serves(origin);}
 };
 const close=()=>{stop.abort();scheduler.close();};
 const restart=()=>{close();start();};
 const poll=(process:string)=>{void scheduler.poll(ids.get(process)!,60_000,stop.signal).then((answer:RemoteExecutionPollAnswerV1)=>{if(answer.task!==null)took.set(answer.task.action.hash,process);});};
 const submit=(job:Readonly<{pin?:string;token?:string;kind?:string;by?:string;offload?:boolean}>)=>{
  const {pin="m17",token,kind="operation",by=cases.hub,offload=true}=job,command=put(encodeProtobufV1(REAPI_V1.command,{arguments:["t",String(jobs++)]}));
  const properties=[{name:"semio-origin",value:by},{name:"semio-pin",value:pin},...offload?[{name:"semio-offload",value:"if-idle"}]:[],...kind==="operation"?[{name:"semio-operation",value:"graph"}]:kind==="test"?[{name:"semio-operation",value:"test"}]:kind==="checkout"?[{name:"semio-need-class",value:"test-file"}]:[],...token===undefined?[]:[{name:SCHEDULER_DRAIN_PASS_V1.property,value:tokenOf(token)}]];
  const action=put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},input_root_digest:{hash:sha(new Uint8Array()),size_bytes:0},do_not_cache:true,platform:{properties}}));
  const rows:RemoteExecutionSnapshotV1[]=[];
  void(async()=>{for await(const snapshot of scheduler.execute({instance:"main",action,skipCacheLookup:false,submittedBy:by},stop.signal))rows.push(snapshot);})();
  return {rows,settled:()=>until(()=>rows.length>0&&rows.at(-1)!.stage!=="CACHE_CHECK"),last:()=>rows.at(-1)!,worker:()=>took.get(action.hash),id:()=>rows.at(-1)!.name.replace("operations/","")};
 };
 const command=(args:readonly string[],random?:()=>Uint8Array,originId:string=cases.hub)=>{out.length=0;return runSchedulerDrainCommandV1(args,{root:folder,environment:{},write:line=>{out.push(line);},path,machine:()=>({originId}),now,...random===undefined?{}:{random}});};
 const mark=(origin:string,seconds:number=3600)=>command(["set",origin,"--reason","disk swap","--until",new Date(now()+seconds*1000).toISOString(),"--by","ueli"]);
 const give=(origin:string,token:string,minutes:number=5)=>command(["pass",origin,`--for=${minutes}m`,"--reason=one job","--by=exec","--language=en"],()=>bytesOf(token));
 start();
 return {path,clock,events,out,ids,register,poll,submit,serves,command,mark,give,restart,close,scheduler:()=>scheduler};
}
type Fleet=ReturnType<typeof fleet>;

/** 🚶️ One case: what every pass request and every job got. */
async function walk(hub:Fleet,steps:readonly Step[],label:string):Promise<string[]>{
 const found:string[]=[],named=new Map<string,ReturnType<Fleet["submit"]>>();
 for(const step of steps){
  if(step.do==="at")hub.clock.seconds=step.seconds!;
  else if(step.do==="mark")hub.mark(step.origin!,step.seconds!);
  else if(step.do==="clear")hub.command(["clear",step.origin!]);
  else if(step.do==="hold")hub.command(["set","all","--only",step.klass!,"--reason=r","--for=1h"]);
  else if(step.do==="open")hub.command(["open",step.origin!,"--only",step.klass!,"--reason=r","--for=1h"]);
  else if(step.do==="restart")hub.restart();
  else if(step.do==="done"){
   const job=named.get(step.job!)!;
   expect(hub.scheduler().report(hub.ids.get(job.worker()!)!,`${job.id()}.1`,{version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")}),label).toBe(true);
   await until(()=>job.last().stage==="COMPLETED",label);
  }else if(step.do==="pass"){
   try{hub.give(step.origin!,step.token!,step.minutes!);found.push("issued");}
   catch(error){const text=(error as Error).message;found.push(text.includes("at most")?"span":text.includes("is not drained")?"loose":text.includes("does not read")?"unread":text);}
  }else{
   for(const process of hub.ids.keys())hub.poll(process);
   const job=hub.submit(step);named.set(step.job!,job);await job.settled();hub.scheduler().sweep();
   if(job.last().stage==="COMPLETED"){found.push(job.last().outcome!.status.message.includes("held back")?"held":job.last().outcome!.refusal?.predicate??job.last().outcome!.status.message);}
   else{await until(()=>job.worker()!==undefined,`${label}: ${step.job}`);expect(job.worker(),`${label}: ${step.job}`).toBe(step.pin);found.push("assigned");}
  }
 }
 return found;
}

const stated=(steps:readonly Step[])=>steps.filter(step=>step.do==="pass"||step.do==="ask").map(step=>step.expect!);

test("the case table and the independent model agree",()=>{
 const run=spawnSync(testPythonV1()!,["-I",join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🔣️.json")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 expect(JSON.parse(run.stdout)).toEqual({mark:cases.vector.mark,cases:Object.fromEntries(cases.cases.map(row=>[row.id,stated(row.steps as Step[])]))});
});

test("the name of a row is the one of the vector",()=>{
 expect(schedulerDrainPassDigestV1(cases.vector.token)).toBe(cases.vector.digest);
 expect(schedulerDrainPassMarkV1(cases.vector.origin,cases.vector.digest)).toBe(cases.vector.mark);
});

test("the scheduler gives every job of the case table the stated outcome",async()=>{
 for(const row of cases.cases){
  const hub=fleet(row.id);
  try{expect(await walk(hub,row.steps as Step[],row.id),row.id).toEqual(stated(row.steps as Step[]));}
  finally{hub.close();}
 }
},120_000);

test("the token is in no log, record, table or file, and the use is logged with job, machine and reason",async()=>{
 const hub=fleet("secret");
 try{
  hub.mark("m17");hub.give("m17","a");
  const printed=[...hub.out];
  expect(printed.at(-1)).toBe(tokenOf("a"));
  expect(printed.slice(0,-1).join("\n")).not.toContain(tokenOf("a"));
  hub.poll("m17");
  const job=hub.submit({token:"a"});await job.settled();await until(()=>job.worker()==="m17");
  const ledger=schedulerDrainPassFolderV1(hub.path);
  const kept=JSON.stringify([hub.events,hub.scheduler().journal(),hub.scheduler().status(),hub.scheduler().fleetLoad(),job.rows,readFileSync(hub.path,"utf8"),readdirSync(ledger).map(name=>readFileSync(join(ledger,name),"utf8"))]);
  expect(kept).not.toContain(tokenOf("a"));
  const line=hub.events.filter(event=>event.startsWith("passed "));
  expect(line).toHaveLength(1);
  expect(line[0]).toContain(`${job.id()} goes to m17`);expect(line[0]).toContain("one job");expect(line[0]).toContain("Sperrmarke");
  hub.command(["show","--language=en"]);
  expect(hub.out.find(text=>text.startsWith("one-job pass for m17"))).toEndWith("(used)");
 }finally{hub.close();}
});

test("a reader that does not know passes reads every mark as before and keeps the machine shut",async()=>{
 const hub=fleet("older");
 try{
  hub.mark("m17");hub.mark("m18");hub.give("m17","a");
  const file=JSON.parse(readFileSync(hub.path,"utf8")) as {rows:Record<string,unknown>[]};
  expect(schedulerDrainProblemV1(file)).toBeUndefined();
  expect(file.rows.map(row=>Object.keys(row).sort())).toEqual(Array(3).fill(["origin","reason","setAtMs","setBy","untilMs"]));
  expect(readSchedulerDrainsV1(hub.path).rows.map(row=>row.origin)).toEqual(["m17","m18",schedulerDrainPassMarkV1("m17",schedulerDrainPassDigestV1(tokenOf("a")))]);
 }finally{hub.close();}
 const older=fleet("older",cases.workers,false);
 try{
  older.poll("m17");
  const job=older.submit({token:"a"});await job.settled();
  expect(job.last().outcome!.refusal).toMatchObject({predicate:"drained",worker:"m17"});
 }finally{older.close();}
});

test("a worker without room is refused as before and the pass stays unused",async()=>{
 const hub=fleet("room");
 try{
  hub.mark("m17");hub.give("m17","a");hub.serves("m17",false);hub.poll("m17");
  const full=hub.submit({token:"a"});await full.settled();
  expect([full.last().stage,full.worker()]).toEqual(["COMPLETED",undefined]);
  hub.serves("m17");hub.poll("m17");
  const job=hub.submit({token:"a"});await job.settled();await until(()=>job.worker()==="m17");
 }finally{hub.close();}
});

test("two queued jobs with one token: one is handed over, and a failed one gets no second try",async()=>{
 const hub=fleet("twice");
 try{
  hub.mark("m17");hub.give("m17","a");
  const first=hub.submit({token:"a",offload:false}),second=hub.submit({token:"a",offload:false});
  await first.settled();await second.settled();
  hub.poll("m17");await until(()=>first.worker()!==undefined||second.worker()!==undefined);
  hub.poll("m17");await Bun.sleep(20);
  expect([first,second].filter(job=>job.worker()!==undefined)).toHaveLength(1);
  const taken=first.worker()===undefined?second:first;
  hub.scheduler().report(hub.ids.get("m17")!,`${taken.id()}.1`,{version:1,outcome:"failed",status:{code:14,message:"lost"},actionResult:null});
  hub.poll("m17");hub.scheduler().sweep();
  await until(()=>first.last().stage==="COMPLETED"&&second.last().stage==="COMPLETED");
  expect(taken.last().outcome!.refusal).toMatchObject({predicate:"drained"});
  expect(hub.events.filter(event=>event.startsWith("passed "))).toHaveLength(1);
 }finally{hub.close();}
});

test("a pass that ends while its job waits ends the job",async()=>{
 const hub=fleet("waits");
 try{
  hub.mark("m17");hub.give("m17","a",1);
  const job=hub.submit({token:"a",offload:false});await job.settled();
  expect(job.last().stage).toBe("QUEUED");
  hub.clock.seconds=60;hub.scheduler().sweep();hub.poll("m17");
  await until(()=>job.last().stage==="COMPLETED");
  expect([job.last().outcome!.refusal!.predicate,job.worker()]).toEqual(["drained",undefined]);
 }finally{hub.close();}
});

test("a worker that leaves by itself stays shut",async()=>{
 const hub=fleet("leaving",{m17:true});
 try{
  hub.poll("m17");
  const running=hub.submit({});await running.settled();await until(()=>running.worker()==="m17");
  hub.register("m17","m17-second",START+1);
  hub.mark("m17");hub.give("m17","a");
  hub.poll("m17");
  const job=hub.submit({token:"a",offload:false});await job.settled();await Bun.sleep(20);
  expect(job.worker()).toBeUndefined();
  hub.poll("m17-second");await until(()=>job.worker()==="m17-second");
 }finally{hub.close();}
});

test("the command gives a pass on the hub only, and only while a living scheduler reads it",()=>{
 const hub=fleet("command");
 try{
  hub.mark("m17");
  expect(()=>hub.command(["pass","m17","--for=5m","--reason=r"],undefined,"m17")).toThrow(/hub only/u);
  for(const args of [["pass","m17","--for=5m"],["pass","m17","--reason=r"],["pass","--for=5m","--reason=r"],["pass","m17","--until=2030-01-01T00:00:00Z","--reason=r"]])expect(()=>hub.command(args),args.join(" ")).toThrow(/drain pass <origin>/u);
  schedulerDrainPassLedgerV1(hub.path,2**30).reading(["m17"]);
  expect(()=>hub.give("m17","a")).toThrow(/does not read/u);
  expect(readSchedulerDrainsV1(hub.path).rows.map(row=>row.origin)).toEqual(["m17"]);
 }finally{hub.close();}
});

test("the token travels only with a request tied to a machine and is never matched against workers",()=>{
 const platform=[{name:"semio-pin",value:"m17"}],environment={[SCHEDULER_DRAIN_PASS_V1.environment]:cases.vector.token};
 const carried=schedulerDrainPassCarriedV1(platform,environment,"m17");
 expect(carried.map(row=>row.name)).toEqual([SCHEDULER_DRAIN_PASS_V1.property,"semio-pin"]);
 expect(remoteExecutionMatchPropertiesV1(carried)).toEqual(platform);
 expect(schedulerDrainPassCarriedV1(platform,environment,undefined)).toBe(platform);
 expect(schedulerDrainPassCarriedV1(platform,{[SCHEDULER_DRAIN_PASS_V1.environment]:"no"},"m17")).toBe(platform);
 expect(schedulerDrainPassTakenV1(carried)).toEqual({platform,digest:cases.vector.digest});
 expect(schedulerDrainPassTakenV1([...platform,{name:SCHEDULER_DRAIN_PASS_V1.property,value:"no"}])).toEqual({platform});
});

test("a pass lets its one remote operation into a machine whose mark is lent open, and the lend goes on",async()=>{
 const hub=fleet("lent");
 try{
  hub.mark("m17");hub.command(["lend","m17","--for=5m","--by","watcher"]);
  const lends=()=>readSchedulerDrainsV1(hub.path).rows.filter(row=>row.origin==="lend.m17"),before=lends();
  expect(before).toHaveLength(1);
  hub.poll("m17");
  const refused=hub.submit({});await refused.settled();hub.scheduler().sweep();
  await until(()=>refused.last().stage==="COMPLETED","an operation without a pass is told of the mark");
  expect(refused.last().outcome!.refusal?.predicate).toBe("drained");
  hub.give("m17","a");
  const passed=hub.submit({token:"a"});await until(()=>passed.worker()==="m17","the operation with the pass runs there");
  hub.poll("m17");
  const again=hub.submit({token:"a"});await again.settled();hub.scheduler().sweep();
  await until(()=>again.last().stage==="COMPLETED","the pass is used up");
  expect(again.last().outcome!.refusal?.predicate).toBe("drained");
  expect(lends()).toEqual(before);
  const unit=hub.submit({kind:"unit"});await until(()=>unit.worker()==="m17","the lend still lets a unit in");
 }finally{hub.close();}
},30_000);
