/** 🧳️ Contract of the change sets between two replicas (protocol 4): the files saved in one window carry one `set` mark, the receiver lands them together or not at all, a missing blob or a conflicting member holds the whole set, a gate veto holds it, an old fleet publishes unmarked. */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaOptionsV1} from "../🟦️.ts";
import {advertiseProtocolV1} from "../📶️protocol/🟦️.ts";
import {blobPathV1} from "../../📒️journal/🟦️.ts";
import {setCountsV1} from "../🧳️change-sets/🚦️gate/🟦️.ts";

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`sets-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const read=(root:string,path:string):string=>readFileSync(join(root,...path.split("/")),"utf8");
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100};
const options=(name:string,store:string):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:`g1-${name}`,groupId:"g1",codeRoot:code,git:{present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)},...fast} as ReplicaOptionsV1;};
const files=["deep/a.txt","deep/b.txt","deep/x/c.txt"];

async function fleet(readerProtocol=4){
 const store=temp("store"),sender=options("sender",store),receiver=options("receiver",store);
 if(readerProtocol<4){const dir=join(store,"v1","origins","g1-receiver");mkdirSync(dir,{recursive:true});writeFileSync(join(dir,"protocol.json"),JSON.stringify({version:1,protocol:readerProtocol}));writeFileSync(join(dir,"attest.json"),"{}");}
 for(const path of files)put(sender.worktree,path,`old ${path}`);
 await seedV1(sender);
 const first=await openReplicaV1(sender),second=await openReplicaV1(receiver);
 await advertiseProtocolV1(store,"g1-sender");if(readerProtocol>=4)await advertiseProtocolV1(store,"g1-receiver");
 await followOnceV1(second);
 return {store,sender,receiver,first,second};
}
const edit=async(world:Awaited<ReturnType<typeof fleet>>,paths=files)=>{for(const path of paths)put(world.sender.worktree,path,`new ${path}`);await publishOnceV1(world.first,undefined,paths);};
function journal(store:string,origin:string):string{return journalOf(store,origin);}
const journalOf=(store:string,origin:string):string=>{const dir=join(store,"v1","origins",origin);const segment=readdirSync(dir).find(name=>/^\d+\.jsonl$/.test(name)||name.includes("seg"));return segment===undefined?"":readdirSync(dir,{recursive:true}).filter(name=>String(name).endsWith(".jsonl")).map(name=>readFileSync(join(dir,String(name)),"utf8")).join("");};

test("the files of one window carry one set mark and land together",async()=>{
 const world=await fleet();
 try{
  await edit(world);
  const marks=journal(world.store,"g1-sender").split("\n").filter(line=>line.includes('"set"')).map(line=>JSON.parse(line) as {path:string;set:{id:string;size:number}}).filter(row=>files.includes(row.path)),last=marks.at(-1)!.set.id,mine=marks.filter(row=>row.set.id===last);
  expect(mine.map(row=>row.path).sort()).toEqual([...files].sort());
  expect(mine.every(row=>row.set.size===3)).toBe(true);
  await followOnceV1(world.second);
  expect(files.map(path=>read(world.receiver.worktree,path))).toEqual(files.map(path=>`new ${path}`));
 }finally{await closeReplicaV1(world.first);await closeReplicaV1(world.second);}
});

test("a missing blob holds the whole set until it arrives",async()=>{
 const world=await fleet();
 try{
  await edit(world);
  const sha=(await import("node:crypto")).createHash("sha256").update("new deep/x/c.txt").digest("hex"),blob=blobPathV1(world.store,sha),saved=readFileSync(blob);
  unlinkSync(blob);
  await followOnceV1(world.second);
  expect(files.map(path=>read(world.receiver.worktree,path))).toEqual(files.map(path=>`old ${path}`));
  mkdirSync(dirname(blob),{recursive:true});writeFileSync(blob,saved);
  await followOnceV1(world.second);
  expect(files.map(path=>read(world.receiver.worktree,path))).toEqual(files.map(path=>`new ${path}`));
 }finally{await closeReplicaV1(world.first);await closeReplicaV1(world.second);}
});

test("a member with an unpublished local edit leaves the set, the edit stays and the others land together",async()=>{
 const world=await fleet();
 try{
  put(world.receiver.worktree,"deep/b.txt","my own edit");
  await edit(world);
  await followOnceV1(world.second);
  expect(read(world.receiver.worktree,"deep/b.txt")).toBe("my own edit");
  expect([read(world.receiver.worktree,"deep/a.txt"),read(world.receiver.worktree,"deep/x/c.txt")]).toEqual(["new deep/a.txt","new deep/x/c.txt"]);
 }finally{await closeReplicaV1(world.first);await closeReplicaV1(world.second);}
});

test("a veto record of the gate holds a complete set and a pass releases it",async()=>{
 const world=await fleet();
 try{
  await edit(world);
  const marked=journal(world.store,"g1-sender").split("\n").filter(line=>line.includes('"set"')).at(-1)!,id=(JSON.parse(marked) as {set:{id:string}}).set.id,gate=join(world.receiver.worktree,".cache","f","gates","sets",`${id}.json`);
  mkdirSync(dirname(gate),{recursive:true});writeFileSync(gate,JSON.stringify({version:1,id,verdict:"veto",reason:"does not compile",atMs:Date.now()}));
  await followOnceV1(world.second);
  expect(read(world.receiver.worktree,"deep/a.txt")).toBe("old deep/a.txt");
  writeFileSync(gate,JSON.stringify({version:1,id,verdict:"pass",reason:"",atMs:Date.now()}));
  await followOnceV1(world.second);
  expect(read(world.receiver.worktree,"deep/a.txt")).toBe("new deep/a.txt");
 }finally{await closeReplicaV1(world.first);await closeReplicaV1(world.second);}
});

test("a fleet that reads protocol 3 gets unmarked events",async()=>{
 const world=await fleet(3);
 try{
  const before=journal(world.store,"g1-sender").split("\n").filter(line=>line.includes('"set"')).length;
  await edit(world);
  expect(journal(world.store,"g1-sender").split("\n").filter(line=>line.includes('"set"')).length).toBe(before);
 }finally{await closeReplicaV1(world.first);await closeReplicaV1(world.second);}
});

test("deletes are members of a set: the files deleted in one window disappear together",async()=>{
 const world=await fleet();
 try{
  unlinkSync(join(world.sender.worktree,"deep","a.txt"));unlinkSync(join(world.sender.worktree,"deep","b.txt"));
  await publishOnceV1(world.first,undefined,files);
  const marks=journal(world.store,"g1-sender").split("\n").filter(line=>line.includes('"set"')).map(line=>JSON.parse(line) as {path:string;operation:string;set:{id:string;size:number}}).filter(row=>row.operation==="delete");
  expect(marks.map(row=>row.path).sort()).toEqual([files[0]!,files[1]!]);
  expect(marks.every(row=>row.set.size===2)).toBe(true);
  await followOnceV1(world.second);
  expect(() => read(world.receiver.worktree,files[0]!)).toThrow();
  expect(() => read(world.receiver.worktree,files[1]!)).toThrow();
  expect(read(world.receiver.worktree,files[2]!)).toBe(`old ${files[2]}`);
 }finally{await closeReplicaV1(world.first);await closeReplicaV1(world.second);}
});

test("a rename is one set: the delete of the old path and the put of the new path of one window land together",async()=>{
 const world=await fleet();
 try{
  unlinkSync(join(world.sender.worktree,"deep","a.txt"));put(world.sender.worktree,"deep/renamed.txt","old deep/a.txt");
  await publishOnceV1(world.first,undefined,[...files,"deep/renamed.txt"]);
  const marks=journal(world.store,"g1-sender").split("\n").filter(line=>line.includes('"set"')).map(line=>JSON.parse(line) as {path:string;operation:string;set:{id:string;size:number}}).filter(row=>row.path==="deep/a.txt"&&row.operation==="delete"||row.path==="deep/renamed.txt");
  expect(marks.map(row=>row.operation).sort()).toEqual(["delete","put"]);
  expect(new Set(marks.map(row=>row.set.id)).size).toBe(1);
  expect(marks.every(row=>row.set.size===2)).toBe(true);
  await followOnceV1(world.second);
  expect(() => read(world.receiver.worktree,"deep/a.txt")).toThrow();
  expect(read(world.receiver.worktree,"deep/renamed.txt")).toBe("old deep/a.txt");
 }finally{await closeReplicaV1(world.first);await closeReplicaV1(world.second);}
});

test("a set that does not fit the volume stays whole until there is room",async()=>{
 let free=1024,clock=Date.now();
 const store=temp("store-room"),sender=options("sender-room",store),receiver={...options("receiver-room",store),space:async()=>({free,total:2**40}),now:()=>clock} as ReplicaOptionsV1;
 for(const path of files)put(sender.worktree,path,`old ${path}`);
 await seedV1(sender);
 const first=await openReplicaV1(sender),second=await openReplicaV1(receiver);
 try{
  await advertiseProtocolV1(store,"g1-sender");await advertiseProtocolV1(store,"g1-receiver");
  for(const path of files)put(sender.worktree,path,`new ${path}`);
  await publishOnceV1(first,undefined,files);
  await followOnceV1(second);
  expect(files.every(path=>{try{read(receiver.worktree,path);return false;}catch{return true;}})).toBe(true);
  free=2**40;clock+=10_000;
  await followOnceV1(second);
  expect(files.map(path=>read(receiver.worktree,path))).toEqual(files.map(path=>`new ${path}`));
 }finally{await closeReplicaV1(first);await closeReplicaV1(second);}
});

test("the daemon progress counts the open sets by condition: waiting for a blob, held by a veto, none once applied",async()=>{
 const world=await fleet();
 try{
  expect(setCountsV1(world.second)).toEqual({open:0,waiting:0,staging:0,held:0});
  await edit(world);
  const sha=(await import("node:crypto")).createHash("sha256").update("new deep/x/c.txt").digest("hex"),blob=blobPathV1(world.store,sha),saved=readFileSync(blob);
  unlinkSync(blob);
  await followOnceV1(world.second);
  expect(setCountsV1(world.second)).toEqual({open:1,waiting:1,staging:0,held:0});
  mkdirSync(dirname(blob),{recursive:true});writeFileSync(blob,saved);
  const marked=journal(world.store,"g1-sender").split("\n").filter(line=>line.includes('"set"')).at(-1)!,id=(JSON.parse(marked) as {set:{id:string}}).set.id,gate=join(world.receiver.worktree,".cache","f","gates","sets",`${id}.json`);
  mkdirSync(dirname(gate),{recursive:true});writeFileSync(gate,JSON.stringify({version:1,id,verdict:"veto",reason:"does not compile",atMs:Date.now()}));
  await followOnceV1(world.second);
  expect(setCountsV1(world.second)).toEqual({open:1,waiting:0,staging:0,held:1});
  writeFileSync(gate,JSON.stringify({version:1,id,verdict:"pass",reason:"",atMs:Date.now()}));
  await followOnceV1(world.second);
  expect(setCountsV1(world.second)).toEqual({open:0,waiting:0,staging:0,held:0});
 }finally{await closeReplicaV1(world.first);await closeReplicaV1(world.second);}
});
