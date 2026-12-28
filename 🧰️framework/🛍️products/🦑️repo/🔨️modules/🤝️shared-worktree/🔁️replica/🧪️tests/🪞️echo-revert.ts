import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-echo-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const path="🎣️tiers/🟦️.ts",committed="committed version\n",applied="applied version\n";

async function world(){
 const store=temp("store"),first=temp("a"),second=temp("b"),clock={now:Date.now()},events:ReplicaEventV1[]=[];
 mkdirSync(join(second,".git"),{recursive:true});
 writeFileSync(join(second,".git","HEAD"),"0123456789abcdef0123\n");
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const a=await open(first,"a"),b=await open(second,"b",event=>events.push(event));
 const write=(worktree:string,text:string):void=>{mkdirSync(join(worktree,"🎣️tiers"),{recursive:true});writeFileSync(join(worktree,path),text);clock.now+=1;};
 const settle=async():Promise<void>=>{for(let round=0;round<3;round++){await publishOnceV1(a);await followOnceV1(b);await publishOnceV1(b);await followOnceV1(a);}};
 return {a,b,first,second,clock,events,write,settle};
}

test("a local write of the content an apply just replaced is held back, reported with the Git HEAD and restored to the applied content after the window",async()=>{
 const {a,b,second,first,clock,events,write,settle}=await world();
 try{
  write(first,committed);await settle();
  expect(readFileSync(join(second,path),"utf8")).toBe(committed);
  write(first,applied);await settle();
  expect(readFileSync(join(second,path),"utf8")).toBe(applied);
  const head=b.files.get(path)?.sha256;
  write(second,committed);
  const old=new Date(Date.now()-3_600_000);utimesSync(join(second,path),old,old);
  await publishOnceV1(b);
  expect(b.files.get(path)?.sha256).toBe(head);
  const finding=events.find(event=>event.event==="echo-revert");
  expect(finding?.path).toBe(path);
  expect(finding?.message).toContain("head=0123456789ab");
  expect(finding?.lost).not.toBe(finding?.winner);
  await publishOnceV1(a);await followOnceV1(a);
  expect(readFileSync(join(first,path),"utf8")).toBe(applied);
  clock.now+=b.settings.echoRevertSeconds*1000+1;
  await publishOnceV1(b);
  await followOnceV1(b);
  expect(readFileSync(join(second,path),"utf8")).toBe(applied);
  expect(events.some(event=>event.event==="echo-restored"&&event.path===path)).toBe(true);
  expect(JSON.parse(readFileSync(join(second,".cache/f/pending-restores.json"),"utf8")).rows[path]).toBeUndefined();
  await settle();
  expect(a.files.get(path)?.sha256).toBe(head);
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);

test("a different local edit inside the window and the same revert after the window are published",async()=>{
 const {a,b,second,first,clock,write,settle}=await world();
 try{
  write(first,committed);await settle();
  write(first,applied);await settle();
  write(second,"genuine new edit\n");
  await publishOnceV1(b);
  expect(readFileSync(join(first,path),"utf8")).toBe(applied);
  await settle();
  expect(readFileSync(join(first,path),"utf8")).toBe("genuine new edit\n");
  write(first,committed);await settle();
  write(first,applied);await settle();
  clock.now+=b.settings.echoRevertSeconds*1000+1;
  write(second,committed);
  await settle();
  expect(readFileSync(join(first,path),"utf8")).toBe(committed);
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);

test("a fresh local write of the older content on the machine that applied the head is a deliberate revert and reaches every peer",async()=>{
 const {a,b,second,first,write,settle}=await world();
 try{
  write(first,committed);await settle();
  write(first,applied);await settle();
  expect(readFileSync(join(second,path),"utf8")).toBe(applied);
  write(second,committed);
  const fresh=new Date(Date.now()+5_000);utimesSync(join(second,path),fresh,fresh);
  await publishOnceV1(b);
  await settle();
  expect(readFileSync(join(first,path),"utf8")).toBe(committed);
  expect(readFileSync(join(second,path),"utf8")).toBe(committed);
  expect(a.files.get(path)?.sha256).toBe(b.files.get(path)?.sha256);
 }finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);

test("an edit made after a restore was queued is retained",async()=>{
 const {a,b,second,first,clock,write,settle}=await world();
 try{write(first,committed);await settle();write(first,applied);await settle();write(second,committed);const old=new Date(Date.now()-3_600_000);utimesSync(join(second,path),old,old);await publishOnceV1(b);clock.now+=b.settings.echoRevertSeconds*1000+1;await publishOnceV1(b);write(second,"later edit\n");await followOnceV1(b);expect(readFileSync(join(second,path),"utf8")).toBe("later edit\n");}finally{await closeReplicaV1(a);await closeReplicaV1(b);}
},120_000);
