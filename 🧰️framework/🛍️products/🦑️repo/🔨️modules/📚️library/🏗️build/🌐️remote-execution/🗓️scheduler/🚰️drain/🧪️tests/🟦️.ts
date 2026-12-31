/** 🚰️ Law: a worker an operator drains at the hub gets nothing new while what it runs finishes; work tied to it is told so at once with the end and the reason, free work goes elsewhere or waits, and a missing, damaged or past mark drains nothing.
 * A made-up fleet and clock; the marks lie in a temporary folder.
 * @see ../🟦️.ts, ../⌨️command/🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {requireRemoteExecutionShapeV1,type RemoteExecutionDigestV1,type RemoteExecutionPollAnswerV1} from "../../../🟦️.ts";
import {offloadRefusalOfStatusV1,schedulingRefusalDetailV1} from "../../../🚀️offload/🩺️failure/🟦️.ts";
import {remoteDeclineOfV1} from "../../../🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts";
import {placementRegistrationsV1} from "../../../🚀️offload/🛰️remote-operation/🎯️placement/🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSnapshotV1} from "../../🟦️.ts";
import {schedulerDrainReaderV1,schedulerDrainTimeV1,schedulerOpeningOfMarkV1} from "../🟦️.ts";
import {runSchedulerDrainCommandV1} from "../⌨️command/🟦️.ts";
import cases from "./🔣️.json";

const START=1_800_000_000_000,folder=mkdtempSync(join(tmpdir(),"drain-"));
afterAll(()=>rmSync(folder,{recursive:true,force:true}));
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const blobs=new Map<string,Uint8Array>();
const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:sha(bytes),size:bytes.length};blobs.set(digest.hash,bytes);return digest;};
const content={has:async(_:string,hash:string)=>blobs.has(hash),missing:async(_:string,digests:readonly RemoteExecutionDigestV1[])=>digests.filter(digest=>!blobs.has(digest.hash)),read:async(_:string,digest:RemoteExecutionDigestV1)=>blobs.get(digest.hash),readActionResult:async()=>undefined,writeActionResult:async()=>{}} as unknown as RemoteExecutionContentV1;
const hub=()=>({originId:"g1-server"});
const until=async(done:()=>boolean,step:string=""):Promise<void>=>{for(const end=Date.now()+20_000;!done();await Bun.sleep(5))if(Date.now()>end)throw Error(`not reached: ${step}`);};
let jobs=0;

/** 🎭️ A hub with a scheduler on a made-up clock that follows the mark file `name`. */
function fleet(name:string,workers:readonly string[]=cases.workers){
 const path=join(folder,name),clock={seconds:0},said:string[]=[],events:string[]=[];
 const now=()=>START+clock.seconds*1000,read=schedulerDrainReaderV1({path,say:line=>{said.push(line);},everyMs:0});
 const scheduler=new RemoteExecutionSchedulerV1({content,now,drains:read,onEvent:event=>{events.push(`${event.stage} ${event.detail}`);},unmatchedSeconds:30,lingerSeconds:0.01,leaseSeconds:100_000,maximumAttempts:3,defaultActionSeconds:100_000,maximumActionSeconds:100_000,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:100_000,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0});
 const register=(origin:string,process:string=origin,startedMs:number=START)=>scheduler.register({version:1,name:process,origin,startedMs,properties:[{name:"semio-pin",value:origin},...["test","typecheck","cargo","run","process-matrix","graph"].map(value=>({name:"semio-operation",value}))],concurrency:1,sandbox:"isolated-root",confinement:"none",network:"unenforced"} as never).id;
 const ids=new Map(workers.map(origin=>[origin,register(origin)])),stop=new AbortController();
 const took=new Map<string,string>();
 const poll=(origin:string,id:string=ids.get(origin)!)=>{void scheduler.poll(id,60_000,stop.signal).then((answer:RemoteExecutionPollAnswerV1)=>{if(answer.task!==null)took.set(answer.task.action.hash,origin);});};
 const submit=(tied?:string,klass?:string,kind?:string)=>{
  const command=put(encodeProtobufV1(REAPI_V1.command,{arguments:["t",String(jobs++)]}));
  const action=put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},input_root_digest:{hash:sha(new Uint8Array()),size_bytes:0},do_not_cache:true,platform:{properties:[{name:"semio-origin",value:"requester"},...tied===undefined?[]:[{name:"semio-pin",value:tied}],...klass===undefined?[]:[{name:"semio-need-class",value:klass}],...kind===undefined?[]:[{name:"semio-operation",value:kind}]]}}));
  const rows:RemoteExecutionSnapshotV1[]=[];
  void(async()=>{for await(const snapshot of scheduler.execute({instance:"main",action,skipCacheLookup:false},stop.signal))rows.push(snapshot);})();
  return {action,rows,settled:()=>until(()=>rows.length>0&&rows.at(-1)!.stage!=="CACHE_CHECK"),last:()=>rows.at(-1)!,worker:()=>took.get(action.hash)};
 };
 const set=(origin:string,seconds:number,reason:string="disk swap")=>runSchedulerDrainCommandV1(["set",origin,"--reason",reason,"--until",new Date(now()+seconds*1000).toISOString(),"--by","ueli"],{root:folder,environment:{},write:()=>{},path,machine:hub,now});
 const clear=(target:string)=>runSchedulerDrainCommandV1(["clear",target],{root:folder,environment:{},write:()=>{},path,machine:hub,now});
 const serves=(origin:string)=>{scheduler.acceptLoad({version:1,origin,platform:{key:"k",os:"linux",arch:"x64",toolchain:null,target:null},capacity:{cores:8,memoryMegabytes:32768},running:0,queued:0,pressure:"normal",freeMegabytes:20000,load:0,headroom:true,need:{admits:true,availableMegabytes:20000,floorMegabytes:2048,swapOutMegabytesPerSecond:null,warden:null,background:[]},wallMs:now(),worker:{state:"idle",concurrency:1,running:0,sandbox:null,confinement:null,network:null},counters:{}} as never);};
 return {path,clock,now,said,events,scheduler,ids,register,poll,submit,set,clear,serves,close:()=>{stop.abort();scheduler.close();}};
}

test("the case table and the independent model agree",()=>{
 const run=spawnSync(testPythonV1()!,["-I",join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🔣️.json")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 expect(JSON.parse(run.stdout)).toEqual({jobs:Object.fromEntries(cases.cases.map(row=>[row.id,row.jobs.map(({tied:_,klass:__,kind:___,...expected}:Record<string,unknown>)=>expected)])),names:Object.fromEntries(cases.names.cases.map(({id,name:_,unreadable:__,...expected}:Record<string,unknown>)=>[id,expected]))});
});

test("the scheduler gives every job of the case table the stated outcome",async()=>{
 for(const [at,row] of cases.cases.entries()){
  const hubFleet=fleet(`case-${at}.json`);
  try{
   if(row.marks==="damaged")writeFileSync(hubFleet.path,"{\"version\":1,\"rows\":[");
   else if(row.marks!==null)writeFileSync(hubFleet.path,JSON.stringify({version:1,rows:(row.marks as [string,number,number][]).map(([origin,set,end])=>({origin,reason:"disk swap",setBy:"ueli",setAtMs:START+set*1000,untilMs:START+end*1000})).concat([...((row as {held?:string[]}).held??[]).map(klass=>[`class.${klass}`,3600] as const),...((row as unknown as {opened?:[string,string,number?][]}).opened??[]).map(([origin,klass,end])=>[`open.${klass}.${origin}`,end??3600] as const)].map(([origin,end])=>({origin,reason:"disk swap",setBy:"ueli",setAtMs:START,untilMs:START+end*1000})))}));
   if("held" in row)for(const origin of cases.workers)hubFleet.serves(origin);
   hubFleet.clock.seconds=row.atSeconds;
   for(const origin of cases.workers)hubFleet.poll(origin);
   for(const job of row.jobs as {tied?:string;klass?:string;kind?:string;expect:string;to?:string[];earliestSeconds?:number}[]){
    const asked=hubFleet.submit(job.tied,job.klass,job.kind);await asked.settled();hubFleet.scheduler.sweep();
    const label=`${row.id}: ${job.tied??"free"} ${job.expect}`;
    if(job.expect==="assigned"){await until(()=>asked.worker()!==undefined);expect(job.to,label).toContain(asked.worker()!);}
    else if(job.expect==="held"){
     await until(()=>asked.last().stage==="COMPLETED");
     expect(asked.last().outcome!.refusal,label).toMatchObject({stage:"excluded",predicate:"drained",momentary:false});expect(asked.last().outcome!.status.message,label).toMatch(/ is held back (?:from all workers )?at the hub until /u);
    }else if(job.expect==="drained"){
     await until(()=>asked.last().stage==="COMPLETED");
     expect(asked.last().outcome!.refusal,label).toMatchObject({stage:"excluded",predicate:"drained",momentary:false,worker:job.tied});
     expect(asked.last().outcome!.status.message,label).toContain("disk swap");
    }else{
     expect(asked.last().stage,label).toBe("QUEUED");expect(asked.worker(),label).toBeUndefined();
     if(job.earliestSeconds!==undefined){await until(()=>asked.last().refusals!==undefined);const earliest=schedulerDrainTimeV1(START+job.earliestSeconds*1000);for(const refusal of asked.last().refusals!){expect(refusal,label).toMatchObject({predicate:"drained",momentary:true});expect(refusal.said,label).toContain(earliest);}expect(asked.last().refusals,label).toHaveLength(cases.workers.length);}
    }
   }
  }finally{hubFleet.close();}
 }
},60_000);

test("a running step finishes, the mark costs no strike, and taking it back lets waiting work start",async()=>{
 const hubFleet=fleet("running.json",["m14"]);
 try{
  hubFleet.poll("m14");
  const running=hubFleet.submit();await until(()=>running.worker()==="m14");
  hubFleet.set("m14",3600);
  const tied=hubFleet.submit("m14"),free=hubFleet.submit();await free.settled();await until(()=>tied.rows.at(-1)?.stage==="COMPLETED");
  hubFleet.scheduler.sweep();
  expect(running.last().stage).toBe("EXECUTING");
  expect(hubFleet.scheduler.report(hubFleet.ids.get("m14")!,`${running.last().name.replace("operations/","")}.1`,{version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")})).toBe(true);
  await until(()=>running.last().stage==="COMPLETED");
  expect(running.last().outcome!.status.code).toBe(0);
  hubFleet.poll("m14");await Bun.sleep(20);
  expect(free.last().stage).toBe("QUEUED");
  const status=hubFleet.scheduler.status();
  expect(status.workers.map(row=>[row.origin,row.draining,row.refused,row.headroom])).toEqual([["m14",true,0,false]]);
  hubFleet.clear("m14");hubFleet.scheduler.sweep();
  await until(()=>free.worker()==="m14");
  expect(free.last().refusals??[]).toEqual([]);
 }finally{hubFleet.close();}
});

test("work queued before the mark and tied to the worker is told at the next beat",async()=>{
 const hubFleet=fleet("queued.json",["m14"]);
 try{
  const tied=hubFleet.submit("m14");await tied.settled();
  expect(tied.last().stage).toBe("QUEUED");
  hubFleet.set("m14",3600,"new disk");hubFleet.scheduler.sweep();
  await until(()=>tied.last().stage==="COMPLETED");
  expect(tied.last().outcome!.refusal!.said).toContain(`drained at the hub until ${schedulerDrainTimeV1(START+3600_000)}: new disk`);
  expect(tied.last().outcome!.refusal!.said).toContain("am Hub bis");
 }finally{hubFleet.close();}
});

test("a worker that registers anew or restarts stays drained and is never dropped for it",async()=>{
 const hubFleet=fleet("anew.json",["m14"]);
 try{
  hubFleet.set("m14",3600);
  expect(hubFleet.register("m14")).toBe(hubFleet.ids.get("m14")!);
  const successor=hubFleet.register("m14","m14-second",START+1);
  hubFleet.scheduler.sweep();hubFleet.scheduler.sweep();
  hubFleet.poll("m14",successor);
  const free=hubFleet.submit();await free.settled();await Bun.sleep(20);
  expect(free.last().stage).toBe("QUEUED");
  expect(hubFleet.scheduler.status().workers.map(row=>[row.name,row.draining])).toEqual([["m14-second",true]]);
  hubFleet.clock.seconds=3601;hubFleet.scheduler.sweep();
  await until(()=>free.worker()==="m14");
 }finally{hubFleet.close();}
});

test("the fleet table names the mark with a code every reader knows",()=>{
 const hubFleet=fleet("table.json",["m14"]);
 try{
  hubFleet.set("m14",3600);
  hubFleet.scheduler.acceptLoad({version:1,origin:"m14",platform:{key:"k",os:"linux",arch:"x64",toolchain:null,target:null},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:8000,load:0,headroom:true,wallMs:START,worker:{state:"idle",concurrency:1,running:0,sandbox:null,confinement:null,network:null},counters:{}} as never);
  const table=hubFleet.scheduler.fleetLoad() as {machines:{worker:{state:string;why?:{code:string;en:string;de:string}}}[]};
  const why=table.machines[0]!.worker.why!;
  requireRemoteExecutionShapeV1("WorkerWhy",why,"closed");
  expect([table.machines[0]!.worker.state,why.code]).toEqual(["refusing","cooling-down"]);
  expect(why.en).toBe(`drained at the hub until ${schedulerDrainTimeV1(START+3600_000)}: disk swap`);
  expect(why.de).toContain("gesperrt: disk swap");
 }finally{hubFleet.close();}
});

test("a damaged file drains nothing and is said once until it is good again",()=>{
 const path=join(folder,"damaged.json"),said:string[]=[],read=schedulerDrainReaderV1({path,say:line=>{said.push(line);},everyMs:3000});
 const write=(text:string,stamp:number)=>{writeFileSync(path,text);utimesSync(path,stamp,stamp);};
 expect(read(START).size).toBe(0);
 write("nonsense",1000);
 expect([read(START+3000).size,read(START+6000).size]).toEqual([0,0]);
 write("still nonsense",2000);read(START+9000);
 expect(said).toHaveLength(1);
 expect(said[0]).toContain("damaged");expect(said[0]).toContain("beschädigt");
 const good=JSON.stringify({version:1,rows:[{origin:"m14",reason:"r",setBy:"u",setAtMs:START,untilMs:START+60_000}]});
 write(good,3000);
 expect(read(START+10_000).size).toBe(0);
 expect([...read(START+12_000).keys()]).toEqual(["m14"]);
 write("bad again",4000);read(START+15_000);
 expect(said).toHaveLength(2);
});

test("the command sets, shows and takes back on the hub only, with a bounded end",()=>{
 const path=join(folder,"command.json"),out:string[]=[],context={root:folder,environment:{},write:(line:string)=>{out.push(line);},path,machine:hub,now:()=>START};
 runSchedulerDrainCommandV1(["set","m14","--reason","disk swap","--for","2h","--by","ueli","--language","en"],context);
 runSchedulerDrainCommandV1(["set","m18","--reason=reboot","--for=30m","--by=ueli"],context);
 expect(JSON.parse(readFileSync(path,"utf8")).rows.map((row:{origin:string;untilMs:number})=>[row.origin,row.untilMs-START])).toEqual([["m14",7_200_000],["m18",1_800_000]]);
 out.length=0;runSchedulerDrainCommandV1(["show","--language","de"],context);
 expect(out).toHaveLength(2);expect(out[0]).toContain("m14 bis");
 expect(runSchedulerDrainCommandV1(["clear","m14"],context).result.rows.map(row=>row.origin)).toEqual(["m18"]);
 expect(runSchedulerDrainCommandV1(["clear","all"],context).result.rows).toEqual([]);
 for(const args of [["set","m14","--reason","x"],["set","m14","--for","1h"],["set","m14","--reason","x","--for","8d"],["set","m14","--reason","x","--until","2000-01-01T00:00:00Z"],["set","m14","--reason","a\"b","--for","1h"],["set","m 14","--reason","x","--for","1h"],["drop","m14"]])expect(()=>runSchedulerDrainCommandV1(args,context),args.join(" ")).toThrow();
 for(const args of [["set","m14","--reason","x","--for","1h"],["clear","all"]])expect(()=>runSchedulerDrainCommandV1(args,{...context,machine:()=>({originId:"m14"})}),args[0]).toThrow(/hub only/u);
});

test("a mark for a name nobody knows is refused with the near names; a list that cannot be read is said",()=>{
 const storeRoot=join(folder,"store");
 for(const origin of cases.names.known)mkdirSync(join(storeRoot,"v1","origins",origin),{recursive:true});
 for(const [at,row] of (cases.names.cases as {id:string;name:string;expect:string;near?:string[];unreadable?:boolean}[]).entries()){
  const path=join(folder,`names-${at}`,"marks.json"),out:string[]=[];
  const context={root:folder,environment:{},write:(line:string)=>{out.push(line);},path,now:()=>START,machine:()=>({originId:"g1-server",storeRoot:row.unreadable===true?join(folder,"no-store"):storeRoot})};
  const set=()=>runSchedulerDrainCommandV1(["set",row.name,"--reason","r","--for","1h","--language","en"],context);
  if(row.expect==="refused"){
   expect(set,row.id).toThrow(`Known and near: ${row.near!.join(", ")}`);
   expect(runSchedulerDrainCommandV1(["show"],context).result.rows,row.id).toEqual([]);
  }else{
   expect(set().result.rows.map(mark=>mark.origin),row.id).toEqual([row.name]);
   expect(out.some(line=>line.includes("could not be checked")),row.id).toBe(row.expect==="unchecked");
  }
  expect(()=>runSchedulerDrainCommandV1(["clear","anything-at-all"],context),row.id).not.toThrow();
 }
});

test("set says how many steps run there now, from the scheduler's journal, and nothing when it knows of none",()=>{
 const at=join(folder,"running-steps"),path=join(at,"marks.json"),out:string[]=[];mkdirSync(at,{recursive:true});
 const row=(id:string,stage:string,origin:string)=>({id,stage,action:{hash:id,size:1},worker:{name:origin,origin}});
 writeFileSync(join(at,"build-scheduler.operations.json"),JSON.stringify({version:1,savedAtMs:START,operations:[row("a","EXECUTING","m14"),row("b","EXECUTING","m14"),row("c","QUEUED","m14"),row("d","EXECUTING","m18")]}));
 const context={root:folder,environment:{},write:(line:string)=>{out.push(line);},path,now:()=>START,machine:hub};
 runSchedulerDrainCommandV1(["set","m14","--reason","r","--for","1h","--language","en"],context);
 expect(out).toContain("m14 has 2 step(s) running now; they finish.");
 out.length=0;runSchedulerDrainCommandV1(["set","m20","--reason","r","--for","1h","--language","en"],context);
 expect(out.some(line=>line.includes("running now"))).toBe(false);
});

test("an older reader takes the new predicate as no stated reason; a current one is told it does not pass",()=>{
 const refusal={stage:"excluded" as const,predicate:"drained",momentary:false,worker:"m14",said:"drained at the hub until then: x"};
 const read=offloadRefusalOfStatusV1({details:[schedulingRefusalDetailV1(refusal)]});
 expect(read).toEqual(refusal);
 expect(remoteDeclineOfV1(read,"m14","text")).toMatchObject({kind:"permanent",predicate:"drained",message:refusal.said});
 expect(offloadRefusalOfStatusV1({details:[schedulingRefusalDetailV1({...refusal,predicate:"a-later-one"})]})).toBeUndefined();
 expect(remoteDeclineOfV1(undefined,"m14","text").kind).toBe("momentary");
});

test("a named worker whose only registration is draining stays named, a replaced process does not count beside its successor",()=>{
 const properties=(os:string)=>[{name:"OSFamily",value:os},{name:"Arch",value:"amd64"}];
 expect(placementRegistrationsV1("m14",[{origin:"m14",properties:properties("linux"),draining:true}])).toEqual({state:"observed",registrations:[{os:["linux"],arch:["amd64"]}]});
 expect(placementRegistrationsV1("m14",[{origin:"m14",properties:properties("old"),draining:true},{origin:"m14",properties:properties("linux"),draining:false}])).toEqual({state:"observed",registrations:[{os:["linux"],arch:["amd64"]}]});
});

test("a class held back at the hub is told so at once, free or tied, while other work runs and what runs already finishes",async()=>{
 const hubFleet=fleet("held.json",["m14","m18"]),context={root:folder,environment:{},write:()=>{},path:hubFleet.path,machine:hub,now:hubFleet.now};
 try{
  hubFleet.serves("m14");hubFleet.poll("m14");
  const running=hubFleet.submit(undefined,"test-file");await until(()=>running.worker()!==undefined,"the first test is placed");
  hubFleet.set("m18",7200,"new disk");
  runSchedulerDrainCommandV1(["set","all","--only","test-file,cargo","--reason","tools of test copies","--for","1h","--by","ueli"],context);
  for(const [tied,klass] of [[undefined,"test-file"],["m14","test-file"],["m14","cargo"]] as const){
   const asked=hubFleet.submit(tied,klass);await until(()=>asked.last()?.stage==="COMPLETED",`${klass} ${tied??"free"} is told`);
   const outcome=asked.last().outcome!;
   expect(outcome.status.code).toBe(8);
   expect(outcome.refusal).toMatchObject({stage:"excluded",predicate:"drained",momentary:false});expect(outcome.refusal!.worker).toBeUndefined();
   for(const part of [`${klass} is held back from all workers at the hub until ${schedulerDrainTimeV1(START+3600_000)}: tools of test copies`,"auf der eigenen Maschine"])expect(outcome.status.message).toContain(part);
   expect(offloadRefusalOfStatusV1({details:[schedulingRefusalDetailV1(outcome.refusal!)]})).toMatchObject({predicate:"drained",momentary:false});
  }
  expect(hubFleet.scheduler.status().counters).toMatchObject({failed:0,offloadRejected:3});
  const typecheck=hubFleet.submit(undefined,"typecheck"),unit=hubFleet.submit();await typecheck.settled();await unit.settled();
  expect([typecheck.last().stage,unit.last().stage]).toEqual(["QUEUED","QUEUED"]);
  hubFleet.scheduler.sweep();expect(running.last().stage).toBe("EXECUTING");
  expect(hubFleet.scheduler.report(hubFleet.ids.get("m14")!,`${running.last().name.replace("operations/","")}.1`,{version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")})).toBe(true);
  await until(()=>running.last().stage==="COMPLETED","the running test finishes");expect(running.last().outcome!.status.code).toBe(0);
  hubFleet.poll("m14");await until(()=>typecheck.worker()==="m14"||unit.worker()==="m14","work of another class is placed");
  expect(hubFleet.scheduler.status().workers.map(row=>[row.origin,row.draining])).toEqual([["m14",false],["m18",true]]);
 }finally{hubFleet.close();}
});

test("a job that a worker fails counts as failed, one tied to a closed machine as declined",async()=>{
 const hubFleet=fleet("counted.json",["m14","m18"]);
 try{
  hubFleet.serves("m14");hubFleet.poll("m14");
  const running=hubFleet.submit();await until(()=>running.worker()!==undefined,"the unit is placed");
  hubFleet.scheduler.report(hubFleet.ids.get("m14")!,`${running.last().name.replace("operations/","")}.1`,{version:1,outcome:"failed",status:{code:3,message:"broken input"},actionResult:null});
  await until(()=>running.last().stage==="COMPLETED","the unit has failed");
  hubFleet.set("m18",7200,"new disk");
  const tied=hubFleet.submit("m18");await until(()=>tied.last()?.stage==="COMPLETED","the tied job is told");
  expect(hubFleet.scheduler.status().counters).toMatchObject({completed:0,failed:1,offloadRejected:1});
 }finally{hubFleet.close();}
});

test("a queued test is told at the next beat, and the mark outlives the scheduler until it is taken back or ends",async()=>{
 const first=fleet("outlives.json",["m14"]),context={root:folder,environment:{},write:()=>{},path:first.path,machine:hub,now:()=>START};
 try{
  const waiting=first.submit(undefined,"test-file");await waiting.settled();expect(waiting.last().stage).toBe("QUEUED");
  runSchedulerDrainCommandV1(["set","all","--only=test-file","--reason=r","--for=1h","--by=ueli"],context);
  first.scheduler.sweep();await until(()=>waiting.last().stage==="COMPLETED","the queued test is told");expect(waiting.last().outcome!.status.message).toContain("held back");
 }finally{first.close();}
 const second=fleet("outlives.json",["m14"]);
 try{
  second.serves("m14");second.poll("m14");
  const held=second.submit(undefined,"test-file");await until(()=>held.last()?.stage==="COMPLETED","the second scheduler tells");expect(held.last().outcome!.refusal!.predicate).toBe("drained");
  second.clock.seconds=3601;second.serves("m14");
  const later=second.submit(undefined,"test-file");await until(()=>later.worker()==="m14","a test after the end of the mark is placed");
 }finally{second.close();}
});

test("the class marks are set, shown and taken back apart from the machines, from a closed list, on the hub only",()=>{
 const path=join(folder,"classes.json"),out:string[]=[],context={root:folder,environment:{},write:(line:string)=>{out.push(line);},path,machine:hub,now:()=>START};
 const origins=(args:readonly string[])=>runSchedulerDrainCommandV1(args,context).result.rows.map(row=>row.origin);
 expect(origins(["set","m14","--reason","r","--for","2h","--by","ueli","--language","en"])).toEqual(["m14"]);
 expect(origins(["set","all","--only","test-file,typecheck","--reason","r","--for","1h","--by","ueli","--language","en"])).toEqual(["m14","class.test-file","class.typecheck"]);
 expect(out.filter(line=>line.includes("who asks is told at once"))).toHaveLength(2);
 out.length=0;runSchedulerDrainCommandV1(["show","--language","de"],context);
 expect(out[0]).toContain("m14 bis");expect(out[1]).toContain("test-file auf allen Workern bis");
 expect(origins(["clear","all","--language","en"])).toEqual(["class.test-file","class.typecheck"]);
 expect(origins(["clear","all","--only","typecheck","--language","en"])).toEqual(["class.test-file"]);
 for(const args of [["set","m14","--only","test-file","--reason","x","--for","1h"],["set","all","--only","unit","--reason","x","--for","1h"],["set","all","--only","test-file,test-file","--reason","x","--for","1h"],["show","--only","test-file"],["open","all","--only","test-file","--reason","x","--for","1h"]])expect(()=>runSchedulerDrainCommandV1(args,context),args.join(" ")).toThrow(/--only/u);
 expect(()=>runSchedulerDrainCommandV1(["set","all","--only","test-file","--reason","x","--for","1h"],{...context,machine:()=>({originId:"m14"})})).toThrow(/hub only/u);
 expect([...schedulerDrainReaderV1({path,say:()=>{},everyMs:0})(START).keys()]).toEqual(["class.test-file"]);
});

test("a held class is opened on one machine under a name of its own, shown in both languages and taken back alone",()=>{
 const path=join(folder,"opened.json"),lines:string[]=[],context={root:folder,environment:{},write:(line:string)=>{lines.push(line);},path,machine:hub,now:()=>START},origins=(args:readonly string[])=>runSchedulerDrainCommandV1(args,context).result.rows.map(row=>row.origin),flags=["--reason","trial read clean","--for","1h","--by","ueli"];
 origins(["set","all","--only","test-file,typecheck",...flags,"--language","en"]);
 expect(origins(["open","m16","--only","test-file,typecheck",...flags,"--language","de"])).toEqual(["class.test-file","class.typecheck","open.test-file.m16","open.typecheck.m16"]);
 expect(lines.some(line=>line.startsWith("typecheck ist auf m16 bis"))).toBe(true);lines.length=0;
 origins(["show","--language","en"]);expect(lines.some(line=>line.startsWith("typecheck open on m16 until"))).toBe(true);expect(lines.some(line=>line.startsWith("typecheck on all workers until"))).toBe(true);
 origins(["set","m16",...flags,"--language","en"]);
 expect(origins(["clear","all","--language","en"]),"opening every machine changes no class").toEqual(["class.test-file","class.typecheck","open.test-file.m16","open.typecheck.m16"]);
 expect(origins(["clear","m16","--only","test-file","--language","en"]),"the class is shut again on the machine").toEqual(["class.test-file","class.typecheck","open.typecheck.m16"]);
 expect(origins(["clear","all","--only","typecheck","--language","en"]),"a lifted hold leaves no opening behind for the next one").toEqual(["class.test-file"]);
 expect(()=>origins(["open","m16",...flags]),"an opening names its class").toThrow();
 expect(()=>origins(["open","m16","--only","typecheck",...flags]),"no hold, nothing to open").toThrow(/not held back from all workers.*nicht für alle Worker gesperrt/su);
 expect(()=>origins(["open","m16","--only","test-file,cargo",...flags]),"all or none").toThrow(/cargo is not held back/u);
 expect(origins(["show"]),"a refused opening leaves nothing for the next hold").toEqual(["class.test-file"]);
 expect(schedulerOpeningOfMarkV1("open.typecheck.m16")).toEqual({klass:"typecheck",origin:"m16"});
 for(const mark of ["m16","class.typecheck","open.typecheck","open.typecheck.","open.unit.m16"])expect(schedulerOpeningOfMarkV1(mark),mark).toBeUndefined();
});

test("a refused fleet run says in both languages which class is held, until when, and the one machine it is open on; a closed machine is not named",async()=>{
 const hubFleet=fleet("told.json");
 try{
  for(const origin of cases.workers)hubFleet.serves(origin);
  const context={root:folder,environment:{},write:()=>{},path:hubFleet.path,machine:hub,now:hubFleet.now},flags=["--reason","trial owed","--for","1h","--by","ueli"];
  runSchedulerDrainCommandV1(["set","all","--only","test-file",...flags],context);runSchedulerDrainCommandV1(["open","m20","--only","test-file",...flags],context);
  const told=async():Promise<string>=>{const asked=hubFleet.submit("m18",undefined,"test");await until(()=>asked.last()?.stage==="COMPLETED");expect(asked.last().outcome!.refusal).toMatchObject({stage:"excluded",predicate:"drained",momentary:false});return asked.last().outcome!.status.message;},end=schedulerDrainTimeV1(START+3600_000);
  const open=await told();for(const part of [`test-file is held back at the hub until ${end}, open only on m20: trial owed`,`test-file ist am Hub bis ${end} gesperrt, offen nur auf m20: trial owed`,"no other worker takes it","kein anderer Worker nimmt es an"])expect(open).toContain(part);
  hubFleet.set("m20",3600);expect(await told()).toContain(`test-file is held back from all workers at the hub until ${end}`);
 }finally{hubFleet.close();}
});

test("every fleet run is logged once with its kind, its requester and its machine and counted per requester; one let past a held class says so",async()=>{
 const hubFleet=fleet("counted.json",["m14","m18"]);
 try{
  const context={root:folder,environment:{},write:()=>{},path:hubFleet.path,machine:hub,now:hubFleet.now};
  runSchedulerDrainCommandV1(["set","all","--only","cargo","--reason","owed","--for","1h","--by","ueli"],context);
  for(const [tied,klass,kind] of [["m14",undefined,"cargo"],[undefined,undefined,"cargo"],["m18",undefined,"graph"],["m18",undefined,undefined]] as const){const asked=hubFleet.submit(tied,klass,kind);await asked.settled();}
  const lines=hubFleet.events.filter(event=>event.startsWith("fleet-run "));expect(lines).toHaveLength(3);
  expect(lines[0]).toMatch(/: cargo, requester requester, for m14; cargo is held back, this run is only counted \/ cargo ist gesperrt/u);expect(lines[1]).toContain("cargo, requester requester, for any machine");expect(lines[2]).toMatch(/: graph, requester requester, for m18$/u);
  expect(hubFleet.scheduler.cumulative()["fleet-run.requester"]).toEqual({cargo:2,graph:1});
 }finally{hubFleet.close();}
});
