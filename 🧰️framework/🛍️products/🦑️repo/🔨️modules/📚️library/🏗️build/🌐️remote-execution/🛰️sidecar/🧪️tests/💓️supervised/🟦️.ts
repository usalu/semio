import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {superviseGraphChildV1} from "../../👷️agent/🟦️.ts";
import {startSidecarBeatV1} from "../../🟦️.ts";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {agentBeatFileV1,readReadyBeatV1,readyBeatFileV1} from "../../🚦️ready/💓️beat/🟦️.ts";
import {readySilencePolicyV1} from "../../🚦️ready/💔️silence/🟦️.ts";

/** 💓️ Contract (the fixture of the kill pattern): the agent that supervises the readiness child leaves a child alone whose record is silent but whose heartbeat thread lives (busy, not hung), and ends one without a heartbeat by handing its work back first (SIGTERM, the child leaves by itself) instead of cutting it with SIGKILL. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const BEAT=join(import.meta.dir,"..","..","🚦️ready","💓️beat","🟦️.ts");
const CHILD=(beating:boolean| "hung")=>`import {appendFileSync,mkdirSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
const root=process.env.TEST_ROOT!,mark=(text:string)=>appendFileSync(process.env.TEST_MARKS!,text+"\\n");
${beating?`const {readyBeatFileV1,startReadyBeatV1}=await import(${JSON.stringify(BEAT)});const {machinePathV1}=await import(${JSON.stringify(join(import.meta.dir,"..","..","..","..","..","..","..","..","..","🔨️modules","🏃️process","🏗️build","🏠️machine-state","🟦️.ts"))});const file=readyBeatFileV1(machinePathV1(root,...JSON.parse(process.env.TEST_DIRECTORY!)));
${beating==="hung"?'mkdirSync(dirname(file),{recursive:true});setInterval(()=>writeFileSync(file,JSON.stringify({version:1,pid:process.pid,atMs:Date.now(),loopAgeMs:300000})),25);':'startReadyBeatV1({file,thread:50,tick:25});'}`:""}
process.on("SIGTERM",()=>{mark("handed");process.exit(0);});mark("up");setInterval(()=>{},1000);`;
const rig=(beating:boolean|"hung",pressure=false,silentMilliseconds=600_000)=>{
 const root=mkdtempSync(join(tmpdir(),"ready-supervised-"));scratch.push(root);
 const store=join(root,"store"),origin="g1-t1",directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});
 if(beating!=="hung")writeFileSync(join(directory,readySilencePolicyV1.statusName),JSON.stringify({version:1,ready:false,state:"running",updatedMs:Date.now()-silentMilliseconds,beatMilliseconds:30_000}));
 const entry=join(root,"child.ts"),marks=join(root,"marks.txt");writeFileSync(entry,CHILD(beating));writeFileSync(marks,"");
 const lines:string[]=[],controller=new AbortController();
 const running=superviseGraphChildV1({root,environment:{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:origin,TEST_ROOT:root,TEST_MARKS:marks,TEST_DIRECTORY:JSON.stringify(readySilencePolicyV1.directory)},signal:controller.signal,write:line=>lines.push(line)},entry,"ready",{silencePollMilliseconds:100,silenceGraceMilliseconds:0,graceMilliseconds:1000,pressure:()=>pressure});
 const seen=()=>readFileSync(marks,"utf8").split("\n").filter(Boolean);
 return{lines,seen,directory,stop:async()=>{controller.abort();await running.stop();}};
};
const until=async(test:()=>boolean,milliseconds:number):Promise<boolean>=>{for(let at=0;at<milliseconds;at+=50){if(test())return true;await Bun.sleep(50);}return false;};

test("a silent record with a living heartbeat thread is left alone: no signal, one notice that says busy",async()=>{
 const world=rig(true);
 try{
  expect(await until(()=>world.seen().includes("up"),10_000)).toBe(true);
  expect(await until(()=>world.lines.some(line=>line.includes("busy")),10_000)).toBe(true);
  await Bun.sleep(1500);
  expect(world.seen()).toEqual(["up"]);
  expect(world.lines.some(line=>line.includes("ended with status"))).toBe(false);
  expect(existsSync(join(world.directory,"ready-wedge.json"))).toBe(false);
  expect(world.lines.filter(line=>line.includes("busy")).length,"said once, not on every look").toBe(1);
 }finally{await world.stop();}
},30_000);

test("under memory pressure a busy child whose record stays silent for pressureWedgedPublishMilliseconds is handed back by SIGTERM, without pressure it is left alone for the same silence",async()=>{
 const calm=rig(true,false,readySilencePolicyV1.pressureWedgedPublishMilliseconds+60_000);
 try{
  expect(await until(()=>calm.seen().includes("up"),10_000)).toBe(true);
  expect(await until(()=>calm.lines.some(line=>line.includes("busy")),10_000)).toBe(true);
  await Bun.sleep(1000);
  expect(calm.seen()).toEqual(["up"]);
 }finally{await calm.stop();}
 const pressed=rig(true,true,readySilencePolicyV1.pressureWedgedPublishMilliseconds+60_000);
 try{
  expect(await until(()=>pressed.seen().includes("handed")||pressed.seen().filter(mark=>mark==="up").length>=2,20_000),"ended: handed back, or already gone before its handler stood").toBe(true);
  expect(await until(()=>existsSync(join(pressed.directory,"ready-wedge.json")),2000)).toBe(true);
  const note=JSON.parse(readFileSync(join(pressed.directory,"ready-wedge.json"),"utf8")) as {silentMs:number;en:string;de:string};
  expect(note.silentMs).toBeGreaterThanOrEqual(readySilencePolicyV1.pressureWedgedPublishMilliseconds);
  expect(note.en.length>0&&note.de.length>0).toBe(true);
 }finally{await pressed.stop();}
},60_000);

test("a silent record without any heartbeat ends the child by SIGTERM first, so it hands its work back, and the supervisor starts it again",async()=>{
 const world=rig(false);
 try{
  expect(await until(()=>world.seen().includes("handed"),10_000)).toBe(true);
  expect(world.seen()[0]).toBe("up");
  expect(await until(()=>existsSync(join(world.directory,"ready-wedge.json")),2000)).toBe(true);
  const note=JSON.parse(readFileSync(join(world.directory,"ready-wedge.json"),"utf8")) as {en:string;de:string};
  expect(note.en).toContain("wrote nothing");expect(note.de).toContain("schrieb");
  expect(await until(()=>world.lines.some(line=>line.includes("ended with status 0")),10_000),"a child that left by itself is not a crash").toBe(true);
  expect(world.lines.some(line=>line.includes("status 137"))).toBe(false);
 }finally{await world.stop();}
},30_000);

test("the readiness child and the agent beat from the first act of their process, each into its own declared record, other roles never do",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-entry-beat-"));scratch.push(root);
 const file=readyBeatFileV1(machinePathV1(root,...readySilencePolicyV1.directory)),agentFile=agentBeatFileV1(machinePathV1(root,...readySilencePolicyV1.directory));
 startSidecarBeatV1("cache",root).stop();startSidecarBeatV1("pool",root).stop();
 await Bun.sleep(300);
 expect(existsSync(file)||existsSync(agentFile),"no beat for another role").toBe(false);
 const agent=startSidecarBeatV1("agent",root);
 try{
  expect(await until(()=>readReadyBeatV1(agentFile)?.pid===process.pid,5000),"the agent beats into agent-beat.json").toBe(true);
  expect(agentFile.endsWith("agent-beat.json")&&agentFile!==file&&!existsSync(file),"never into the readiness record").toBe(true);
 }finally{agent.stop();}
 const beat=startSidecarBeatV1("ready",root);
 try{
  expect(await until(()=>readReadyBeatV1(file)?.pid===process.pid,5000),"a beat of this very process, written before any service is up").toBe(true);
 }finally{beat.stop();}
},30_000);

test("missing shared status still hands back a real owned child reporting a locally blocked loop",async()=>{
 const world=rig("hung");
 try{
  expect(await until(()=>world.seen().includes("handed"),10_000)).toBe(true);
  expect(world.seen()[0]).toBe("up");
  expect(world.lines.some(line=>line.includes("live local heartbeat"))).toBe(true);
 }finally{await world.stop();}
},30_000);
