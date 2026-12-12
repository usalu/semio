/** 🪨️ Contract: a loose git object that exists here with other bytes than the inbound entry is the same object (the path is its id): the inbound bytes replace it without a conflict record, a kept copy, a `kept` event or a publish back, so a backlog of them costs one blob read each and never fills the conflict ledger.
 * @see ../🛬️materialise/🟦️.ts
 * @see ../⚙️engine/🛬️follow/🦀️.rs */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../🟦️.ts";

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`loose-equal-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);const at=Date.now()/1000;utimesSync(file,at,at);};
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100};
const options=(name:string,store:string):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:`g1-${name}`,groupId:"g1",codeRoot:code,git:{present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)},...fast} as ReplicaOptionsV1;};
const loose=".git/objects/ab/cdef0123456789abcdef0123456789abcdef01",source="src/a.ts";

test("a loose object with other bytes than the inbound entry is replaced without a conflict",async()=>{
 const store=temp("store"),sender=options("sender",store),receiver=options("receiver",store);
 put(sender.worktree,source,"export const a=1;\n");
 put(sender.worktree,loose,"fleet bytes");
 await seedV1(sender);
 const first=await openReplicaV1(sender),events:ReplicaEventV1[]=[],second=await openReplicaV1(receiver,event=>events.push(event));
 try{
  put(receiver.worktree,loose,"local bytes of the same object");
  await followOnceV1(second);
  expect(readFileSync(join(receiver.worktree,...loose.split("/")),"utf8")).toBe("fleet bytes");
  expect(readFileSync(join(receiver.worktree,source),"utf8")).toBe("export const a=1;\n");
  expect(events.filter(event=>["kept","conflict","held-back","overwritten"].includes(event.event)&&event.path===loose)).toEqual([]);
  expect(existsSync(join(receiver.worktree,".cache","f","conflicts.json"))).toBe(false);
  await publishOnceV1(second);
  await followOnceV1(first);
  expect(readFileSync(join(sender.worktree,...loose.split("/")),"utf8")).toBe("fleet bytes");
 }finally{await closeReplicaV1(first);await closeReplicaV1(second);}
});
