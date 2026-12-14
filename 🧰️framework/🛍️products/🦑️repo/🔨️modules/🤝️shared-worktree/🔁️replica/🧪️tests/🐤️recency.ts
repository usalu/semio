import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,watch,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readAttestationV1} from "../../🩺️attest/🟦️.ts";
import {readEventsV1} from "../../📒️journal/🟦️.ts";
import {beginDirectoryScanV1,beginFileScanV1,closeReplicaV1,keepDirectoryScanV1,keepFileScanV1,BULK_OBJECTS_PER_ROUND_V1,observeBacklogV1,openReplicaV1,publishOnceV1,runV1,seedV1,setFile,walkLocalV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../🟦️.ts";

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`recency-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const until=async(condition:()=>boolean|Promise<boolean>,milliseconds=30000):Promise<void>=>{const end=Date.now()+milliseconds;while(!await condition()){if(Date.now()>end)throw Error("Timed out");await Bun.sleep(20);}};
const put=(root:string,path:string,text:string,ageSeconds=0):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);const when=Date.now()/1000-ageSeconds;utimesSync(file,when,when);};
/** 🕰️ An injected clock that runs 50 times faster than the wall: the canary state machine decides on this time, so a slow host (load 60) delays a tick, never the verdict. */
const fastClock=():(()=>number)=>{const start=Date.now();return ()=>start+(Date.now()-start)*50;};
const git={present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)};
const options=(store:string,worktree:string,more:Partial<ReplicaOptionsV1>={}):ReplicaOptionsV1=>({worktree,storeRoot:store,originId:"t1",groupId:"g1",pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100,restartStableMilliseconds:100,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,viewMilliseconds:300,watch:false,hotMilliseconds:3_600_000,sweepMilliseconds:3_600_000,gitState:async()=>git,gitView:async()=>null,selfCheck:async()=>({ok:true}),...more});

test("with no file event at all, an edit of a cold file in a directory that was written lately publishes within seconds, long before any full pass is due",async()=>{
 const store=temp("store"),worktree=temp("tree"),events:ReplicaEventV1[]=[],controller=new AbortController();
 put(worktree,"active/fresh.txt","fresh\n");put(worktree,"active/cold.txt","cold\n",3 * 86400);
 for(let index=0;index<200;index++)put(worktree,`quiet/d${index%10}/f${index}.txt`,`quiet ${index}\n`,5 * 86400);
 const settings=options(store,worktree,{recentMilliseconds:50});
 await seedV1(settings);
 const done=runV1(settings,controller.signal,event=>events.push(event));
 try{
  await until(()=>events.some(event=>event.event==="published")||events.some(event=>event.event==="scan"),20000).catch(()=>{});
  await Bun.sleep(1500);
  const before=events.filter(event=>event.event==="published").length;
  put(worktree,"active/cold.txt","cold, edited in place with no event to tell\n");
  await until(()=>events.filter(event=>event.event==="published").length>before,15000);
 }finally{controller.abort();await done.catch(()=>{});}
});

test("a daemon without a working event source attests the typed state `dead` after its canary probes stayed unanswered, and a probe that is answered attests `live`",async()=>{
 const store=temp("store"),worktree=temp("tree"),controller=new AbortController();
 put(worktree,"a.txt","alpha\n");mkdirSync(join(worktree,".git","objects"),{recursive:true});
 const settings=options(store,worktree,{eventSource:{graceMs:150,liveEveryMs:400,provingEveryMs:200,deadMisses:2},now:fastClock()});
 await seedV1(settings);
 const done=runV1(settings,controller.signal);
 try{
  await until(async()=>(await readAttestationV1(store,"t1"))?.eventSource?.state==="dead",20000);
  const dead=(await readAttestationV1(store,"t1"))!.eventSource!;
  expect(dead.misses).toBeGreaterThanOrEqual(2);
  expect(JSON.parse(readFileSync(join(store,"v1","origins","t1","attest.json"),"utf8")).eventSource.state).toBe("dead");
 }finally{controller.abort();await done.catch(()=>{});}
});

test("a worktree without a git object directory cannot be probed and attests no event source",async()=>{
 const store=temp("store"),worktree=temp("tree"),controller=new AbortController();
 put(worktree,"a.txt","alpha\n");
 const settings=options(store,worktree,{eventSource:{graceMs:50,liveEveryMs:100,provingEveryMs:100,deadMisses:1}});
 await seedV1(settings);
 const done=runV1(settings,controller.signal);
 try{
  await until(async()=>(await readAttestationV1(store,"t1"))!==undefined,20000);
  await Bun.sleep(600);
  expect((await readAttestationV1(store,"t1"))!.eventSource).toBeUndefined();
 }finally{controller.abort();await done.catch(()=>{});}
});

test("the file pass and the directory pass of a daemon that restarts go on behind what they covered: the kept cursors survive a close and open of the state",async()=>{
 const store=temp("store"),worktree=temp("tree");
 for(let index=0;index<40;index++)put(worktree,`d${index%5}/f${index}.txt`,`file ${index}\n`,(index+1)*100);
 const settings=options(store,worktree);
 await seedV1(settings);
 let replica=await openReplicaV1(settings,()=>{});
 let startedMs=0,covered=0;
 try{
  await walkLocalV1(replica);
  const first=beginFileScanV1(replica,Date.now());
  expect(first.index).toBe(0);
  expect(first.order.length).toBeGreaterThanOrEqual(40);
  covered=17;startedMs=first.startedMs;
  keepFileScanV1(replica,first,covered);
  replica.dirs.begin();
  const directories=beginDirectoryScanV1(replica,Date.now());
  for(let index=0;index<3;index++)replica.dirs.next();
  keepDirectoryScanV1(replica,directories,false);
  expect(replica.dirs.position().position).toBe(3);
 }finally{await closeReplicaV1(replica,{checkpoint:true});}
 replica=await openReplicaV1(settings,()=>{});
 try{
  const second=beginFileScanV1(replica,Date.now());
  expect(second.index).toBe(covered);
  expect(second.startedMs).toBe(startedMs);
  replica.dirs.begin();
  beginDirectoryScanV1(replica,Date.now());
  expect(replica.dirs.position().position).toBe(3);
  keepFileScanV1(replica,second,second.order.length);
  keepDirectoryScanV1(replica,startedMs,true);
 }finally{await closeReplicaV1(replica,{checkpoint:true});}
 replica=await openReplicaV1(settings,()=>{});
 try{
  expect(beginFileScanV1(replica,Date.now()).index).toBe(0);
  replica.dirs.begin();
  beginDirectoryScanV1(replica,Date.now());
  expect(replica.dirs.position().position).toBe(0);
  expect(beginFileScanV1(replica,Date.now()+7 * 3600_000).index).toBe(0);
 }finally{await closeReplicaV1(replica,{checkpoint:true});}
});

test("fresh loose git objects (thousands of immutable files in recent directories) never crowd the recent pass: an in-place edit of a cold file still publishes within seconds and the loop keeps its turns",async()=>{
 const store=temp("store"),worktree=temp("tree"),events:ReplicaEventV1[]=[],controller=new AbortController();
 put(worktree,"active/fresh.txt","fresh\n");put(worktree,"active/cold.txt","cold\n",3 * 86400);
 for(let dir=0;dir<60;dir++)for(let index=0;index<25;index++)put(worktree,`.git/objects/${dir.toString(16).padStart(2,"0")}/${index}${"a".repeat(30)}`,`object ${dir} ${index}\n`);
 const settings=options(store,worktree,{recentMilliseconds:50});
 await seedV1(settings);
 const done=runV1(settings,controller.signal,event=>events.push(event));
 try{
  await until(()=>events.some(event=>event.event==="published")||events.some(event=>event.event==="scan"),20000).catch(()=>{});
  await Bun.sleep(1500);
  const before=events.filter(event=>event.event==="published").length;
  put(worktree,"active/cold.txt","cold, edited in place with no event to tell\n");
  await until(()=>events.filter(event=>event.event==="published").length>before,15000);
 }finally{controller.abort();await done.catch(()=>{});}
});

test("a publish round that has more paths than its observation budget hands the rest back as retry instead of holding the loop, and the rounds that follow finish the job with nothing lost or deleted",async()=>{
 const store=temp("store"),worktree=temp("tree");
 const names=Array.from({length:120},(_,index)=>`bulk/f${index}.txt`);
 put(worktree,"seed.txt","seed\n");
 const settings=options(store,worktree,{observeMilliseconds:0});
 await seedV1(settings);
 const replica=await openReplicaV1(settings);
 try{
  for(const name of names)put(worktree,name,`${name}\n`);
  let pending:readonly string[]=names,published=0,deleted=0,rounds=0;
  while(pending.length>0&&rounds<400){const result=await publishOnceV1(replica,undefined,pending);published+=result.published;deleted+=result.deleted;pending=result.retry;rounds++;}
  expect(pending).toEqual([]);expect(published).toBe(120);expect(deleted).toBe(0);expect(rounds).toBeGreaterThan(1);
 }finally{await closeReplicaV1(replica);}
});

test("the expansion of a directory that is larger than the observation budget goes on in the next rounds from the backlog, behind the paths that are asked for, and nothing of it is lost or deleted",async()=>{
 const store=temp("store"),worktree=temp("tree");
 const names=Array.from({length:120},(_,index)=>`big/f${index}.txt`);
 put(worktree,"seed.txt","seed\n");
 const settings=options(store,worktree,{observeMilliseconds:0});
 await seedV1(settings);
 const replica=await openReplicaV1(settings);
 try{
  for(const name of names)put(worktree,name,`${name}\n`);
  put(worktree,"hot.txt","asked for\n");
  const first=await publishOnceV1(replica,undefined,["hot.txt","big/"]);
  expect(first.published).toBeGreaterThanOrEqual(1);
  expect(observeBacklogV1(replica).size).toBeGreaterThan(0);
  let published=first.published,deleted=first.deleted,rounds=1,pending=first.retry;
  while((observeBacklogV1(replica).size>0||pending.length>0)&&rounds<400){const result=await publishOnceV1(replica,undefined,pending);published+=result.published;deleted+=result.deleted;pending=result.retry;rounds++;}
  expect(published).toBe(121);expect(deleted).toBe(0);expect(observeBacklogV1(replica).size).toBe(0);
 }finally{await closeReplicaV1(replica);}
});

test("a flood of loose git objects never queues a user edit behind it: the edit goes out in the first round, and the bulk class takes a bounded share per round and drains over the rounds that follow",async()=>{
 const store=temp("store"),worktree=temp("tree");
 put(worktree,"seed.txt","seed\n");
 const settings=options(store,worktree);
 await seedV1(settings);
 const replica=await openReplicaV1(settings);
 try{
  const objects=Array.from({length:BULK_OBJECTS_PER_ROUND_V1*3},(_,index)=>`.git/objects/${(index%200).toString(16).padStart(2,"0")}/${index}${"b".repeat(30)}`);
  for(const name of objects)put(worktree,name,`object ${name}\n`);
  put(worktree,"src/edit.txt","the edit\n");
  const first=await publishOnceV1(replica,undefined,[...objects,"src/edit.txt"]);
  expect(replica.files.get("src/edit.txt")?.operation).toBe("put");
  expect(first.published).toBeLessThanOrEqual(BULK_OBJECTS_PER_ROUND_V1+1);
  expect(first.retry.length).toBeGreaterThanOrEqual(objects.length-BULK_OBJECTS_PER_ROUND_V1);
  let pending:readonly string[]=first.retry,rounds=0;
  while(pending.length>0&&rounds<50){pending=(await publishOnceV1(replica,undefined,pending)).retry;rounds++;}
  expect(pending).toEqual([]);expect(rounds).toBeGreaterThan(1);
 }finally{await closeReplicaV1(replica);}
});

test("a loose git object the fleet register already holds with the same bytes is never published twice: a drained file that comes back, or a freshened mtime, adds no journal event",async()=>{
 const store=temp("store"),worktree=temp("tree");
 put(worktree,"seed.txt","seed\n");
 const settings=options(store,worktree),path=`.git/objects/ab/${"c".repeat(38)}`;
 await seedV1(settings);
 const replica=await openReplicaV1(settings);
 const count=async():Promise<number>=>(await readEventsV1(store,"t1",undefined)).events.filter(event=>event.path===path).length;
 try{
  put(worktree,path,"object body\n");
  expect((await publishOnceV1(replica,undefined,[path])).published).toBe(1);
  expect(await count()).toBe(1);
  const held=replica.manifest.get(path)!;
  setFile(replica,path,{hlc:held.hlc,operation:"delete",mtimeMs:0});
  put(worktree,path,"object body\n",120);
  const again=await publishOnceV1(replica,undefined,[path]);
  expect(again.published).toBe(0);
  expect(await count()).toBe(1);
  expect(replica.files.get(path)?.operation).toBe("put");
  put(worktree,path,"object body, changed\n");
  expect((await publishOnceV1(replica,undefined,[path])).published).toBe(1);
 }finally{await closeReplicaV1(replica);}
});

test("a daemon whose file event stream died (fseventsd restarted) subscribes again by itself without a restart: the dead canary closes the old watches and opens new ones, and says so",async()=>{
 const store=temp("store"),worktree=temp("tree"),controller=new AbortController(),events:ReplicaEventV1[]=[];
 put(worktree,"a.txt","alpha\n");mkdirSync(join(worktree,".git","objects"),{recursive:true});
 let opened=0;
 const counting=((...args:unknown[])=>{opened++;const index=args.findIndex(item=>typeof item==="function");args[index]=()=>{};return (watch as (...rest:unknown[])=>ReturnType<typeof watch>)(...args);}) as typeof watch;
 const settings=options(store,worktree,{eventSource:{graceMs:150,liveEveryMs:400,provingEveryMs:200,deadMisses:2},resubscribeMilliseconds:300,watch:true,watchImpl:counting});
 await seedV1(settings);
 const done=runV1(settings,controller.signal,event=>{events.push(event);});
 try{
  await until(()=>opened>0,30000);
  const first=opened;
  await until(()=>events.some(event=>event.event==="resubscribed"),60000);
  expect(events.find(event=>event.event==="resubscribed")?.reason).toBe("event-source-dead");
  expect(opened).toBeGreaterThan(first);
 }finally{controller.abort();await done.catch(()=>{});}
});

test("a daemon that sees a new generation of the event daemon (fseventsd restarted: new pid or start time) subscribes again at once, before any canary probe is missed, and the same generation read again changes nothing",async()=>{
 const store=temp("store"),worktree=temp("tree"),controller=new AbortController(),events:ReplicaEventV1[]=[];
 put(worktree,"a.txt","alpha\n");mkdirSync(join(worktree,".git","objects"),{recursive:true});
 let opened=0,reads=0;
 const counting=((...args:unknown[])=>{opened++;const index=args.findIndex(item=>typeof item==="function");args[index]=()=>{};return (watch as (...rest:unknown[])=>ReturnType<typeof watch>)(...args);}) as typeof watch;
 const old="92133 Mon Dec  7 08:12:44 2026     /System/Library/Frameworks/CoreServices.framework/Versions/A/Frameworks/FSEvents.framework/Versions/A/Support/fseventsd\n",fresh="71404 Wed Dec  9 22:36:01 2026     /System/Library/Frameworks/CoreServices.framework/Versions/A/Frameworks/FSEvents.framework/Versions/A/Support/fseventsd\n";
 const eventDaemon=async():Promise<string>=>{reads++;return reads<=1?old:fresh;};
 const settings=options(store,worktree,{eventSource:{graceMs:600_000,liveEveryMs:600_000,provingEveryMs:600_000,deadMisses:100},watch:true,watchImpl:counting,eventDaemon});
 await seedV1(settings);
 const done=runV1(settings,controller.signal,event=>{events.push(event);});
 try{
  await until(()=>opened>0&&reads>=1,30000);
  const first=opened;
  expect(events.some(event=>event.event==="resubscribed"),"the baseline read is no restart").toBe(false);
  await until(()=>events.some(event=>event.event==="resubscribed"),60000);
  expect(events.filter(event=>event.event==="resubscribed").map(event=>event.reason)).toEqual(["event-daemon-restarted"]);
  expect(opened).toBeGreaterThan(first);
  await until(()=>reads>=3,60000);
  expect(events.filter(event=>event.event==="resubscribed").length,"the same generation again is no restart").toBe(1);
 }finally{controller.abort();await done.catch(()=>{});}
});

test("a publish round has a time budget: past it the rest of the entries come back as retry in class order, and the rounds that follow finish the job with nothing lost",async()=>{
 const store=temp("store"),worktree=temp("tree");
 put(worktree,"seed.txt","seed\n");
 const settings=options(store,worktree,{roundMilliseconds:0});
 await seedV1(settings);
 const replica=await openReplicaV1(settings);
 try{
  const names=Array.from({length:600},(_,index)=>`round/f${index}.txt`);
  for(const name of names)put(worktree,name,`${name}\n`);
  let pending:readonly string[]=names,published=0,rounds=0;
  while(pending.length>0&&rounds<200){const result=await publishOnceV1(replica,undefined,pending);published+=result.published;pending=result.retry;rounds++;}
  expect(pending).toEqual([]);expect(published).toBe(600);expect(rounds).toBeGreaterThan(1);
 }finally{await closeReplicaV1(replica);}
});
