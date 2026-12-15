/** 🚷️ Contract: an applying replica drops the puts that an origin published after its own retirement (2026-12-11: a retired Windows worker republished old file contents on every restart of its watchdog loop): the head of the path stays (a put of a path without head or tombstone is a first put and is applied: `new-path`), the drop is audited and reported in English and German, puts before the retirement and after its undo are applied, and a dropped put does not wedge the path.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `RetiredPutCase` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {appendFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1} from "../../📒️journal/🟦️.ts";
import {writeRetirementV1} from "../../🩺️attest/🟦️.ts";
import {REBASELINE_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishNewPathsV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-retired-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const file="retired/a.txt",other="retired/b.txt",sha=(text:string):string=>createHash("sha256").update(text).digest("hex");

async function world(){
 const store=temp("store"),clock={now:Date.now()},events:ReplicaEventV1[]=[],roots={old:temp("old"),apply:temp("apply")};
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const old=await open(roots.old,"old"),apply=await open(roots.apply,"apply",event=>events.push(event));
 const write=(name:string,text:string):void=>{mkdirSync(join(roots.old,"retired"),{recursive:true});writeFileSync(join(roots.old,name),text);clock.now+=1;};
 const settle=async():Promise<void>=>{await publishOnceV1(old);await followOnceV1(apply);};
 const retire=async(retired:boolean):Promise<void>=>{
  clock.now+=1;const hlc=`${String(clock.now).padStart(13,"0")}-000000-server`;
  await writeRetirementV1(store,{version:1,originId:"old",by:"server",hlc,wallMs:clock.now,reason:"test",retired,...(retired?{}:{probation:{untilMs:clock.now+3_600_000}})});
  if(!retired){mkdirSync(join(roots.old,".cache","f","boot"),{recursive:true});writeFileSync(join(roots.old,REBASELINE_POLICY_V1.resyncedFile),JSON.stringify({version:1,hlc}));}
  clock.now+=5001;
 };
 return {old,apply,roots,events,store,clock,write,settle,retire,close:async()=>{await closeReplicaV1(old);await closeReplicaV1(apply);}};
}

test("puts after the retirement are dropped and audited, the head stays, and the path is not wedged after the undo",async()=>{
 const {roots,events,write,settle,retire,close}=await world();
 try{
  write(file,"before\n");await settle();
  expect(readFileSync(join(roots.apply,file),"utf8")).toBe("before\n");
  await retire(true);
  write(file,"stale after retirement\n");write(other,"new file after retirement\n");await settle();
  expect(readFileSync(join(roots.apply,file),"utf8")).toBe("before\n");
  expect(readFileSync(join(roots.apply,other),"utf8")).toBe("new file after retirement\n");
  const finding=events.find(event=>event.event==="refused"&&event.reason==="retired-origin");
  expect(finding?.origin).toBe("old");
  expect(finding?.count).toBe(1);
  expect(finding?.message).toContain(" / ");
  expect(finding?.message).toContain("stillgelegt");
  const audit=readFileSync(join(roots.apply,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {reason:string;path:string});
  expect(audit.filter(row=>row.reason==="retired-origin").map(row=>row.path)).toEqual([file]);
  await retire(false);
  write(file,"edited after the undo\n");await settle();
  expect(readFileSync(join(roots.apply,file),"utf8")).toBe("edited after the undo\n");
 }finally{await close();}
},120_000);

test("a put of an origin without a retirement record or with an undone one is applied",async()=>{
 const {roots,write,settle,retire,close}=await world();
 try{
  write(file,"one\n");await settle();
  await retire(false);
  write(file,"two\n");await settle();
  expect(readFileSync(join(roots.apply,file),"utf8")).toBe("two\n");
 }finally{await close();}
},120_000);

test("a retired sender publishes only the first put of paths without head or tombstone, and the receivers apply exactly those",async()=>{
 const {old,apply,roots,events,write,settle,retire,close}=await world();
 try{
  write(file,"before\n");await settle();
  await retire(true);
  write(file,"modified while retired\n");write(other,"new while retired\n");
  const first=await publishNewPathsV1(old);
  expect(first.published).toBe(1);
  await followOnceV1(apply);
  expect(readFileSync(join(roots.apply,file),"utf8")).toBe("before\n");
  expect(readFileSync(join(roots.apply,other),"utf8")).toBe("new while retired\n");
  expect(events.some(event=>event.event==="refused"&&event.reason==="retired-origin")).toBe(false);
  write(other,"modified after its first put\n");
  expect((await publishNewPathsV1(old)).published).toBe(0);
  await followOnceV1(apply);
  expect(readFileSync(join(roots.apply,other),"utf8")).toBe("new while retired\n");
  await retire(false);
  expect((await publishOnceV1(old)).published).toBe(2);
 }finally{await close();}
},120_000);

test("a put a retired origin published on the head is held and the holder publishes its head over it, so the journal head and the receiver head are one",async()=>{
 const {apply,roots,write,settle,retire,close}=await world();
 try{
  write(file,"before\n");await settle();
  await retire(true);
  write(file,"held after the retirement\n");await settle();
  const held=readFileSync(join(roots.apply,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {reason:string;hlc:string}).find(row=>row.reason==="retired-origin")!;
  expect((await publishOnceV1(apply)).published).toBe(1);
  const head=apply.manifest.get(file)!;
  expect(head.hlc>held.hlc).toBe(true);
  expect(head.sha256).toBe(sha("before\n"));
  expect(readFileSync(join(roots.apply,file),"utf8")).toBe("before\n");
 }finally{await close();}
},120_000);

test("a delete held during the probation is never the head: the holder publishes its head over it, and a ledger row of a held delete resolves once",async()=>{
 const {apply,roots,store,clock,write,settle,retire,close}=await world();
 try{
  write(file,"one\n");write(other,"two\n");await settle();
  await retire(false);
  clock.now+=1;await appendEventsV1(store,"old",[{version:1,hlc:formatHlcV1({ms:clock.now,counter:0},"old"),operation:"delete",path:file,base:sha("never seen")}]);await settle();
  expect(readFileSync(join(roots.apply,file),"utf8")).toBe("one\n");
  const held=readFileSync(join(roots.apply,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {reason:string;hlc:string;operation:string}).find(row=>row.reason==="probation"&&row.operation==="delete")!;
  expect((await publishOnceV1(apply)).published).toBe(1);
  const head=apply.manifest.get(file)!;
  expect(head.hlc>held.hlc).toBe(true);
  expect(head.operation).toBe("put");
  expect(head.sha256).toBe(sha("one\n"));
  const ms=Number(head.hlc.slice(0,13)),row=(hlc:string,path:string)=>JSON.stringify({version:1,wallMs:ms,origin:"m13",hlc,path,operation:"delete",sha256:null,base:sha("two\n"),head:sha("two\n"),reason:"publish-held"});
  appendFileSync(join(roots.apply,".cache","f","held-stale.jsonl"),`${row(`${String(ms+60_000).padStart(13,"0")}-000000-m13`,other)}\n`);
  const before=apply.manifest.get(other)!.hlc;
  expect((await publishOnceV1(apply)).published).toBe(1);
  expect(apply.manifest.get(other)!.hlc>before).toBe(true);
  expect(apply.manifest.get(other)!.operation).toBe("put");
  expect((await publishOnceV1(apply)).published,"a row is judged once").toBe(0);
 }finally{await close();}
},120_000);

test("the rows of the ledger that exist already resolve with the rule once, only where the held put is newer than the head",async()=>{
 const {apply,roots,write,settle,close}=await world();
 try{
  write(file,"one\n");write(other,"two\n");await settle();
  const now=apply.manifest.get(file)!.hlc,ms=Number(now.slice(0,13)),row=(hlc:string,path:string,text:string)=>JSON.stringify({version:1,wallMs:ms,origin:"m13",hlc,path,operation:"put",sha256:sha(text),base:sha("one\n"),head:sha("one\n"),reason:"publish-held"});
  const older=`${String(ms-60_000).padStart(13,"0")}-000000-m13`,newer=`${String(ms+60_000).padStart(13,"0")}-000000-m13`;
  mkdirSync(join(roots.apply,".cache","f"),{recursive:true});
  writeFileSync(join(roots.apply,".cache","f","held-stale.jsonl"),[row(newer,file,"held\n"),row(older,other,"older\n")].join("\n")+"\n");
  const before=apply.manifest.get(file)!.hlc;
  expect((await publishOnceV1(apply)).published).toBe(1);
  expect(apply.manifest.get(file)!.hlc>before).toBe(true);
  expect(apply.manifest.get(file)!.sha256).toBe(sha("one\n"));
  expect(apply.manifest.get(other)!.hlc>older).toBe(true);
  expect((await publishOnceV1(apply)).published,"a row is judged once").toBe(0);
  expect(JSON.parse(readFileSync(join(roots.apply,".cache","f","held-swept.json"),"utf8")).offset).toBeGreaterThan(0);
 }finally{await close();}
},120_000);
