/** 🛡️ Contract (`BaseGuardCase`): the local file is replaced by an inbound put only when its bytes are a version the fleet published; any other content is a local edit, kept, whatever its modification time says.
 * @see ../🛬️materialise/🟦️.ts
 * @see ./🧫️fixtures/🛡️base-guard.json */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../🟦️.ts";

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`guard-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string,ageSeconds=0):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);const at=(Date.now()-ageSeconds*1000)/1000;utimesSync(file,at,at);};
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100};
const options=(name:string,store:string):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:`g1-${name}`,groupId:"g1",codeRoot:code,git:{present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)},...fast} as ReplicaOptionsV1;};

type Fixture=Readonly<{path:string;base:string;newest:string;cases:readonly Readonly<{name:string;disk:string;diskAgeSeconds:number;appliedAgeSeconds:number;published:boolean;neverApplied?:boolean;knownFailure?:string;expect:Readonly<{receiver:string;sender:string;kept:boolean;ledgerLoser?:"disk"|"head";conflict?:boolean}>}>[]}>;
const fixture=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🛡️base-guard.json"),"utf8")) as Fixture;

for(const row of fixture.cases)(row.knownFailure?test.failing:test)(row.knownFailure?`${row.name} (known failure: ${row.knownFailure})`:row.name,async()=>{
 const store=temp("store"),sender=options("sender",store),receiver=options("receiver",store);
 put(sender.worktree,fixture.path,fixture.base);
 await seedV1(sender);
 const first=await openReplicaV1(sender),events:ReplicaEventV1[]=[],second=await openReplicaV1(receiver,event=>events.push(event));
 try{
  if(row.neverApplied!==true){
   await followOnceV1(second);
   expect(readFileSync(join(receiver.worktree,fixture.path),"utf8")).toBe(fixture.base);
  }
  if(row.appliedAgeSeconds>0){const row0=second.files.get(fixture.path)!;second.files.write(second.book.find(fixture.path)!,{...row0,mtimeMs:Date.now()-row.appliedAgeSeconds*1000});}
  put(receiver.worktree,fixture.path,row.disk,row.diskAgeSeconds);
  if(row.published){put(sender.worktree,fixture.path,row.disk);await publishOnceV1(first,undefined,[fixture.path]);}
  put(sender.worktree,fixture.path,fixture.newest);
  await publishOnceV1(first,undefined,[fixture.path]);
  await followOnceV1(second);
  expect(events.some(event=>event.event==="held-back"&&event.path===fixture.path)).toBe(row.expect.kept);
  await publishOnceV1(second);
  await followOnceV1(second);
  await followOnceV1(first);
  expect(readFileSync(join(receiver.worktree,fixture.path),"utf8")).toBe(row.expect.receiver);
  expect(readFileSync(join(sender.worktree,fixture.path),"utf8")).toBe(row.expect.sender);
  if(row.expect.conflict)expect(events.some(event=>event.path===fixture.path&&(event.message??"").includes("Konflikt"))).toBe(true);
  if(row.expect.ledgerLoser!==undefined){
   const sha=createHash("sha256").update(row.expect.ledgerLoser==="head"?fixture.newest:row.disk).digest("hex");
   const ledger=JSON.parse(readFileSync(join(receiver.worktree,".cache","f","conflicts.json"),"utf8")) as {conflicts:{path:string;loserSha256:string;retrievable:boolean}[]};
   expect(ledger.conflicts.filter(record=>record.path===fixture.path&&record.loserSha256===sha&&record.retrievable).length).toBe(1);
   const blobs=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(item=>item.isDirectory()?blobs(join(directory,item.name)):[join(directory,item.name)]);
   expect(existsSync(store)&&blobs(store).some(file=>file.endsWith(sha))).toBe(true);
  }
 }finally{await closeReplicaV1(first);await closeReplicaV1(second);}
});
