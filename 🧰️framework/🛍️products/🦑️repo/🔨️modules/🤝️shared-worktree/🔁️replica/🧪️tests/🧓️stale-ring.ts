/** 🗃️ Contract: an incoming put that republishes an older content of its path on an older known base (the shape of the g1-m08 events of 2026-12-10 12:42) is held, not applied, audited in `.cache/f/held-stale.jsonl` and named by a `stale-put-held` finding, while a put on the head or on an unknown base applies; the ring survives a restart; after a snapshot jump a file written before the jump is never published.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `RecentHashRingPolicy` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {releaseHeldPutsV1} from "../🚧️quarantine/🟦️.ts";
import {closeReplicaV1,followOnceV1,jumps,openReplicaV1,persist,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-stale-ring-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/notes.txt";

async function world(){
 const store=temp("store"),tree=temp("tree"),source=temp("blobs"),now=Date.now(),events:ReplicaEventV1[]=[];
 const blob=async(text:string,origin:string):Promise<string>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,origin,sha(text),file);return sha(text);};
 const put=async(origin:string,text:string,offset:number,base:string|null,reassert=false):Promise<void>=>{await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},origin),operation:"put",path,sha256:await blob(text,origin),bytes:text.length,executable:false,...(reassert?{kind:"file" as const,reassert:true as const}:{}),base}]);};
 const open=():Promise<ReplicaV1>=>openReplicaV1({worktree:tree,storeRoot:store,originId:"b",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000},event=>events.push(event));
 return {store,tree,put,open,events};
}

test("a put of an older content on an older known base is held and audited, a put on the head applies",async()=>{
 const {tree,put,open,events}=await world();
 let b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await put("good","three\n",-7000,sha("two\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");
  await put("m08","one\n",-1000,sha("two\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");
  const finding=events.find(event=>event.event==="stale-put-held");
  expect(finding?.path).toBe(path);expect(finding?.origin).toBe("m08");
  const rows=readFileSync(join(tree,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(rows.length).toBe(1);expect(rows[0].sha256).toBe(sha("one\n"));expect(rows[0].base).toBe(sha("two\n"));expect(rows[0].head).toBe(sha("three\n"));
  await put("good","four\n",0,sha("three\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("four\n");
 }finally{await closeReplicaV1(b);}
},120_000);

test("a put of new content on a base the head replaced is held after the grace of a concurrent edit (replay lanes 2026-12-17) and applies within it",async()=>{
 const {tree,put,open,events}=await world();
 const b=await open();
 try{
  await put("good","one\n",-40_000_000,null);await followOnceV1(b);
  await put("good","two\n",-39_000_000,sha("one\n"));await followOnceV1(b);
  await put("good","three\n",-38_000_000,sha("two\n"));await followOnceV1(b);
  await put("m03","forked\n",-3000,sha("two\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");
  const rows=readFileSync(join(tree,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(rows.length).toBe(1);expect(rows[0].sha256).toBe(sha("forked\n"));expect(rows[0].reason).toBe("stale-writer");
  expect(events.filter(event=>event.event==="stale-put-held").length).toBe(1);
  await put("good","four\n",-2000,sha("three\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("four\n");
  await put("m04","concurrent\n",-1000,sha("three\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("concurrent\n");
 }finally{await closeReplicaV1(b);}
},120_000);

test("a same-batch reassert cannot replace an authored head",async()=>{
 const {tree,put,open}=await world();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));
  await put("good","one\n",-7000,sha("two\n"),true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("two\n");
  await put("good","one\n",-6000,sha("two\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\n");
 }finally{await closeReplicaV1(b);}
},120_000);

test("a same-batch reassert restores a deleted path",async()=>{
 const {tree,store,put,open}=await world();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:Date.now()-7000,counter:0},"good"),operation:"delete",path,base:sha("two\n")}]);
  await put("good","one\n",-6000,null,true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\n");
 }finally{await closeReplicaV1(b);}
},120_000);

test("a put on an unknown base applies and the ring survives a restart",async()=>{
 const {tree,put,open,events}=await world();
 let b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await put("good","three\n",-7000,sha("two\n"));await followOnceV1(b);
  await persist(b,true);await closeReplicaV1(b);
  b=await open();
  await put("m08","one\n",-500,sha("two\n"));await followOnceV1(b);
  expect(events.filter(event=>event.event==="stale-put-held").length).toBe(1);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");
  await put("m09","five\n",-200,"0".repeat(64));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("five\n");
  expect(existsSync(join(tree,".cache","f","held-stale.jsonl"))).toBe(true);
 }finally{await closeReplicaV1(b);}
},120_000);

test("after a snapshot jump a file written before the jump is never published when the fleet published its bytes, a later write is",async()=>{
 const {tree,store,put,open,events}=await world();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  jumps.set(b,Date.now()+1_000_000);
  const copy="a stale copy that the fleet published at another path\n",file=join(temp("blobs"),sha(copy));
  writeFileSync(file,copy);await writeBlobV1(store,"good",sha(copy),file);
  writeFileSync(join(tree,path),copy);
  const old=new Date(Date.now()-3_600_000);utimesSync(join(tree,path),old,old);
  const result=await publishOnceV1(b);
  expect(result.published).toBe(0);
  expect(events.some(event=>event.event==="stale-base-write"&&event.path===path)).toBe(true);
  await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("two\n");
  jumps.set(b,Date.now()-1_000_000);
  writeFileSync(join(tree,path),"after the jump\n");
  expect((await publishOnceV1(b)).published).toBe(1);
 }finally{await closeReplicaV1(b);}
},120_000);

test("after a snapshot jump a file written before the jump whose bytes nobody published is a stale copy and does not publish",async()=>{
 const {tree,put,open,events}=await world();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  jumps.set(b,Date.now()+1_000_000);
  writeFileSync(join(tree,path),"work of the evening before, never published\n");
  const old=new Date(Date.now()-3_600_000);utimesSync(join(tree,path),old,old);
  expect((await publishOnceV1(b)).published).toBe(0);
  expect(events.some(event=>event.event==="stale-base-write"&&event.path===path)).toBe(true);
 }finally{await closeReplicaV1(b);}
},120_000);

async function lowWorld(){
 const base=await world();
 const origins=join(base.store,"v1","origins","low");
 mkdirSync(origins,{recursive:true});
 writeFileSync(join(origins,"attest.json"),JSON.stringify({originId:"low"}));
 const putTo=async(origin:string,file:string,text:string,offset:number,baseSha:string|null):Promise<void>=>{
  const blobFile=join(temp("blobs"),sha(text));writeFileSync(blobFile,text);await writeBlobV1(base.store,origin,sha(text),blobFile);
  await appendEventsV1(base.store,origin,[{version:1,hlc:formatHlcV1({ms:Date.now()+offset,counter:0},origin),operation:"put",path:file,sha256:sha(text),bytes:text.length,executable:false,base:baseSha}]);
 };
 return {...base,putTo};
}

test("a level-0 origin: a stale tree and a delete stay held and audited, a genuine put is released and applied",async()=>{
 const {tree,put,putTo,open,store,events}=await lowWorld();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await put("good","three\n",-7000,sha("two\n"));await followOnceV1(b);
  await putTo("low","🎣️tiers/other.txt","genuine work\n",-1000,null);
  await putTo("low",path,"one\n",-900,sha("two\n"));
  await appendEventsV1(store,"low",[{version:1,hlc:formatHlcV1({ms:Date.now()-800,counter:0},"low"),operation:"delete",path:"🎣️tiers/other.txt",base:sha("genuine work\n")}]);
  await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");
  expect(events.some(event=>event.event==="publish-held"&&event.origin==="low")).toBe(true);
  const rows=readFileSync(join(tree,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(rows.filter(row=>row.reason==="publish-held"&&row.operation==="put"&&row.path===path).length).toBe(1);
  expect(rows.filter(row=>row.reason==="publish-held"&&row.operation==="delete").length).toBe(1);
 }finally{await closeReplicaV1(b);}
},120_000);

test("the release sweep queues the genuine puts of the held backlog, leaves the stale ones and the deletes, and the daemon applies them",async()=>{
 const {tree,put,putTo,open,store}=await lowWorld();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await put("good","three\n",-7000,sha("two\n"));await followOnceV1(b);
  await putTo("low","🎣️tiers/genuine.txt","genuine work\n",-1000,null);
  await putTo("low","🎣️tiers/stale.txt","old\n",-900,null);
  const dry=await releaseHeldPutsV1(store,tree,{origins:["low"],sinceMs:Date.now()-86_400_000,dryRun:true});
  expect(dry.rows.find(row=>row.path==="🎣️tiers/genuine.txt")?.outcome).toBe("would-release");
  expect(existsSync(join(tree,".cache","f","release-queue.jsonl"))).toBe(false);
  const applied=await releaseHeldPutsV1(store,tree,{origins:["low"],sinceMs:Date.now()-86_400_000,dryRun:false});
  expect(applied.released).toBe(2);
  expect(readFileSync(join(tree,".cache","f","release.jsonl"),"utf8").trim().split("\n").length).toBe(2);
  await followOnceV1(b);
  expect(readFileSync(join(tree,"🎣️tiers/genuine.txt"),"utf8")).toBe("genuine work\n");
  expect(existsSync(join(tree,".cache","f","release-queue.jsonl"))).toBe(false);
  expect(readFileSync(join(tree,".cache","f","held-stale.jsonl"),"utf8")).toContain('"reason":"released"');
 }finally{await closeReplicaV1(b);}
},120_000);

test("a put of an older content on the head applies, whoever wrote it: its base is the head, so its writer applied the head",async()=>{
 const {tree,put,open}=await world();
 const b=await open();
 try{
  await put("g1-m08","one\n",-9000,null);await followOnceV1(b);
  await put("g1-m03","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await put("g1-m14","one\n",-7000,sha("two\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\n");
  await put("g1-m03","two\n",-6000,sha("one\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("two\n");
  await put("g1-m03","one\n",-5000,sha("two\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\n");
 }finally{await closeReplicaV1(b);}
},120_000);

test("a put without a base or on an older base stays held, the explicit republish marker lifts neither",async()=>{
 const {tree,put,open}=await world();
 const b=await open();
 try{
  await put("g1-m08","one\n",-9000,null);await followOnceV1(b);
  await put("g1-m03","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await put("g1-m05","three\n",-7500,sha("two\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");
  await put("g1-m14","one\n",-7000,null,true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");
  await put("g1-m14","one\n",-6000,sha("one\n"),true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");
  await put("g1-m14","one\n",-5000,sha("three\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\n");
 }finally{await closeReplicaV1(b);}
},120_000);

test("replay LIV 17:05: holders that reassert the old bytes on the revert as base are echoes, the revert stays and the head is never published again",async()=>{
 const {tree,put,open,events}=await world();
 const b=await open();
 try{
  await put("g1-server","original\n",-9000,null);await followOnceV1(b);
  await put("g1-server","liv text\n",-8000,sha("original\n"));await followOnceV1(b);
  await put("g1-server","original\n",-7000,sha("liv text\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("original\n");
  for(const [index,holder] of ["g1-m15","g1-m12","g1-m14"].entries()){await put(holder,"liv text\n",-6000+index*10,sha("original\n"),true);await followOnceV1(b);}
  expect(readFileSync(join(tree,path),"utf8")).toBe("original\n");
  expect((await publishOnceV1(b)).published).toBe(0);
  expect(events.filter(event=>event.event==="echo-refused").length).toBe(3);
  await put("g1-server","next\n",-5000,sha("original\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("next\n");
 }finally{await closeReplicaV1(b);}
},120_000);

test("a restore marker over a deleted head stays admitted, a reassert over a live head is refused whatever its base",async()=>{
 const {tree,store,put,open}=await world();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await put("m14","one\n",-7000,sha("two\n"),true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("two\n");
  await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:Date.now()-6000,counter:0},"good"),operation:"delete",path,base:sha("two\n")}]);await followOnceV1(b);
  expect(existsSync(join(tree,path))).toBe(false);
  await put("good","one\n",-5000,null,true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\n");
 }finally{await closeReplicaV1(b);}
},120_000);
