/** 🧭️ Contract: a replica restarted in receive-only mode (the marker `.cache/f/boot/rebaseline.json` of a directed `rebaseline` restart) publishes nothing until it caught up with the mesh, keeps every local file that differs from the mesh head under `lost/` and applies the head over it, never publishes a delete of a path the mesh holds, publishes a path the mesh never saw, and lifts the marker; the stale tree of g1-m13 (2026-12-12 05:04) cannot revert the work of the mesh.
 * @see ../../🎣️tiers/🟦️.ts `rebaselineVerdictV1` */
import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import previouslyPublished from "./🧭️rebaseline-published.json";

import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {PUBLISH_GROUND_POLICY_V1,REBASELINE_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import {writeRetirementV1} from "../../🩺️attest/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishGroundV1,publishOnceV1,type ReplicaEventV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-rebaseline-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");

async function world(){
 const store=temp("store"),tree=temp("tree"),source=temp("blobs"),now=Date.now();
 const put=async(path:string,text:string,offset:number,base:string|null):Promise<void>=>{
  const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);
  await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);
 };
 const open=(sink?:(event:ReplicaEventV1)=>void)=>openReplicaV1({worktree:tree,storeRoot:store,originId:"b",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000},sink);
 const marker=join(tree,REBASELINE_POLICY_V1.file),mark=():void=>{mkdirSync(join(tree,".cache","f","boot"),{recursive:true});writeFileSync(marker,JSON.stringify({version:1,sequence:1,by:"heal-g1-server",atMs:Date.now()}));};
 const published=():string[]=>{const segments=join(store,"v1","origins","b","segments");return existsSync(segments)?readdirSync(segments).flatMap(name=>readFileSync(join(segments,name),"utf8").trim().split("\n")).filter(line=>line.length>0).map(line=>JSON.parse(line).path as string):[];};
 return {tree,store,put,open,marker,mark,published};
}

test("a receive-only replica holds every publish while it lags behind the mesh",async()=>{
 const {tree,put,open,mark,marker,published}=await world();
 const b=await open();
 try{
  await put("a.txt","one\n",-9000,null);await followOnceV1(b);
  writeFileSync(join(tree,"a.txt"),"stale edit\n");writeFileSync(join(tree,"new.txt"),"fresh\n");
  mark();
  await put("a.txt","two\n",-1000,sha("one\n"));
  const held=await publishOnceV1(b);
  expect(held.published+held.deleted).toBe(0);expect(published()).toEqual([]);expect(existsSync(marker)).toBe(true);
 }finally{await closeReplicaV1(b);}
});

test("after the catch-up a differing file is kept under lost/ and the head restored, a missing file comes back, a path the mesh never saw goes under lost/ unpublished and the marker is lifted",async()=>{
 const {tree,put,open,mark,marker,published}=await world();
 const b=await open();
 try{
  await put("a.txt","one\n",-9000,null);await put("b.txt","keep\n",-9000,null);await followOnceV1(b);
  writeFileSync(join(tree,"a.txt"),"stale edit\n");rmSync(join(tree,"b.txt"));writeFileSync(join(tree,"new.txt"),"fresh\n");
  await put("a.txt","two\n",-1000,sha("one\n"));
  mark();
  for(let round=0;round<4&&existsSync(marker);round++){await publishOnceV1(b);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  expect(readFileSync(join(tree,"a.txt"),"utf8")).toBe("two\n");
  expect(readFileSync(join(tree,"b.txt"),"utf8")).toBe("keep\n");
  const lost=readdirSync(join(tree,".cache","f","lost"),{recursive:true}).map(String);
  expect(lost.some(name=>name.endsWith("a.txt"))).toBe(true);
  expect(lost.some(name=>name.endsWith("new.txt"))).toBe(true);expect(existsSync(join(tree,"new.txt"))).toBe(false);
  await publishOnceV1(b);
  expect(published()).toEqual([]);
 }finally{await closeReplicaV1(b);}
});

test("a cold receive-only join keeps a stale copy of a file the fleet deleted under lost/, applies the delete and never republishes it",async()=>{
 const {tree,store,put,open,mark,marker,published}=await world();
 await put("gone.txt","fleet before delete\n",-9000,null);await put("keep.txt","keep\n",-9000,null);
 await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:Date.now()-5000,counter:0},"good"),operation:"delete",path:"gone.txt",base:sha("fleet before delete\n")}]);
 writeFileSync(join(tree,"gone.txt"),"stale local copy\n");writeFileSync(join(tree,"keep.txt"),"keep\n");
 const old=(Date.now()-60_000)/1000;utimesSync(join(tree,"gone.txt"),old,old);
 mark();
 const b=await open();
 try{
  for(let round=0;round<6&&existsSync(marker);round++){await followOnceV1(b);await publishOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  for(let round=0;round<2;round++){await followOnceV1(b);await publishOnceV1(b);}
  expect(existsSync(join(tree,"gone.txt"))).toBe(false);
  const lost=readdirSync(join(tree,".cache","f","lost"),{recursive:true}).map(String).filter(name=>name.endsWith("gone.txt"));
  expect(lost.some(name=>readFileSync(join(tree,".cache","f","lost",name),"utf8")==="stale local copy\n")).toBe(true);
  expect(published()).not.toContain("gone.txt");
 }finally{await closeReplicaV1(b);}
});

test("a lifted retirement resyncs receive-only before the first publish: no old put, head restored, old bytes under lost/, a path the mesh never saw under lost/ unpublished, later writes published, once",async()=>{
 const {tree,store,put,open,marker,published}=await world();
 const b=await open(),hlc=(offset:number):string=>formatHlcV1({ms:Date.now()+offset,counter:0},"server");
 const record=async(retired:boolean,offset:number,probation:boolean):Promise<string> =>{const value=hlc(offset);await writeRetirementV1(store,{version:1,originId:"b",by:"server",hlc:value,wallMs:Date.now()+offset,reason:"test",retired,...(probation?{probation:{untilMs:Date.now()+3_600_000}}:{})});return value;};
 try{
  await put("a.txt","one\n",-9000,null);await put("b.txt","keep\n",-9000,null);await followOnceV1(b);
  await record(true,-5000,false);
  writeFileSync(join(tree,"a.txt"),"old bytes\n");rmSync(join(tree,"b.txt"));
  await put("c.txt","newer on the mesh\n",-1000,null);await put("a.txt","two\n",-1000,sha("one\n"));
  const lifted=await record(false,0,true);
  writeFileSync(join(tree,"new.txt"),"fresh\n");
  const held=await publishOnceV1(b);
  expect(held.published+held.deleted).toBe(0);expect(published()).toEqual([]);expect(existsSync(marker)).toBe(true);
  expect(JSON.parse(readFileSync(marker,"utf8")).hlc).toBe(lifted);
  for(let round=0;round<4&&existsSync(marker);round++){await publishOnceV1(b);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  expect(readFileSync(join(tree,"a.txt"),"utf8")).toBe("two\n");
  expect(readFileSync(join(tree,"b.txt"),"utf8")).toBe("keep\n");
  expect(readdirSync(join(tree,".cache","f","lost"),{recursive:true}).map(String).some(name=>name.endsWith("a.txt"))).toBe(true);
  await publishOnceV1(b);
  expect(published()).toEqual([]);
  expect(JSON.parse(readFileSync(join(tree,REBASELINE_POLICY_V1.resyncedFile),"utf8")).hlc).toBe(lifted);
  writeFileSync(join(tree,"again.txt"),"later\n");
  await publishOnceV1(b);
  expect(existsSync(marker)).toBe(false);expect(published()).toEqual(["again.txt"]);
 }finally{await closeReplicaV1(b);}
});

test("an origin lifted by retire --undo resyncs as well",async()=>{
 const {tree,store,put,open,marker,published}=await world();
 const b=await open();
 try{
  await put("a.txt","one\n",-9000,null);await followOnceV1(b);
  await writeRetirementV1(store,{version:1,originId:"b",by:"server",hlc:formatHlcV1({ms:Date.now()+1,counter:0},"server"),wallMs:Date.now()+1,reason:"",retired:false,probation:{untilMs:Date.now()+3_600_000}});
  writeFileSync(join(tree,"a.txt"),"old bytes\n");writeFileSync(join(tree,"y.txt"),"two\n");await put("a.txt","two\n",-1000,sha("one\n"));
  for(let round=0;round<4&&(round===0||existsSync(marker));round++){await publishOnceV1(b);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  expect(readFileSync(join(tree,"a.txt"),"utf8")).toBe("two\n");expect(published()).toEqual([]);
  expect(existsSync(join(tree,REBASELINE_POLICY_V1.resyncedFile))).toBe(true);
 }finally{await closeReplicaV1(b);}
});

test("a lifted worker that skipped part of the head compares every head with its tree before it publishes anything",async()=>{
 const {tree,store,put,open,marker,published}=await world();
 const b=await open();
 try{
  for(const name of ["p","q","r"])await put(`${name}.txt`,`${name}\n`,-9000,null);
  await followOnceV1(b);
  const id=b.book.find("q.txt")!;
  b.files.clearId(id);b.queue.removeId(id);b.dirty=true;rmSync(join(tree,"q.txt"));
  writeFileSync(join(tree,"new.txt"),"fresh\n");
  const lifted=formatHlcV1({ms:Date.now(),counter:0},"server");
  await writeRetirementV1(store,{version:1,originId:"b",by:"server",hlc:lifted,wallMs:Date.now(),reason:"",retired:false,probation:{untilMs:Date.now()+3_600_000}});
  for(let round=0;round<6&&(round===0||existsSync(marker));round++){await publishOnceV1(b);expect(published().filter(path=>path!=="new.txt")).toEqual([]);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  expect(readFileSync(join(tree,"q.txt"),"utf8")).toBe("q\n");
  await publishOnceV1(b);
  expect(published()).toEqual([]);
 }finally{await closeReplicaV1(b);}
});

test("a register far behind the fleet head publishes nothing, raises the register-lag finding and resyncs once",async()=>{
 const {tree,store,put,open,marker,published}=await world();
 const b=await open(),events:string[]=[];
 try{
  const text="same\n",file=join(tmpdir(),`lag-${process.pid}`);
  writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);
  const list=Array.from({length:1200},(_,index)=>({version:1 as const,hlc:formatHlcV1({ms:Date.now()-9000,counter:index},"good"),operation:"put" as const,path:`bulk/f${index}.txt`,sha256:sha(text),bytes:text.length,executable:false,base:null}));
  await appendEventsV1(store,"good",list);
  for(let round=0;round<4;round++)await followOnceV1(b);
  expect(readFileSync(join(tree,"bulk","f7.txt"),"utf8")).toBe(text);
  for(let index=0;index<400;index++){const id=b.book.find(`bulk/f${index}.txt`)!;b.files.clearId(id);b.queue.removeId(id);rmSync(join(tree,"bulk",`f${index}.txt`));}
  b.dirty=true;
  writeFileSync(join(tree,"new.txt"),"fresh\n");
  const first=await publishOnceV1(b);
  expect(first.published+first.deleted).toBe(0);expect(existsSync(marker)).toBe(true);expect(JSON.parse(readFileSync(marker,"utf8")).reason).toBe("register-lag");
  for(let round=0;round<6&&existsSync(marker);round++){await publishOnceV1(b);expect(published().filter(path=>path!=="new.txt")).toEqual([]);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  expect(readFileSync(join(tree,"bulk","f3.txt"),"utf8")).toBe(text);
  await publishOnceV1(b);
  expect(published()).toEqual([]);
 }finally{await closeReplicaV1(b);}
});

test("a register below the manifest behind a large apply queue publishes nothing (no lag, no marker) until it caught up",async()=>{
 const {tree,store,open,marker,published}=await world();
 const b=await open();
 try{
  const text="same\n",file=join(tmpdir(),`ground-${process.pid}`);
  writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);
  const list=Array.from({length:1200},(_,index)=>({version:1 as const,hlc:formatHlcV1({ms:Date.now()-9000,counter:index},"good"),operation:"put" as const,path:`bulk/f${index}.txt`,sha256:sha(text),bytes:text.length,executable:false,base:null}));
  await appendEventsV1(store,"good",list);
  for(let round=0;round<4;round++)await followOnceV1(b);
  for(let index=0;index<400;index++){const id=b.book.find(`bulk/f${index}.txt`)!;b.files.clearId(id);b.queue.addId(id);rmSync(join(tree,"bulk",`f${index}.txt`));}
  b.dirty=true;
  writeFileSync(join(tree,"new.txt"),"fresh\n");
  const held=await publishOnceV1(b);
  expect(held.published+held.deleted).toBe(0);
  expect(publishGroundV1(b)).toBe("register");
  expect(existsSync(marker),"the queue explains the gap: no register lag, no marker").toBe(false);
  for(let round=0;round<6;round++)await followOnceV1(b);
  expect(readFileSync(join(tree,"bulk","f3.txt"),"utf8")).toBe(text);
  await Bun.sleep(PUBLISH_GROUND_POLICY_V1.retryEveryMilliseconds+100);
  const open2=await publishOnceV1(b);
  expect(publishGroundV1(b)).toBe("ok");
  expect(published()).toEqual(["new.txt"]);
  expect(open2.published).toBe(1);
 }finally{await closeReplicaV1(b);}
});

test("a tree whose ignore rules now exclude registered paths loses its rows with a register-forgot fault, not silently",async()=>{
 const {tree,open}=await world(),events:ReplicaEventV1[]=[];
 const b=await open(event=>events.push(event));
 try{
  mkdirSync(join(tree,"gen"),{recursive:true});
  for(let index=0;index<150;index++)writeFileSync(join(tree,"gen",`f${index}.txt`),`${index}\n`);
  writeFileSync(join(tree,"keep.txt"),"k\n");
  await publishOnceV1(b);
  const before=b.files.shared;
  writeFileSync(join(tree,".gitignore"),"gen/\n");
  await publishOnceV1(b);await publishOnceV1(b);
  expect(b.files.shared).toBeLessThan(before-100);
  const fault=events.find(event=>event.event==="state-missing"&&event.reason==="register-forgot");
  expect(fault?.count).toBeGreaterThanOrEqual(100);expect(fault?.message).toContain(" / ");
 }finally{await closeReplicaV1(b);}
});

test("a replica without an own retirement record publishes at once and never writes a marker",async()=>{
 const {tree,put,open,marker,published}=await world();
 const b=await open();
 try{
  await put("a.txt","one\n",-9000,null);await followOnceV1(b);
  writeFileSync(join(tree,"x.txt"),"one more\n");
  await publishOnceV1(b);expect(existsSync(marker)).toBe(false);expect(published()).toEqual(["x.txt"]);
 }finally{await closeReplicaV1(b);}
});

/** 🧭️ An edit written before the marker on top of the applied row: a fast-forward (the applied row is still the fleet head) is kept and published, a stale one (the head moved past the applied row) is set back and its bytes kept under lost/ (`rebasedCopyV1`, twin of `edited_after_rebaseline`). */
async function editedBeforeMarker(headMoves:boolean){
 const {tree,put,open,marker,published}=await world();
 const b=await open();
 try{
  await put("a.txt","one\n",-9000,null);await followOnceV1(b);
  const edited=join(tree,"a.txt"),later=new Date(Date.now()+5_000);
  writeFileSync(edited,"edit while retired\n");utimesSync(edited,later,later);
  if(headMoves)await put("a.txt","two\n",-1000,sha("one\n"));
  mkdirSync(join(tree,".cache","f","boot"),{recursive:true});
  writeFileSync(marker,JSON.stringify({version:1,sequence:1,by:"lift",atMs:Date.now()+30_000}));
  for(let round=0;round<6&&existsSync(marker);round++){await followOnceV1(b);await publishOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  return {text:readFileSync(edited,"utf8"),lost:existsSync(join(tree,".cache","f","lost"))?readdirSync(join(tree,".cache","f","lost"),{recursive:true}).map(String):[],published:published()};
 }finally{await closeReplicaV1(b);}
}

test("an edit made before the marker on top of the applied head is a fast-forward: kept and published",async()=>{
 const seen=await editedBeforeMarker(false);
 expect(seen.text).toBe("edit while retired\n");expect(seen.published).toContain("a.txt");
});

test("an edit made before the marker while the head moved on is stale: set back to the head, its bytes kept under lost/, never published",async()=>{
 const seen=await editedBeforeMarker(true);
 expect(seen.text).toBe("two\n");expect(seen.lost.some(name=>name.endsWith("a.txt"))).toBe(true);expect(seen.published).not.toContain("a.txt");
});

test("receive-only publish restores older content already published at that path", async () => {
 const {path,localText,history,localOffsetMs,markerOffsetMs,expected}=previouslyPublished;
 const db=new Database(":memory:");
 try {
  const oracle=db.query<{head:string;published:number},[string,string,string]>(`
   WITH recorded AS (
    SELECT json_extract(value,'$.text') AS text, json_extract(value,'$.offsetMs') AS time
    FROM json_each(?1) WHERE json_extract(value,'$.path')=?2
   )
   SELECT (SELECT text FROM recorded ORDER BY time DESC LIMIT 1) AS head,
     EXISTS(SELECT 1 FROM recorded WHERE text=?3) AS published
  `);
  expect(oracle.get(JSON.stringify(history),path,localText)).toEqual({head:expected,published:1});
 } finally { db.close(); }
 const {tree,put,open,marker,published}=await world();
 const b=await open();
 try {
  let base:string|null=null;
  for(const row of history){await put(row.path,row.text,row.offsetMs,base);base=sha(row.text);}
  await followOnceV1(b);
  const file=join(tree,path),stamp=new Date(Date.now()+localOffsetMs);
  expect(readFileSync(file,"utf8")).toBe(expected);
  writeFileSync(file,localText);
  utimesSync(file,stamp,stamp);
  mkdirSync(join(tree,".cache","f","boot"),{recursive:true});
  writeFileSync(marker,JSON.stringify({version:1,sequence:1,by:"heal-g1-server",atMs:Date.now()+markerOffsetMs}));
  await publishOnceV1(b);
  expect(published()).not.toContain(path);
  for(let round=0;round<6&&existsSync(marker);round++){await followOnceV1(b);await publishOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  expect(readFileSync(file,"utf8")).toBe(expected);
  expect(published()).not.toContain(path);
 }finally{await closeReplicaV1(b);}
});

test("a local-only file written before the marker never reaches the journal, in no chunk and no later round; one written after the marker does",async()=>{
 const {tree,put,open,mark,marker,published}=await world();
 const b=await open();
 try{
  await put("a.txt","one\n",-9000,null);await followOnceV1(b);
  const past=new Date(Date.now()-60_000);for(let index=0;index<40;index++){const old=join(tree,`old${index}.txt`);writeFileSync(old,`old ${index}\n`);utimesSync(old,past,past);}
  mark();
  for(let round=0;round<6&&existsSync(marker);round++){await publishOnceV1(b);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  for(let round=0;round<3;round++){await publishOnceV1(b);await followOnceV1(b);}
  expect(published()).toEqual([]);
  for(let index=0;index<40;index++)expect(existsSync(join(tree,`old${index}.txt`))).toBe(false);
  expect(readdirSync(join(tree,".cache","f","lost"),{recursive:true}).map(String).filter(name=>/old\d+\.txt$/u.test(name)).length).toBe(40);
  writeFileSync(join(tree,"after.txt"),"after\n");
  await publishOnceV1(b);
  expect(published()).toEqual(["after.txt"]);
 }finally{await closeReplicaV1(b);}
});

test("a join marker keeps the local-only files of the joining machine and publishes them",async()=>{
 const {tree,put,open,marker,published}=await world();
 const b=await open();
 try{
  await put("a.txt","one\n",-9000,null);await followOnceV1(b);
  const old=join(tree,"mine.txt"),past=new Date(Date.now()-60_000);writeFileSync(old,"my own work\n");utimesSync(old,past,past);
  mkdirSync(join(tree,".cache","f","boot"),{recursive:true});writeFileSync(marker,JSON.stringify({version:1,sequence:1,by:"join",atMs:Date.now()}));
  for(let round=0;round<6&&existsSync(marker);round++){await publishOnceV1(b);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);await publishOnceV1(b);
  expect(published()).toEqual(["mine.txt"]);expect(existsSync(old)).toBe(true);
 }finally{await closeReplicaV1(b);}
});
