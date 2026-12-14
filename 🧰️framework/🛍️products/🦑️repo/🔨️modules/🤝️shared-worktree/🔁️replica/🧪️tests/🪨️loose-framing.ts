/** 🪨️ Contract: a loose git object that exists here with other bytes than the inbound entry is the same object (the path is its id): the inbound bytes replace it without a conflict record, a kept copy, a `kept` event or a publish back, so a backlog of them costs one blob read each and never fills the conflict ledger.
 * @see ../🛬️materialise/🟦️.ts
 * @see ../⚙️engine/🛬️follow/🦀️.rs */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {deflateSync} from "node:zlib";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../🟦️.ts";

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`loose-framing-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);const at=Date.now()/1000;utimesSync(file,at,at);};
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100};
const options=(name:string,store:string):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:`g1-${name}`,groupId:"g1",codeRoot:code,git:{present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)},...fast} as ReplicaOptionsV1;};
const putBytes=(root:string,path:string,bytes:Buffer):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,bytes);const at=Date.now()/1000;utimesSync(file,at,at);};
const objectOf=(text:string):{path:string;bytes:Buffer}=>{const raw=Buffer.concat([Buffer.from(`blob ${text.length}\0`),Buffer.from(text)]),id=createHash("sha1").update(raw).digest("hex");return {path:`.git/objects/${id.slice(0,2)}/${id.slice(2)}`,bytes:deflateSync(raw,{level:1})};};

test("another zlib framing of a loose object that has a head is the same object and is never published as an edit",async()=>{
 const store=temp("store"),sender=options("sender",store),receiver=options("receiver",store),object=objectOf("framing check object\n");
 put(sender.worktree,"src/a.ts","export const a=1;\n");
 putBytes(sender.worktree,object.path,object.bytes);
 await seedV1(sender);
 const first=await openReplicaV1(sender),second=await openReplicaV1(receiver);
 try{
  await followOnceV1(second);
  expect(readFileSync(join(receiver.worktree,...object.path.split("/")))).toEqual((object.bytes) as never);
  const reframed=Buffer.concat([object.bytes.subarray(0,2),Buffer.from([0,0,0,0xff,0xff]),object.bytes.subarray(2)]);
  putBytes(receiver.worktree,object.path,reframed);
  await publishOnceV1(second);
  await followOnceV1(first);
  expect(readFileSync(join(sender.worktree,...object.path.split("/")))).toEqual((object.bytes) as never);
  expect(second.files.get(object.path)?.bytes).toBe(reframed.length);
 }finally{await closeReplicaV1(first);await closeReplicaV1(second);}
});
