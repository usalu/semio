/** 🧓️ Contract: a local write whose file was last written long before the fleet content it builds on is judged by the continuity of the replica. In a running replica that applied the head in this run the content decides, not the stamp: the write goes out with the head as its base and the replaced head is recorded in the conflict ledger with its bytes retrievable from the store (twin of the running-replica tests of `⚙️engine/🧪️tests/🦀️.rs`). After a resume (a restart, a snapshot jump, a half-applied tree or an old checkout) the same write is a stale copy and never published: the replica keeps the stale bytes under `lost/`, raises a `stale-base-write` finding and applies the fleet content over the disk; a write after the base and a stale-looking write of a path without a base publish as before.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `StaleBasePolicy` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {blobPathV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,markResumedV1,openReplicaV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1,publishedBeforeV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-stale-base-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const path="🎣️tiers/notes.txt",committed="committed version\n",applied="applied version\n",evening="work of the evening before, never published\n";
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const ledgerOf=(tree:string):{path:string;loserSha256:string;retrievable:boolean}[]=>{const file=join(tree,".cache","f","conflicts.json");return existsSync(file)?(JSON.parse(readFileSync(file,"utf8")) as {conflicts:{path:string;loserSha256:string;retrievable:boolean}[]}).conflicts:[];};
const putsOf=(store:string,origin:string):{sha256:string;base:string|null}[]=>{const dir=join(store,"v1","origins",origin);return readdirSync(dir,{recursive:true}).filter(name=>String(name).endsWith(".jsonl")).flatMap(name=>readFileSync(join(dir,String(name)),"utf8").split("\n")).filter(line=>line!=="").map(line=>JSON.parse(line) as {hlc:string;path:string;operation:string;sha256:string;base?:string|null}).filter(row=>row.path===path&&row.operation==="put").sort((left,right)=>left.hlc<right.hlc?-1:1).map(row=>({sha256:row.sha256,base:row.base??null}));};

async function world(){
 const store=temp("store"),first=temp("a"),second=temp("b"),clock={now:Date.now()},events:ReplicaEventV1[]=[];
 mkdirSync(join(second,".git"),{recursive:true});
 writeFileSync(join(second,".git","HEAD"),"0123456789abcdef0123\n");
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const replicas={a:await open(first,"a"),b:await open(second,"b",event=>events.push(event))};
 const write=(worktree:string,text:string):void=>{mkdirSync(join(worktree,"🎣️tiers"),{recursive:true});writeFileSync(join(worktree,path),text);clock.now+=1;};
 const settle=async():Promise<void>=>{for(let round=0;round<3;round++){await publishOnceV1(replicas.a);await followOnceV1(replicas.b);await publishOnceV1(replicas.b);await followOnceV1(replicas.a);}};
 const resume=async():Promise<void>=>{await closeReplicaV1(replicas.b);replicas.b=await open(second,"b",event=>events.push(event));markResumedV1(replicas.b);};
 const stale=(text:string,ageMs:number):void=>{clock.now+=600_000;writeFileSync(join(second,path),text);const long=new Date(Date.now()-ageMs);utimesSync(join(second,path),long,long);};
 const close=async():Promise<void>=>{await closeReplicaV1(replicas.a);await closeReplicaV1(replicas.b);};
 write(first,committed);await settle();
 write(first,applied);await settle();
 expect(readFileSync(join(second,path),"utf8")).toBe(applied);
 return {store,replicas,first,second,events,settle,resume,stale,close};
}

for(const [label,text,age] of [["the previous fleet version, an hour",committed,3_600_000],["new work, an hour",evening,3_600_000],["new work, forty days",evening,3_456_000_000]] as const){
 test(`${label} before its base, written in a running replica, goes out with the head as its base and the replaced head is recorded and retrievable`,async()=>{
  const w=await world();
  try{
   w.stale(text,age);
   expect((await publishOnceV1(w.replicas.b)).published).toBe(1);
   expect(putsOf(w.store,"b").at(-1)).toEqual({sha256:sha(text),base:sha(applied)});
   expect(ledgerOf(w.second).filter(row=>row.path===path&&row.loserSha256===sha(applied)&&row.retrievable).length).toBe(1);
   expect(readFileSync(blobPathV1(w.store,sha(applied)),"utf8")).toBe(applied);
   expect(w.events.some(event=>event.event==="stale-base-write")).toBe(false);
   await w.settle();
   expect(readFileSync(join(w.first,path),"utf8")).toBe(text);
  }finally{await w.close();}
 },120_000);
 test(`${label} before its base, found after a resume, is a stale copy: it is not published, is kept in lost and the head is applied over it`,async()=>{
  const w=await world();
  try{
   const head=w.replicas.b.files.get(path)?.sha256,before=w.replicas.b.files.get(path)?.hlc;
   await w.resume();
   w.stale(text,age);
   expect((await publishOnceV1(w.replicas.b)).published).toBe(0);
   expect(w.replicas.b.files.get(path)?.sha256).toBe(head);
   const finding=w.events.find(event=>event.event==="stale-base-write");
   expect(finding?.path).toBe(path);
   expect(finding?.hlc).toBe(before);
   expect(finding?.loser).not.toBe(head);
   await followOnceV1(w.replicas.b);
   expect(readFileSync(join(w.second,path),"utf8")).toBe(applied);
   await w.settle();
   expect(readFileSync(join(w.first,path),"utf8")).toBe(applied);
   expect(w.replicas.a.files.get(path)?.sha256).toBe(head);
  }finally{await w.close();}
 },120_000);
}

test("only bytes that the fleet published before can be a stale copy: published bytes are found in the store, new work is not",async()=>{
 const w=await world();
 try{
  expect(publishedBeforeV1(w.replicas.b,sha(committed))).toBe(true);
  expect(publishedBeforeV1(w.replicas.b,sha(applied))).toBe(true);
  expect(publishedBeforeV1(w.replicas.b,sha(evening))).toBe(false);
 }finally{await w.close();}
},120_000);

test("a different write after the base is a genuine edit and publishes",async()=>{
 const w=await world();
 try{
  writeFileSync(join(w.second,path),"genuine new edit\n");
  await w.settle();
  expect(readFileSync(join(w.first,path),"utf8")).toBe("genuine new edit\n");
 }finally{await w.close();}
},120_000);
