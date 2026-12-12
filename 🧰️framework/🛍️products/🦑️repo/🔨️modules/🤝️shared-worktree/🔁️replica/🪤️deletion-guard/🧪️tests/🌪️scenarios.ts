/** 🌪️ Contract: a mass deletion on one machine is held and never reaches the fleet, a small deletion is published, a held burst survives a restart of the replica, `release` publishes it and `restore` brings the files back; the same burst arriving from a peer is held by the receiver too, applied on release, and re-asserted for the fleet on restore. Every replica runs in private temporary worktrees and stores; the files are compared with the bytes that were written.
 * @see ../🟦️.ts */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,resolveHeldV1,runV1,seedV1,statusV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../../🟦️.ts";
import {parseReplicaArgumentsV1,replicaTextV1} from "../../⌨️command/🟦️.ts";
import {readHeldRecordV1,requestHeldV1,readHeldRequestV1} from "../🟦️.ts";

setDefaultTimeout(180_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`deletion-guard-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const until=async(condition:()=>boolean|Promise<boolean>,milliseconds=30000):Promise<void>=>{const end=Date.now()+milliseconds;while(!await condition()){if(Date.now()>end)throw Error("Timed out");await new Promise(done=>setTimeout(done,25));}};
const pause=(milliseconds:number):Promise<void>=>new Promise(done=>setTimeout(done,milliseconds));
const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const git={present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)};
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100,restartStableMilliseconds:100,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,viewMilliseconds:300,viewDebounceMilliseconds:50,logFiles:[] as string[]};
const options=(name:string,store:string):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast,codeRoot:code,gitState:async()=>git,gitView:async()=>null,selfCheck:async()=>({ok:true}),};};
const roots=["r0","r1","r2","r3"],name=(root:string,index:number):string=>`${root}/f${String(index).padStart(3,"0")}.txt`,text=(root:string,index:number):string=>`${root}-${index}\n`;

async function fleet(){
 const store=temp("store"),source=options("src",store),receiver=options("dst",store);
 for(const root of roots)for(let index=0;index<100;index++)put(source.worktree,name(root,index),text(root,index));
 await seedV1(source);
 await joinV1(receiver);
 const events:ReplicaEventV1[]=[],controller=new AbortController(),done=runV1(receiver,controller.signal,event=>events.push(event));
 await until(()=>events.some(event=>event.event==="started"));
 await until(()=>existsSync(join(receiver.worktree,name("r3",99))));
 const peerEvents:ReplicaEventV1[]=[];
 let peer=await openReplicaV1(source,event=>peerEvents.push(event));
 return {source,receiver,events,peerEvents,get peer(){return peer;},async reopen(){await closeReplicaV1(peer).catch(()=>{});peer=await openReplicaV1(source,event=>peerEvents.push(event));return peer;},async stop(){controller.abort();await done;await closeReplicaV1(peer).catch(()=>{});}};
}
const remove=(worktree:string,paths:readonly string[]):void=>{for(const path of paths)rmSync(join(worktree,...path.split("/")));};
const wipe=(worktree:string,root:string):string[]=>{const paths=Array.from({length:100},(_,index)=>name(root,index));remove(worktree,paths);return paths;};
const heldOf=async(worktree:string,side:"outgoing"|"incoming"):Promise<number>=>(await readHeldRecordV1(worktree))[side].paths.length;

test("a small deletion is published, a mass deletion is held, survives a restart, and restore brings the files back",async()=>{
 const run=await fleet();
 try{
  remove(run.source.worktree,[name("r1",0),name("r1",1),name("r1",2)]);
  expect((await publishOnceV1(run.peer)).deleted).toBe(3);
  await until(()=>!existsSync(join(run.receiver.worktree,name("r1",0)))&&!existsSync(join(run.receiver.worktree,name("r1",2))));
  expect(await heldOf(run.source.worktree,"outgoing")).toBe(0);

  const gone=wipe(run.source.worktree,"r0");
  const first=await publishOnceV1(run.peer);
  expect(first.deleted).toBe(0);
  const record=await readHeldRecordV1(run.source.worktree);
  expect([record.outgoing.paths.length,record.outgoing.roots,record.outgoing.reasons.includes("root"),record.outgoing.sinceMs!==null]).toEqual([100,["r0"],true,true]);
  expect(run.peerEvents.some(event=>event.event==="held"&&event.stage==="outgoing"&&event.count===100)).toBe(true);
  await pause(500);
  for(const path of gone)expect(existsSync(join(run.receiver.worktree,path))).toBe(true);

  const peer=await run.reopen();
  expect(await heldOf(run.source.worktree,"outgoing")).toBe(100);
  expect((await publishOnceV1(peer)).deleted).toBe(0);
  expect(await heldOf(run.source.worktree,"outgoing")).toBe(100);
  await closeReplicaV1(peer);
  const report=await statusV1(run.source);
  expect([report.held?.outgoing.count,report.held?.outgoing.roots,report.held?.incoming.count]).toEqual([100,["r0"],0]);
  const again=await run.reopen();

  expect(await resolveHeldV1(again,{version:1,action:"restore",prefix:"",wallMs:0})).toEqual({outgoing:100,incoming:0});
  await until(async()=>{await followOnceV1(again,undefined,true);return gone.every(path=>existsSync(join(run.source.worktree,path)));});
  expect(readFileSync(join(run.source.worktree,name("r0",7)),"utf8")).toBe(text("r0",7));
  expect(await heldOf(run.source.worktree,"outgoing")).toBe(0);
  expect((await publishOnceV1(again)).deleted).toBe(0);
  for(const path of gone)expect(existsSync(join(run.receiver.worktree,path))).toBe(true);
 }finally{await run.stop();}
});

test("release publishes the held deletions, the receiver holds the same burst and applies it on its own release",async()=>{
 const run=await fleet();
 try{
  const gone=wipe(run.source.worktree,"r0");
  expect((await publishOnceV1(run.peer)).deleted).toBe(0);
  expect(await resolveHeldV1(run.peer,{version:1,action:"release",prefix:"",wallMs:0})).toEqual({outgoing:100,incoming:0});
  expect(await heldOf(run.source.worktree,"outgoing")).toBe(0);
  await until(async()=>await heldOf(run.receiver.worktree,"incoming")===100);
  await pause(300);
  for(const path of gone)expect(existsSync(join(run.receiver.worktree,path))).toBe(true);
  expect(run.events.some(event=>event.event==="held"&&event.stage==="incoming")).toBe(true);
  expect((await statusV1(run.receiver)).held?.incoming.count).toBe(100);

  await requestHeldV1(run.receiver.worktree,"release","",Date.now());
  await until(()=>gone.every(path=>!existsSync(join(run.receiver.worktree,path))));
  await until(async()=>await heldOf(run.receiver.worktree,"incoming")===0&&await readHeldRequestV1(run.receiver.worktree)===undefined);
  expect(existsSync(join(run.receiver.worktree,name("r1",5)))).toBe(true);
 }finally{await run.stop();}
});

test("restore on the receiver keeps its files and re-asserts them for the fleet",async()=>{
 const run=await fleet();
 try{
  const gone=wipe(run.source.worktree,"r0");
  await publishOnceV1(run.peer);
  await resolveHeldV1(run.peer,{version:1,action:"release",prefix:"",wallMs:0});
  await until(async()=>await heldOf(run.receiver.worktree,"incoming")===100);
  await requestHeldV1(run.receiver.worktree,"restore","r0",Date.now());
  await until(async()=>await heldOf(run.receiver.worktree,"incoming")===0&&await readHeldRequestV1(run.receiver.worktree)===undefined);
  await until(async()=>{await followOnceV1(run.peer,undefined,true);return gone.every(path=>existsSync(join(run.source.worktree,path)));});
  expect(readFileSync(join(run.source.worktree,name("r0",42)),"utf8")).toBe(text("r0",42));
  for(const path of gone)expect(existsSync(join(run.receiver.worktree,path))).toBe(true);
 }finally{await run.stop();}
});

test("the held state and the commands speak both languages",()=>{
 const variables={count:100,since:"2026-12-08T07:05:00.000Z",reasons:"share, root",roots:"r0"};
 for(const side of ["outgoing","incoming"])expect(replicaTextV1("en",`status.held.${side}`,variables)).toContain("HELD");
 for(const side of ["outgoing","incoming"])expect(replicaTextV1("de",`status.held.${side}`,variables)).toContain("ZURÜCKGEHALTEN");
 const parsed=parseReplicaArgumentsV1(["held","--release","--prefix","r0"]);
 expect([parsed.operation,parsed.flags.has("--release"),parsed.values["--prefix"]]).toEqual(["held",true,"r0"]);
 expect(()=>parseReplicaArgumentsV1(["held","--force"])).toThrow();
});
