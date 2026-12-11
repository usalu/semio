import {afterAll,expect,test} from "bun:test";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,statSync,symlinkSync,writeFileSync,chmodSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readEventsV1} from "../../../📒️journal/🟦️.ts";
import {readHealthV1,writeHealthV1} from "../../../🛡️resilience/🟦️.ts";
import {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaV1} from "../../🟦️.ts";
import {DELETE_BREAKER_POLICY_V1,DELETE_TRASH_RETENTION_MILLISECONDS_V1,writeDeleteConfirmV1,type DeleteIntentV1} from "../🟦️.ts";
import {listDeleteBatchesV1,pruneDeleteBatchesV1,readDeleteBatchV1,trashHashesV1,writeDeleteIntentV1} from "../🗑️ledger/🟦️.ts";
import {restoreDeletedV1} from "../../↩️undo/🟦️.ts";
import {deleteFindingsV1,liftPublishPauseV1,quarantinePathV1} from "../🔗️replica/🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`delete-breaker-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});},120_000);
const options=(store:string,name:string)=>({worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0});
const limit=DELETE_BREAKER_POLICY_V1.maximumDeletes;
const fill=(root:string,count:number):string[]=>{
 const paths=Array.from({length:count},(_,index)=>`bulk/${index}.txt`);
 for(const path of paths){const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,path);}
 return paths;
};
const survivors=(root:string,count:number=30):void=>{for(let index=0;index<count;index++){const file=join(root,"keep",`${index}.txt`);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,`keep ${index}`);}};
const states=(replica:ReplicaV1,paths:readonly string[],operation:string):number=>paths.filter(path=>replica.files.get(path)?.operation===operation).length;

test("an origin that deletes more than the policy allows within the window pauses publication, tells health in both languages and publishes after the explicit confirmation, every delete carrying its entry kind",async()=>{
 const store=temp("store"),a=options(store,"a");
 await seedV1(a);
 const replica=await openReplicaV1(a);
 try{
  const paths=fill(a.worktree,limit+100);survivors(a.worktree);
  writeFileSync(join(a.worktree,"tool.sh"),"#!/bin/sh\n");chmodSync(join(a.worktree,"tool.sh"),0o755);
  await publishOnceV1(replica);
  expect(states(replica,paths,"put")).toBe(paths.length);
  rmSync(join(a.worktree,"bulk"),{recursive:true,force:true});rmSync(join(a.worktree,"tool.sh"));
  const paused=await publishOnceV1(replica);
  expect(paused.deleted).toBe(0);
  expect(states(replica,paths,"put")).toBe(paths.length);
  const [finding]=deleteFindingsV1(replica);
  expect(finding).toMatchObject({kind:"publish-paused",origin:"a",reason:"rate",count:paths.length+1});
  expect(finding!.en).toContain("confirm");expect(finding!.de).toContain("Löschung");
  await writeHealthV1(a.worktree,{version:1,wallMs:Date.now(),pid:process.pid,code:"0".repeat(64),store:"ok",storeSinceMs:0,pending:null,failures:[],trust:{scope:"shared-source",verifiedMs:null,lostMs:null,lostKind:null},findings:deleteFindingsV1(replica)});
  expect((await readHealthV1(a.worktree))?.findings?.[0]?.kind).toBe("publish-paused");
  expect(await liftPublishPauseV1(replica)).toBe(false);
  await writeDeleteConfirmV1(replica.paths.directory,{version:1,wallMs:Date.now(),scope:"publish",decision:"confirm",count:finding!.count});
  expect(await liftPublishPauseV1(replica)).toBe(true);
  expect(deleteFindingsV1(replica)).toEqual([]);
  const done=await publishOnceV1(replica);
  expect(done.deleted).toBe(paths.length+1);
  const {events}=await readEventsV1(store,"a",undefined);
  const deletes=events.filter(event=>event.operation==="delete");
  expect(deletes.length).toBe(paths.length+1);
  expect(deletes.find(event=>event.path==="tool.sh")).toMatchObject({kind:"file",executable:true});
  expect(deletes.find(event=>event.path==="bulk/0.txt")).toMatchObject({kind:"file",executable:false});
  expect(events.filter(event=>event.operation==="put").every(event=>event.kind==="file")).toBe(true);
 }finally{await closeReplicaV1(replica);}
},120_000);

test("the delete of a root manifest pauses at once, and a symbolic link is deleted as a link with its target",async()=>{
 const store=temp("store"),a=options(store,"a");
 await seedV1(a);
 const replica=await openReplicaV1(a);
 try{
  writeFileSync(join(a.worktree,"AGENTS.md"),"rules\n");
  symlinkSync("AGENTS.md",join(a.worktree,"CLAUDE.md"));
  writeFileSync(join(a.worktree,"other.txt"),"x");
  await publishOnceV1(replica);
  expect(replica.files.get("CLAUDE.md")?.operation).toBe("link");
  rmSync(join(a.worktree,"other.txt"));
  expect((await publishOnceV1(replica)).deleted).toBe(1);
  rmSync(join(a.worktree,"CLAUDE.md"));
  expect((await publishOnceV1(replica)).deleted).toBe(0);
  const [finding]=deleteFindingsV1(replica);
  expect(finding).toMatchObject({kind:"publish-paused",reason:"root",count:1,sample:["CLAUDE.md"]});
  await writeDeleteConfirmV1(replica.paths.directory,{version:1,wallMs:Date.now(),scope:"publish",decision:"confirm",count:1});
  expect((await publishOnceV1(replica)).deleted).toBe(1);
  const {events}=await readEventsV1(store,"a",undefined);
  expect(events.find(event=>event.operation==="delete"&&event.path==="CLAUDE.md")).toMatchObject({kind:"link",target:"AGENTS.md",base:null});
 }finally{await closeReplicaV1(replica);}
},120_000);

test("a peer quarantines a burst of deletes instead of applying it, keeps the files, and applies or drops the burst only after the operator's answer",async()=>{
 for(const decision of ["confirm","discard"] as const){
  const store=temp("store"),a=options(store,"a"),b=options(store,"b");
  await seedV1(a);await joinV1(b);
  const first=await openReplicaV1(a),second=await openReplicaV1(b);
  try{
   const paths=fill(a.worktree,limit+100);survivors(a.worktree);
   await publishOnceV1(first);
   await followOnceV1(second);
   expect(existsSync(join(b.worktree,"bulk","7.txt"))).toBe(true);
   rmSync(join(a.worktree,"bulk"),{recursive:true,force:true});
   await publishOnceV1(first);
   await writeDeleteConfirmV1(first.paths.directory,{version:1,wallMs:Date.now(),scope:"publish",decision:"confirm",count:paths.length});
   expect((await publishOnceV1(first)).deleted).toBe(paths.length);
   await followOnceV1(second);await followOnceV1(second);
   expect(existsSync(join(b.worktree,"bulk","7.txt"))).toBe(true);
   const [finding]=deleteFindingsV1(second);
   expect(finding).toMatchObject({kind:"apply-quarantined",origin:"a",reason:"rate",count:paths.length});
   expect(readFileSync(quarantinePathV1(second,"a"),"utf8").trim().split("\n").length).toBe(paths.length);
   await writeDeleteConfirmV1(second.paths.directory,{version:1,wallMs:Date.now(),scope:"origin",origin:"a",decision,count:paths.length});
   await followOnceV1(second);
   expect(deleteFindingsV1(second)).toEqual([]);
   expect(existsSync(quarantinePathV1(second,"a"))).toBe(false);
   expect(existsSync(join(b.worktree,"bulk","7.txt"))).toBe(decision==="discard");
  }finally{await closeReplicaV1(first);await closeReplicaV1(second);}
 }
},240_000);

test("a few deletes below the policy pass without a pause and a link keeps its entry on the peer",async()=>{
 const store=temp("store"),a=options(store,"a"),b=options(store,"b");
 await seedV1(a);await joinV1(b);
 const first=await openReplicaV1(a),second=await openReplicaV1(b);
 try{
  writeFileSync(join(a.worktree,"one.txt"),"1");writeFileSync(join(a.worktree,"two.txt"),"2");symlinkSync("one.txt",join(a.worktree,"alias"));
  await publishOnceV1(first);await followOnceV1(second);
  expect(lstatSync(join(b.worktree,"alias")).isSymbolicLink()&&readlinkSync(join(b.worktree,"alias"))).toBe("one.txt");
  rmSync(join(a.worktree,"two.txt"));rmSync(join(a.worktree,"alias"));
  expect((await publishOnceV1(first)).deleted).toBe(2);
  await followOnceV1(second);
  expect(existsSync(join(b.worktree,"two.txt"))||existsSync(join(b.worktree,"alias"))).toBe(false);
  expect(deleteFindingsV1(first).concat(deleteFindingsV1(second))).toEqual([]);
 }finally{await closeReplicaV1(first);await closeReplicaV1(second);}
},120_000);

const tree=(root:string,name:string,count:number):string[]=>{
 const paths=Array.from({length:count},(_,index)=>`${name}/${index}.txt`);
 for(const path of paths){const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,`${path} content`);}
 return paths;
};

test("a delete of more than the share of a directory pauses below the absolute rate, and the same delete with a declared intent publishes with an audit record that names it",async()=>{
 const store=temp("store"),a=options(store,"a");
 await seedV1(a);
 const replica=await openReplicaV1(a);
 try{
  const gone=tree(a.worktree,"src/a",300);tree(a.worktree,"src/b",100);survivors(a.worktree);
  await publishOnceV1(replica);
  rmSync(join(a.worktree,"src","a"),{recursive:true,force:true});
  expect((await publishOnceV1(replica)).deleted).toBe(0);
  const [finding]=deleteFindingsV1(replica);
  expect(finding).toMatchObject({kind:"publish-paused",reason:"share",count:300});
  expect(finding!.en).toContain("30%");expect(finding!.de).toContain("30 %");
  expect(await listDeleteBatchesV1(store,0)).toEqual([]);
  const intent:DeleteIntentV1={version:1,id:"intent-test-src-a",origin:"a",prefix:"src/a",maximum:300,wallMs:Date.now(),untilMs:Date.now()+3_600_000,reason:"retire src/a",agent:"lane-db"};
  await writeDeleteIntentV1(store,intent);await new Promise(done=>setTimeout(done,1100));
  await writeDeleteConfirmV1(replica.paths.directory,{version:1,wallMs:Date.now(),scope:"publish",decision:"confirm",count:0});
  expect(await liftPublishPauseV1(replica)).toBe(true);
  expect((await publishOnceV1(replica)).deleted).toBe(300);
  const [batch]=await listDeleteBatchesV1(store,0);
  expect(batch).toMatchObject({origin:"a",count:300,intent:"intent-test-src-a",process:"lane-db"});
  expect(batch!.sample).toEqual([...gone].sort().slice(0,5));
  expect((await readDeleteBatchV1(store,"a",batch!.id))!.rows.length).toBe(300);
 }finally{await closeReplicaV1(replica);}
},120_000);

test("a declared intent lets a large refactor through at once and a delete beyond its budget is still judged",async()=>{
 const store=temp("store"),a=options(store,"a");
 await seedV1(a);
 await writeDeleteIntentV1(store,{version:1,id:"intent-refactor-1",origin:"a",prefix:"src/a",maximum:1200,wallMs:Date.now(),untilMs:Date.now()+3_600_000,reason:"retire src/a"});
 const replica=await openReplicaV1(a);
 try{
  tree(a.worktree,"src/a",limit+200);tree(a.worktree,"src/b",100);survivors(a.worktree);
  await publishOnceV1(replica);
  rmSync(join(a.worktree,"src","a"),{recursive:true,force:true});
  expect((await publishOnceV1(replica)).deleted).toBe(limit+200);
  expect(deleteFindingsV1(replica)).toEqual([]);
  const [batch]=await listDeleteBatchesV1(store,0);
  expect(batch).toMatchObject({count:limit+200,intent:"intent-refactor-1"});
 }finally{await closeReplicaV1(replica);}
},120_000);

test("an emptied or unmounted worktree is a local fault: not one delete is published, no confirmation or intent releases it, and it ends when the files are back",async()=>{
 const store=temp("store"),a=options(store,"a");
 await seedV1(a);
 const replica=await openReplicaV1(a);
 try{
  const paths=tree(a.worktree,"all",80);
  await publishOnceV1(replica);
  await writeDeleteIntentV1(store,{version:1,id:"intent-everything",origin:"a",prefix:"all",maximum:1000,wallMs:Date.now(),untilMs:Date.now()+3_600_000,reason:"nothing"});
  rmSync(join(a.worktree,"all"),{recursive:true,force:true});
  expect((await publishOnceV1(replica)).deleted).toBe(0);
  const [finding]=deleteFindingsV1(replica);
  expect(finding).toMatchObject({kind:"root-vacant",reason:"vacant",count:80});
  expect(finding!.en).toContain("NOT published");expect(finding!.de).toContain("NICHT veröffentlicht");
  await writeDeleteConfirmV1(replica.paths.directory,{version:1,wallMs:Date.now(),scope:"publish",decision:"confirm",count:80});
  expect((await publishOnceV1(replica)).deleted).toBe(0);
  expect(states(replica,paths,"put")).toBe(paths.length);
  expect((await readEventsV1(store,"a",undefined)).events.filter(event=>event.operation==="delete")).toEqual([]);
  expect(await listDeleteBatchesV1(store,0)).toEqual([]);
  tree(a.worktree,"all",80);
  await publishOnceV1(replica);
  expect(deleteFindingsV1(replica)).toEqual([]);
 }finally{await closeReplicaV1(replica);}
},120_000);

test("a peer applies a burst that deletes a large share of a directory below the absolute rate (a crate split must never latch the fleet), with or without the intent of the origin",async()=>{
 for(const intended of [false,true]){
  const store=temp("store"),a=options(store,"a"),b=options(store,"b");
  await seedV1(a);await joinV1(b);
  const first=await openReplicaV1(a),second=await openReplicaV1(b);
  try{
   const gone=tree(a.worktree,"src/a",300);tree(a.worktree,"src/b",100);survivors(a.worktree);
   await publishOnceV1(first);await followOnceV1(second);
   expect(existsSync(join(b.worktree,"src","a","7.txt"))).toBe(true);
   rmSync(join(a.worktree,"src","a"),{recursive:true,force:true});
   if(intended)await writeDeleteIntentV1(store,{version:1,id:"intent-peer-src-a",origin:"a",prefix:"src/a",maximum:300,wallMs:Date.now(),untilMs:Date.now()+3_600_000,reason:"retire src/a"});
   else{await publishOnceV1(first);await writeDeleteConfirmV1(first.paths.directory,{version:1,wallMs:Date.now(),scope:"publish",decision:"confirm",count:gone.length});}
   expect((await publishOnceV1(first)).deleted).toBe(gone.length);
   await followOnceV1(second);await followOnceV1(second);
   expect(deleteFindingsV1(second)).toEqual([]);
   expect(existsSync(join(b.worktree,"src","a","7.txt"))).toBe(false);
  }finally{await closeReplicaV1(first);await closeReplicaV1(second);}
 }
},240_000);

test("the 24 h trash keeps the blob of every published delete through a reclaim, and restore brings a path or a whole batch back from the content-addressed store after the journal is gone",async()=>{
 const store=temp("store"),a=options(store,"a");
 await seedV1(a);
 const replica=await openReplicaV1(a);
 try{
  const paths=tree(a.worktree,"doc",20);writeFileSync(join(a.worktree,"doc","run.sh"),"#!/bin/sh\n");chmodSync(join(a.worktree,"doc","run.sh"),0o755);survivors(a.worktree);
  await publishOnceV1(replica);
  rmSync(join(a.worktree,"doc"),{recursive:true,force:true});
  expect((await publishOnceV1(replica)).deleted).toBe(paths.length+1);
  const [batch]=await listDeleteBatchesV1(store,0),hashes=new Set<string>();
  expect(batch).toMatchObject({origin:"a",count:paths.length+1});
  await trashHashesV1(store,Date.now(),sha=>{hashes.add(sha);});
  expect(hashes.size).toBe(paths.length+1);
  await trashHashesV1(store,Date.now()+DELETE_TRASH_RETENTION_MILLISECONDS_V1+1,sha=>{hashes.add(`late-${sha}`);});
  expect([...hashes].some(sha=>sha.startsWith("late-"))).toBe(false);
  const dry=await restoreDeletedV1(store,a.worktree,{target:"doc/3.txt",dryRun:true});
  expect(dry).toMatchObject({candidates:1,restored:1,dryRun:true});
  expect(existsSync(join(a.worktree,"doc","3.txt"))).toBe(false);
  expect(await restoreDeletedV1(store,a.worktree,{target:"doc/3.txt",dryRun:false})).toMatchObject({candidates:1,restored:1});
  expect(readFileSync(join(a.worktree,"doc","3.txt"),"utf8")).toBe("doc/3.txt content");
  const whole=await restoreDeletedV1(store,a.worktree,{batch:batch!.id,dryRun:false});
  expect(whole).toMatchObject({candidates:paths.length+1,present:1,restored:paths.length});
  expect(statSync(join(a.worktree,"doc","run.sh")).mode&0o111).not.toBe(0);
  expect((await restoreDeletedV1(store,a.worktree,{target:"nothing/here",dryRun:false})).candidates).toBe(0);
  expect(await pruneDeleteBatchesV1(store,Date.now())).toBe(0);
  expect(await pruneDeleteBatchesV1(store,Date.now()+DELETE_TRASH_RETENTION_MILLISECONDS_V1+10_000)).toBe(1);
  expect(await listDeleteBatchesV1(store,0)).toEqual([]);
 }finally{await closeReplicaV1(replica);}
},120_000);

test("a paused burst survives a restart of the origin and is published only after the confirmation",async()=>{
 const store=temp("store"),a=options(store,"a");
 await seedV1(a);
 let replica=await openReplicaV1(a);
 try{
  const paths=fill(a.worktree,limit+100);survivors(a.worktree);
  await publishOnceV1(replica);
  rmSync(join(a.worktree,"bulk"),{recursive:true,force:true});
  expect((await publishOnceV1(replica)).deleted).toBe(0);
  await closeReplicaV1(replica);
  replica=await openReplicaV1(a);
  expect((await publishOnceV1(replica)).deleted).toBe(0);
  expect(states(replica,paths,"put")).toBe(paths.length);
  expect(deleteFindingsV1(replica)[0]).toMatchObject({kind:"publish-paused",count:paths.length});
  await writeDeleteConfirmV1(replica.paths.directory,{version:1,wallMs:Date.now(),scope:"publish",decision:"confirm",count:paths.length});
  expect((await publishOnceV1(replica)).deleted).toBe(paths.length);
 }finally{await closeReplicaV1(replica);}
},240_000);