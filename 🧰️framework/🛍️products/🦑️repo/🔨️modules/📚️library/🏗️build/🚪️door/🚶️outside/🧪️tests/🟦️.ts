/** 🚶️ Contract: across real processes a command that waits for host capacity ends, the process the caller started stays alone in the queue as a small program, and once there is room the command runs again below the same process with the grant that was waited for. Stopping it while it waits leaves nothing behind.
 * @see ../🟦️.ts
 * @see ../📜️script.ts */
import {afterAll,expect,test} from "bun:test";
import {spawn,spawnSync,type ChildProcess} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import policy from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🔣️.json" with {type:"json"};
import {readHostWardenStateV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {TRAMPOLINE_OUTSIDE_V1} from "../../../🏛️sealed/🚦️trampoline/🟦️.ts";
import {canStandOutsideV1,standOutsideV1,watchHostQueueOfferV1} from "../🟦️.ts";

/** 🎚️ Whether the policy lets commands go outside; with an empty list only the cases of waiting in place run, with the filled one all others. */
const on=(policy.commands as readonly unknown[]).length>0;
const bases:string[]=[],children:ChildProcess[]=[],scratch=()=>{const base=realpathSync(mkdtempSync(join(tmpdir(),"outside-")));bases.push(base);return base;};
afterAll(()=>{for(const child of children)if(child.exitCode===null)child.kill("SIGKILL");for(const base of bases)rmSync(base,{recursive:true,force:true});});
const until=async(condition:()=>boolean,milliseconds:number,what:string)=>{const limit=Date.now()+milliseconds;while(!condition()){if(Date.now()>limit)throw Error("not reached: "+what);await Bun.sleep(100);}};
const library=(path:string)=>JSON.stringify(pathToFileURL(join(import.meta.dir,"../../..",path)).href),gate=JSON.stringify(pathToFileURL(join(import.meta.dir,"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts")).href),wardenLoop=JSON.stringify(pathToFileURL(join(import.meta.dir,"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")).href);

test("the front door knows the variables without loading the module",()=>{expect<Readonly<Record<keyof typeof TRAMPOLINE_OUTSIDE_V1,string>>>(TRAMPOLINE_OUTSIDE_V1).toEqual({door:policy.doorEnvironment,ticket:policy.ticketEnvironment,offer:policy.offerEnvironment,round:policy.roundEnvironment,since:policy.sinceEnvironment});});

test("without a ticket the environment stays; with one the door is replaced by the small program, and a door that cannot be goes on without the ticket and without leaving again",()=>{
 const plain={SEMIO_KEEP:"kept"};expect(standOutsideV1(["cargo","check"],plain)).toBe(plain);
 const seen:unknown[]=[],ticketed={...plain,[policy.ticketEnvironment]:"{}"},ports={execPath:"/bun",execArgv:["--smol"],script:"/door.ts"};
 const after={SEMIO_KEEP:"kept",[policy.switchEnvironment]:"off"};
 expect(standOutsideV1(["cargo","check"],ticketed,{...ports,execve:(file,args,environment)=>{seen.push([file,args.slice(0,2),args.slice(3),environment]);}})).toEqual(after);
 expect(seen).toEqual([["/bun",["/bun","--smol"],['["--smol"]',"/door.ts","cargo","check"],ticketed]]);
 expect(standOutsideV1(["cargo","check"],ticketed,{...ports,execve:()=>{throw Error("E2BIG");}})).toEqual(after);
 expect(standOutsideV1(["cargo","check"],ticketed,ports)).toEqual(after);
});

test("an offered grant that the command never took over is given back, one that it took over or that belongs to another process stays",()=>{
 const base=scratch(),row=(name:string,value:object)=>{const path=join(base,name+".json");writeFileSync(path,JSON.stringify(value));return path;};
 const settle=(path:string)=>{const environment:Record<string,string|undefined>={[policy.offerEnvironment]:path};watchHostQueueOfferV1(environment)();expect(environment[policy.offerEnvironment]).toBeUndefined();return existsSync(path);};
 expect(settle(row("offered",{pid:process.pid,handover:{token:"x"}}))).toBe(false);
 expect(settle(row("taken",{pid:process.pid}))).toBe(true);
 expect(settle(row("other",{pid:1,handover:{token:"x"}}))).toBe(true);
 expect(settle(join(base,"missing.json"))).toBe(false);
});

const chain=(base:string,earlier=false,slow=false,old=false,guarded=false)=>{
 const log=join(base,"log.jsonl"),directory=join(base,"capacity"),worker=join(base,"worker.ts"),role=join(base,"role.ts"),door=join(base,"door.ts");
 writeFileSync(worker,`import{appendFileSync,existsSync}from"node:fs";
import{runBuildWithRestartV1}from${library("🚪️door/🔄️restart/🟦️.ts")};
import{newHostCapacityIdV1,readLiveHostCapacityReservationV1,withHostCapacityV1}from${gate};
import{readHostWardenStateV1}from${wardenLoop};
import{BUILD_HOST_CAPACITY_POLICY_V1 as policy,createCapacityControlV1}from${library("🌡️host-capacity/🎛️control/🟦️.ts")};
const say=row=>appendFileSync(${JSON.stringify(log)},JSON.stringify({role:"worker",pid:process.pid,...row})+"\\n");
process.argv=[process.execPath,${JSON.stringify(door)},...process.argv.slice(2)];
await runBuildWithRestartV1(async()=>{const{control}=createCapacityControlV1();
 if(${slow}&&process.env.SEMIO_HOST_QUEUE_ROUND!==undefined){say({step:"back"});while(!existsSync(${JSON.stringify(join(base,"go-on"))})){if(!existsSync(${JSON.stringify(base)}))process.exit(9);await Bun.sleep(50);}}
 if(${earlier}){await withHostCapacityV1({directory:${JSON.stringify(directory)},policy,request:{id:newHostCapacityIdV1(),operation:"tool-query",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:512,minimumMegabytes:512,perJobMegabytes:0,cpuPerJob:1},control,environment:process.env},async held=>{say({step:"earlier",adopted:held.adopted});});while(!existsSync(${JSON.stringify(join(base,"go"))})){if(!existsSync(${JSON.stringify(base)}))process.exit(9);await Bun.sleep(50);}}
 say({step:"asks"});
 await withHostCapacityV1({...${guarded}?{warden:()=>readHostWardenStateV1(${JSON.stringify(directory)})}:{},directory:${JSON.stringify(directory)},policy,request:{id:newHostCapacityIdV1(),operation:"run",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:768,minimumMegabytes:768,perJobMegabytes:0,cpuPerJob:1},control,environment:process.env},async held=>{say({step:"runs",adopted:held.adopted,live:readLiveHostCapacityReservationV1({...process.env,...held.environment,SEMIO_HOST_CAPACITY_DIRECTORY:${JSON.stringify(directory)}},policy)?.id===held.id,argv:process.argv.slice(2)});});
 process.exitCode=7;},process.argv.slice(2));
`);
 writeFileSync(role,`import{spawn}from"node:child_process";
import{relaySupervisionV1}from${library("🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs")};
spawn(process.execPath,[${JSON.stringify(worker)},...process.argv.slice(2)],{stdio:"inherit",env:relaySupervisionV1(process.env)}).once("close",code=>{process.exitCode=code??1;});
`);
 writeFileSync(door,`import{spawn}from"node:child_process";
import{appendFileSync}from"node:fs";
import{superviseWorkersV1}from${library("🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs")};
import{standOutsideV1,watchHostQueueOfferV1}from${library("🚪️door/🚶️outside/🟦️.ts")};
appendFileSync(${JSON.stringify(log)},JSON.stringify({role:"door",pid:process.pid})+"\\n");
const environment={...process.env,...${old}?{}:{SEMIO_HOST_QUEUE_DOOR:String(process.pid)}},settle=watchHostQueueOfferV1(environment);
const code=await superviseWorkersV1({argv:process.argv.slice(2),environment,run:(argv,next)=>new Promise(accept=>spawn(process.execPath,[${JSON.stringify(role)},...argv],{stdio:"inherit",env:${old}?next:standOutsideV1(argv,next)}).once("close",accept))});
settle();process.exitCode=code;
`);
 const environment={...process.env};for(const key of Object.keys(environment))if(/^SEMIO_(STALE_REEXEC|HOST_|SCRIPT_PROCESS_INVOCATION|SCHEDULED_JOB|BUILD_GRAPH_YIELD)/u.test(key))delete environment[key];
 const start=()=>{const child=spawn(process.execPath,[door,"cargo","check"],{stdio:["ignore","pipe","pipe"],env:environment});children.push(child);let said="";child.stdout!.on("data",chunk=>{said+=chunk;});child.stderr!.on("data",chunk=>{said+=chunk;});return{child,said:()=>said};};
 const rows=()=>existsSync(log)?readFileSync(log,"utf8").split("\n").slice(0,-1).map(line=>JSON.parse(line) as {role:string;pid:number;step?:string;adopted?:boolean;argv?:readonly string[]}):[],folder=(name:string)=>{try{return readdirSync(join(directory,name)).filter(file=>file.endsWith(".json"));}catch{return[];}};
 const holder=join(base,"holder.ts");
 writeFileSync(holder,`import{newHostCapacityIdV1,withHostCapacityV1}from${gate};
import{BUILD_HOST_CAPACITY_POLICY_V1 as policy}from${library("🌡️host-capacity/🎛️control/🟦️.ts")};
const host={version:1,platform:"darwin",cores:1000,totalMegabytes:1048576,availableMegabytes:1048576,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1,openFilesMaximum:245760,attachedImages:null};
await withHostCapacityV1({directory:${JSON.stringify(directory)},policy,request:{id:newHostCapacityIdV1(),operation:"run",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:Number(process.argv[2]),minimumMegabytes:Number(process.argv[2]),perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,observe:async()=>0,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0})},async()=>{process.stdout.write("held");await new Promise(accept=>process.stdin.once("end",accept).resume());});
process.exit(0);
`);
 let holding:ChildProcess|undefined;
 const hold=(megabytes=1044000)=>{holding=spawn(process.execPath,[holder,String(megabytes)],{stdio:["pipe","pipe","inherit"],env:environment});children.push(holding);return new Promise<void>((accept,reject)=>{holding!.stdout!.once("data",()=>accept());holding!.once("exit",()=>reject(Error("the holder ended")));});},release=()=>{holding?.stdin!.end();};
 /** 🛡️ Publishes what a memory warden says, fresh every second until told otherwise. */
 let telling:ReturnType<typeof setInterval>|undefined;
 const warden=(hold:boolean|undefined)=>{clearInterval(telling);if(hold===undefined)return;
  const say=()=>{const file=join(directory,"warden","state.json");mkdirSync(join(directory,"warden"),{recursive:true});writeFileSync(file+".new",JSON.stringify({version:1,atMs:Date.now(),pid:process.pid,mode:"enforce",code:"test",host:{totalMegabytes:1048576,availableMegabytes:100,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:0,swapVolumeFreeMegabytes:0},level:hold?"danger":"calm",hold,guardMegabytes:1,dangerMegabytes:1,resumeMegabytes:1,swapRoomMegabytes:0,headroomMegabytes:0,headroomGuardMegabytes:0,headroomDangerMegabytes:0,subjects:{count:0,megabytes:0,byKind:{}},suspended:[],counters:{suspended:0,resumed:0,cancelled:0,ticks:1},lastAlarms:[],overhead:{tickMillisecondsP50:0,tickMillisecondsP95:0,cpuBasisPoints:0,residentMegabytes:0}}));renameSync(file+".new",file);};
  say();telling=setInterval(say,1000);};
 return{start,rows,folder,hold,release,warden,directory,go:()=>writeFileSync(join(base,"go"),""),goOn:()=>writeFileSync(join(base,"go-on"),""),rowOf:(name:string,file:string)=>JSON.parse(readFileSync(join(directory,name,file),"utf8")) as {arrivedAtMs:number;operation?:string;handover?:unknown},drop:(name:string,file:string)=>rmSync(join(directory,name,file),{force:true})};
};
const command=(pid:number)=>spawnSync("ps",["-o","rss=,command=","-p",String(pid)],{encoding:"utf8",env:{...process.env,LC_CTYPE:"UTF-8"}}).stdout.trim(),childrenOf=(pid:number)=>spawnSync("ps",["-axo","pid=,ppid="],{encoding:"utf8"}).stdout.split("\n").map(line=>line.trim().split(/\s+/u).map(Number)).filter(row=>row[1]===pid).length;
const outside=(pid:number)=>command(pid).includes("🚶️outside/📜️script.ts")&&childrenOf(pid)===0;

test.skipIf(on)("switched off, a command waits in place as it always did, however long, and keeps its programs",async()=>{
 const world=chain(scratch());await world.hold();const{child,said}=world.start();
 try{
  await until(()=>{if(child.exitCode!==null)throw Error(`ended with ${child.exitCode}: ${said()}`);return world.folder("queue").length===1;},60000,"waits; "+said());await Bun.sleep(policy.leaveAfterMilliseconds+5000);
  expect([outside(child.pid!),childrenOf(child.pid!),world.folder("queue").length]).toEqual([false,1,1]);expect(said()).not.toContain("its programs end now");
  world.release();await until(()=>child.exitCode!==null,90000,"end; "+said());
  expect(child.exitCode,said()).toBe(7);expect(world.rows().filter(row=>row.role==="worker").map(row=>[row.step,row.adopted??null])).toEqual([["asks",null],["runs",false]]);expect([world.folder("queue"),world.folder("grants")]).toEqual([[],[]]);
 }finally{world.release();}
},300000);

test.skipIf(!on)("behind a front door that has not said it can wait outside, as one with the text from before, a command waits in place and is not started again",async()=>{
 const world=chain(scratch(),false,false,true);await world.hold();const{child,said}=world.start();
 try{
  await until(()=>{if(child.exitCode!==null)throw Error(`ended with ${child.exitCode}: ${said()}`);return world.folder("queue").length===1;},60000,"waits; "+said());const arrived=world.rowOf("queue",world.folder("queue")[0]!).arrivedAtMs;await Bun.sleep(policy.leaveAfterMilliseconds+5000);
  expect([outside(child.pid!),world.folder("queue").length,world.rowOf("queue",world.folder("queue")[0]!).arrivedAtMs]).toEqual([false,1,arrived]);world.release();await until(()=>child.exitCode!==null,90000,"end; "+said());
  expect(child.exitCode,said()).toBe(7);expect(world.rows().filter(row=>row.role==="worker").map(row=>row.step)).toEqual(["asks","runs"]);expect([world.folder("queue"),world.folder("grants")]).toEqual([[],[]]);
 }finally{world.release();}
},300000);

test.skipIf(!on)("a waiting command leaves one small process, and runs again below it with the grant that was waited for",async()=>{
 if(!canStandOutsideV1())return;
 const world=chain(scratch());await world.hold();
 const{child,said}=world.start();
 try{
  await until(()=>{if(child.exitCode!==null)throw Error(`ended with ${child.exitCode} before it waited outside: ${said()}`);return outside(child.pid!)&&world.folder("queue").length===1;},120000,"outside");await Bun.sleep(3000);
  const first=world.rows(),asked=first.find(row=>row.role==="worker")!;expect(command(asked.pid),"the heavy program is gone").toBe("");
  console.log(`waiting outside holds ${Math.round(Number.parseInt(command(child.pid!),10)/1024)} MB resident`);
  world.release();await until(()=>child.exitCode!==null,90000,"end; "+said());
  const rows=world.rows();
  expect(child.exitCode,said()).toBe(7);
  expect(rows.filter(row=>row.role==="door").map(row=>row.pid),"the same process before and after").toEqual([child.pid!,child.pid!]);
  expect(rows.filter(row=>row.role==="worker").map(row=>row.step)).toEqual(["asks","asks","runs"]);
  expect(rows.at(-1)).toMatchObject({adopted:true,live:true,argv:["cargo","check"]});
  expect([world.folder("queue"),world.folder("grants")]).toEqual([[],[]]);
 }finally{world.release();}
},300000);

test.skipIf(!on)("a request that asks the memory warden before it waits outside asks it there too: while the warden holds new work back it gets nothing, though there is room",async()=>{
 if(!canStandOutsideV1())return;
 const world=chain(scratch(),false,false,false,true);world.warden(false);await world.hold();const{child,said}=world.start();
 try{
  await until(()=>{if(child.exitCode!==null)throw Error(`ended with ${child.exitCode}: ${said()}`);return outside(child.pid!)&&world.folder("queue").length===1;},120000,"outside; "+said());
  world.warden(true);expect(readHostWardenStateV1(world.directory),"the published state is a valid one").toMatchObject({hold:true});await Bun.sleep(2000);world.release();await until(()=>world.folder("grants").length===0,30000,"room");await Bun.sleep(8000);
  expect([outside(child.pid!),world.folder("queue").length,world.folder("grants").length,world.rows().filter(row=>row.step==="runs").length],said()).toEqual([true,1,0,0]);
  world.warden(false);await until(()=>child.exitCode!==null,90000,"end; "+said());expect(child.exitCode,said()).toBe(7);expect(world.rows().at(-1)).toMatchObject({step:"runs",adopted:true});expect([world.folder("queue"),world.folder("grants")]).toEqual([[],[]]);
 }finally{world.warden(undefined);world.release();}
},300000);

test.skipIf(!on)("a later request goes outside too, and on the way back the earlier one of another kind leaves the grant to it",async()=>{
 if(!canStandOutsideV1())return;
 const world=chain(scratch(),true),{child,said}=world.start();
 try{
  await until(()=>{if(child.exitCode!==null)throw Error(`ended with ${child.exitCode}: ${said()}`);return world.rows().some(row=>row.step==="earlier");},90000,"the earlier request");
  await world.hold();world.go();
  await until(()=>{if(child.exitCode!==null)throw Error(`ended with ${child.exitCode} before it waited outside: ${said()}`);return outside(child.pid!)&&world.folder("queue").length===1;},120000,"outside");
  world.release();await until(()=>child.exitCode!==null,90000,"end; "+said());
  expect(child.exitCode,said()).toBe(7);
  expect(world.rows().filter(row=>row.role==="worker").map(row=>[row.step,row.adopted??null])).toEqual([["earlier",false],["asks",null],["earlier",false],["asks",null],["runs",true]]);
  expect([world.folder("queue"),world.folder("grants")]).toEqual([[],[]]);
 }finally{world.release();}
},300000);

test.skipIf(!on)("a command too slow to take its grant over, which has gone back meanwhile, queues again at the place it had reached",async()=>{
 if(!canStandOutsideV1())return;
 const world=chain(scratch(),false,true);await world.hold();const{child,said}=world.start();
 try{
  await until(()=>{if(child.exitCode!==null)throw Error(`ended with ${child.exitCode}: ${said()}`);return outside(child.pid!)&&world.folder("queue").length===1;},120000,"outside");
  const arrived=world.rowOf("queue",world.folder("queue")[0]!).arrivedAtMs;
  world.release();await until(()=>world.rows().some(row=>row.step==="back"),60000,"back; "+said());
  const offered=world.folder("grants").filter(file=>world.rowOf("grants",file).handover!==undefined);expect(offered.length).toBe(1);world.drop("grants",offered[0]!);
  await world.hold();world.goOn();await until(()=>world.folder("queue").length===1,60000,"queues again; "+said());
  expect(world.rowOf("queue",world.folder("queue")[0]!).arrivedAtMs).toBe(arrived);
  await Bun.sleep(policy.leaveAfterMilliseconds+4000);expect(outside(child.pid!),"does not go outside again for a request it came too late for").toBe(false);expect(world.folder("queue").length).toBe(1);
  world.release();await until(()=>child.exitCode!==null,90000,"end; "+said());
  expect(child.exitCode,said()).toBe(7);expect(world.rows().at(-1)).toMatchObject({step:"runs",adopted:false});expect([world.folder("queue"),world.folder("grants")]).toEqual([[],[]]);
 }finally{world.release();}
},300000);

test.skipIf(!on)("while its grant lies ready for a later request, an earlier one on a machine that is full again works inside it and does not wait",async()=>{
 if(!canStandOutsideV1())return;
 const world=chain(scratch(),true,true),{child,said}=world.start();
 try{
  await until(()=>world.rows().some(row=>row.step==="earlier"),90000,"the earlier request; "+said());
  await world.hold();world.go();await until(()=>outside(child.pid!)&&world.folder("queue").length===1,120000,"outside; "+said());
  world.release();await until(()=>world.rows().some(row=>row.step==="back"),60000,"back; "+said());
  await world.hold(1035500);world.goOn();await until(()=>child.exitCode!==null,30000,"ends beside the full machine, without waiting again; "+said());
  expect(world.rows().filter(row=>row.step==="back").length,"went outside only once; "+said()).toBe(1);
  expect(child.exitCode,said()).toBe(7);expect(world.rows().at(-1)).toMatchObject({step:"runs",adopted:true,live:true});expect([world.folder("queue"),world.folder("grants")]).toEqual([[],expect.any(Array)]);expect(world.folder("grants").length,"only the one of the holder").toBe(1);
 }finally{world.release();}
},300000);

for(const[stop,status]of[["SIGINT",130],["SIGTERM",143]]as const)test.skipIf(!on)(`a command stopped by ${stop} while it waits outside ends with ${status}, which names who ended it, and leaves no row`,async()=>{
 if(!canStandOutsideV1())return;
 const world=chain(scratch());await world.hold();const{child,said}=world.start();
 try{
  await until(()=>{if(child.exitCode!==null)throw Error(`ended with ${child.exitCode} before it waited outside: ${said()}`);return outside(child.pid!)&&world.folder("queue").length===1;},120000,"outside");await Bun.sleep(1500);
  child.kill(stop);await until(()=>child.exitCode!==null||child.signalCode!==null,20000,"stopped; "+said());
  expect(child.exitCode,said()).toBe(status);expect(world.folder("queue")).toEqual([]);expect(world.folder("grants").length,"only the one of the holder").toBe(1);
 }finally{world.release();}
},300000);
