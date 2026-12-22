/** 🔖️ Contract of the `unverified` flag of a register row (twin of the `🔖️ register-flag` scenarios of `⚙️engine/🧪️tests/🦀️.rs`): a row adopted by a keep or a join is unverified until the disk matched it, an edit over a head always names that head as its base (an unverified row too, never none), a row of the shared apply (puts of a change set) is verified by its own stamp, the delete rows of a change set carry no content to verify and are unverified, and a publish verifies the row again.
 * @see ../../💾️state/🧬️schema/🔣️.json `Entry.unverified` */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,unlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createHash} from "node:crypto";
import {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaOptionsV1,type ReplicaV1} from "../🟦️.ts";

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`register-flag-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100};
const options=(name:string,store:string):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:`g1-${name}`,groupId:"g1",codeRoot:code,git:{present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)},...fast} as ReplicaOptionsV1;};
const flag=(replica:ReplicaV1,path:string):boolean|undefined=>{const row=replica.files.get(path);return row===undefined?undefined:row.unverified===true;};
const journal=(store:string,origin:string):string=>{const dir=join(store,"v1","origins",origin);return readdirSync(dir,{recursive:true}).filter(name=>String(name).endsWith(".jsonl")).map(name=>readFileSync(join(dir,String(name)),"utf8")).join("");};
const basesOf=(store:string,origin:string,path:string):(string|null)[]=>journal(store,origin).split("\n").filter(line=>line!=="").map(line=>JSON.parse(line) as {hlc:string;path:string;operation:string;base?:string|null}).filter(row=>row.path===path&&row.operation==="put").sort((left,right)=>left.hlc<right.hlc?-1:1).map(row=>row.base??null);
const members=["s/one.txt","s/two.txt"];
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const ledgerOf=(tree:string):{path:string;loserSha256:string;retrievable:boolean}[]=>{const file=join(tree,".cache","f","conflicts.json");return existsSync(file)?(JSON.parse(readFileSync(file,"utf8")) as {conflicts:{path:string;loserSha256:string;retrievable:boolean}[]}).conflicts:[];};

async function fleet(){
 const store=temp("store"),sender=options("sender",store),receiver=options("receiver",store);
 for(const path of members)put(sender.worktree,path,`old ${path}`);
 await seedV1(sender);
 const first=await openReplicaV1(sender),second=await openReplicaV1(receiver);
 await followOnceV1(second);
 return {store,sender,receiver,first,second};
}
const close=async(world:Awaited<ReturnType<typeof fleet>>):Promise<void>=>{await closeReplicaV1(world.first);await closeReplicaV1(world.second);};

test("a published row keeps its base, an edit over an unverified row publishes the head as its base, never none, and the publish verifies the row again",async()=>{
 const world=await fleet(),path="s/one.txt";
 try{
  put(world.sender.worktree,path,"two");await publishOnceV1(world.first,undefined,[path]);
  expect(basesOf(world.store,"g1-sender",path).length).toBe(2);
  expect(basesOf(world.store,"g1-sender",path)[1]).not.toBeNull();
  expect(flag(world.first,path)).toBe(false);
  world.first.files.write(world.first.book.find(path)!,{...world.first.files.get(path)!,unverified:true as const});
  expect(flag(world.first,path)).toBe(true);
  put(world.sender.worktree,path,"three");await publishOnceV1(world.first,undefined,[path]);
  expect(basesOf(world.store,"g1-sender",path)[2]).toBe(sha("two"));
  expect(flag(world.first,path)).toBe(false);
 }finally{await close(world);}
});

test("a kept local edit written after the apply goes on top in the same turn with the head as its base, records the replaced head and leaves a verified row",async()=>{
 const world=await fleet(),path="s/one.txt";
 try{
  put(world.sender.worktree,path,"from the sender");await publishOnceV1(world.first,undefined,[path]);
  put(world.receiver.worktree,path,"my own edit");utimesSync(join(world.receiver.worktree,...path.split("/")),new Date(Date.now()+5000),new Date(Date.now()+5000));
  expect(await followOnceV1(world.second)).toMatchObject({kept:1});
  expect(basesOf(world.store,"g1-receiver",path)).toEqual([sha("from the sender")]);
  expect(ledgerOf(world.receiver.worktree).filter(row=>row.path===path&&row.loserSha256===sha("from the sender")&&row.retrievable).length).toBe(1);
  expect(flag(world.second,path)).toBe(false);
 }finally{await close(world);}
});

test("the puts of a change set land as verified rows and its deletes as unverified rows",async()=>{
 const world=await fleet();
 try{
  for(const path of members)put(world.sender.worktree,path,`new ${path}`);
  await publishOnceV1(world.first,undefined,members);
  await followOnceV1(world.second);
  expect(members.map(path=>flag(world.second,path))).toEqual([false,false]);
  for(const path of members)unlinkSync(join(world.sender.worktree,...path.split("/")));
  await publishOnceV1(world.first,undefined,members);
  await followOnceV1(world.second);
  expect(members.map(path=>world.second.files.get(path)?.operation)).toEqual(["delete","delete"]);
  expect(members.map(path=>flag(world.second,path))).toEqual([true,true]);
 }finally{await close(world);}
});

test("a join adopts the files whose bytes match as verified rows and the deletes of its own absent files as unverified rows",async()=>{
 const store=temp("store"),sender=options("sender",store),joiner=options("joiner",store);
 put(sender.worktree,"same.txt","same");put(sender.worktree,"gone.txt","gone");
 await seedV1(sender);
 const first=await openReplicaV1(sender);
 try{
  unlinkSync(join(sender.worktree,"gone.txt"));await publishOnceV1(first,undefined,["gone.txt"]);
  put(joiner.worktree,"same.txt","same");
  Bun.spawnSync(["git","init","-q","-b","main"],{cwd:joiner.worktree});
  await joinV1(joiner);
  const second=await openReplicaV1(joiner);
  try{
   expect(flag(second,"same.txt")).toBe(false);
   expect(second.files.get("gone.txt")?.operation).toBe("delete");
   expect(flag(second,"gone.txt")).toBe(true);
  }finally{await closeReplicaV1(second);}
 }finally{await closeReplicaV1(first);}
});
