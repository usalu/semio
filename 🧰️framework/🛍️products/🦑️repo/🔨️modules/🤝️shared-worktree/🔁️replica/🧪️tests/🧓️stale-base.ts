import {createHash} from "node:crypto";
/** 🧓️ Contract: a local write whose file was last written long before the fleet content it builds on (a stale copy kept by a snapshot jump, a half-applied tree or an old checkout) is never published: the replica keeps the stale bytes under `lost/`, raises a `stale-base-write` finding and applies the fleet content over the disk; a write after the base and a stale-looking write of a path without a base publish as before.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `StaleBasePolicy` */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1,publishedBeforeV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-stale-base-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const path="🎣️tiers/notes.txt",committed="committed version\n",applied="applied version\n";

async function world(){
 const store=temp("store"),first=temp("a"),second=temp("b"),clock={now:Date.now()},events:ReplicaEventV1[]=[];
 mkdirSync(join(second,".git"),{recursive:true});
 writeFileSync(join(second,".git","HEAD"),"0123456789abcdef0123\n");
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const a=await open(first,"a"),b=await open(second,"b",event=>events.push(event));
 const write=(worktree:string,text:string):void=>{mkdirSync(join(worktree,"🎣️tiers"),{recursive:true});writeFileSync(join(worktree,path),text);clock.now+=1;};
 const settle=async():Promise<void>=>{for(let round=0;round<3;round++){await publishOnceV1(a);await followOnceV1(b);await publishOnceV1(b);await followOnceV1(a);}};
 return {a,b,first,second,clock,events,write,settle};
}

test("a file written long before its base is not published, is kept in lost and is overwritten by the fleet content",async()=>{
 const {a,b,second,first,clock,events,write,settle}=await world();
 try{
  write(first,committed);await settle();
  write(first,applied);await settle();
  expect(readFileSync(join(second,path),"utf8")).toBe(applied);
  const head=b.files.get(path)?.sha256,before=b.files.get(path)?.hlc;
  clock.now+=600_000;
  writeFileSync(join(second,path),committed);
  const long=new Date(Date.now()-3_600_000);utimesSync(join(second,path),long,long);
  const result=await publishOnceV1(b);
  expect(result.published).toBe(0);
  expect(b.files.get(path)?.sha256).toBe(head);
  const finding=events.find(event=>event.event==="stale-base-write");
  expect(finding?.path).toBe(path);
  expect(finding?.hlc).toBe(before);
  expect(finding?.loser).not.toBe(head);
  await followOnceV1(b);
  expect(readFileSync(join(second,path),"utf8")).toBe(applied);
  await settle();
  expect(readFileSync(join(first,path),"utf8")).toBe(applied);
  expect(a.files.get(path)?.sha256).toBe(head);
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);

test("only bytes that the fleet published before can be a stale copy: published bytes are found in the store, new work is not",async()=>{
 const {a,b,second,first,write,settle}=await world();
 try{
  write(first,committed);await settle();
  write(first,applied);await settle();
  const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
  expect(publishedBeforeV1(b,sha(committed))).toBe(true);
  expect(publishedBeforeV1(b,sha(applied))).toBe(true);
  expect(publishedBeforeV1(b,sha("work of the evening before, never published\n"))).toBe(false);
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);

for(const [label,age] of [["an hour",3_600_000],["forty days",3_456_000_000]] as const)test(`a file written ${label} before its base is a stale copy even when the fleet never published its bytes: it is not published and the head is applied over it`,async()=>{
 const {a,b,second,first,clock,events,write,settle}=await world();
 try{
  write(first,committed);await settle();
  write(first,applied);await settle();
  const head=b.files.get(path)?.sha256;
  clock.now+=600_000;
  writeFileSync(join(second,path),"work of the evening before, never published\n");
  const long=new Date(Date.now()-age);utimesSync(join(second,path),long,long);
  expect((await publishOnceV1(b)).published).toBe(0);
  expect(events.find(event=>event.event==="stale-base-write")?.path).toBe(path);
  expect(b.files.get(path)?.sha256).toBe(head);
  await followOnceV1(b);
  expect(readFileSync(join(second,path),"utf8")).toBe(applied);
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);

test("a different write after the base is a genuine edit and publishes",async()=>{
 const {a,b,second,first,write,settle}=await world();
 try{
  write(first,committed);await settle();
  write(first,applied);await settle();
  write(second,"genuine new edit\n");
  await settle();
  expect(readFileSync(join(first,path),"utf8")).toBe("genuine new edit\n");
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);
