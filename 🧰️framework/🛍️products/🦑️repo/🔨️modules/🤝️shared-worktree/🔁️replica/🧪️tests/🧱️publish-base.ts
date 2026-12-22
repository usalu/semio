/** 🧱️ Contract: a put is judged by the base it is written on against the head of its path at publish time, whatever its stamp. New content on no base over a newer head is held (case A of 2026-12-20), the previous version written back on the applied head by a file that predates the head is the old file and not published (case B) while the file is older than the head, in a running replica a write with an old stamp after the apply is decided by its content and goes out, an edit on a base older than the head is merged when the lines do not clash and held as a recorded conflict when they do; the head is never replaced and the local bytes stay under `lost/`. An edit on the applied head, a deliberate revert on the applied head and a new path still publish.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `PublishBaseCase` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {appendEventsV1,blobPathV1,formatHlcV1,readHeadV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,holdKeptEditV1,openReplicaV1,plain,publishOnceV1,refreshV1,setFile} from "../🟦️.ts";
import {dropBlindJournalV1} from "../🕳️blind-journal/🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-base-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/notes.txt";

type Applied="none"|"head"|"base";

const ledgerOf=(tree:string):{path:string;loserSha256:string;retrievable:boolean}[]=>{const file=join(tree,".cache","f","conflicts.json");return existsSync(file)?(JSON.parse(readFileSync(file,"utf8")) as {conflicts:{path:string;loserSha256:string;retrievable:boolean}[]}).conflicts:[];};
const assertHeadRecorded=(rows:{path:string;loserSha256:string;retrievable:boolean}[],store:string,head:string):void=>{
 expect(rows.filter(row=>row.path===path&&row.loserSha256===sha(head)&&row.retrievable).length).toBe(1);
 expect(readFileSync(blobPathV1(store,sha(head)),"utf8")).toBe(head);
};

async function scenario(versions:readonly string[],local:string,applied:Applied,stampOffsetMs:number|null,rowAheadMs:number=0):Promise<{published:number;events:number;disk:string;lost:boolean;second:number;ledger:{path:string;loserSha256:string;retrievable:boolean}[];store:string}>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now();
 let previous:string|null=null;
 for(const [index,text] of versions.entries()){
  const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);
  await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now-20_000+index*1000,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base:previous===null?null:sha(previous)}]);
  previous=text;
 }
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  await refreshV1(replica);
  const id=replica.book.find(path)!,head=replica.manifest.get(path)!;
  replica.queue.removeId(id);replica.files.clearId(id);
  const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,local);
  if(stampOffsetMs!==null){const at=(now+stampOffsetMs)/1000;utimesSync(file,at,at);}
  if(applied!=="none"){
   const row=applied==="head"?head:{hlc:formatHlcV1({ms:now-20_000+(versions.length-2)*1000,counter:0},"good"),operation:"put" as const,sha256:sha(versions[versions.length-2]!),bytes:versions[versions.length-2]!.length,executable:false};
   setFile(replica,path,{...plain(row as never),mtimeMs:statSync(file).mtimeMs+rowAheadMs,seenMs:now});
  }
  const first=await publishOnceV1(replica,undefined,[path]);
  const mid=readFileSync(file,"utf8");
  const events=(await readHeadV1(store,"c"))?.events??0;
  const second=(await publishOnceV1(replica,undefined,[path])).published;
  return {published:first.published,events,disk:mid,lost:existsSync(join(tree,".cache","f","lost")),second,ledger:ledgerOf(tree),store};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

test("case A: new content on no base over the head of another origin is held, the local bytes are kept under lost",async()=>{
 const result=await scenario(["one\n","two\n"],"work nobody had\n","none",null);
 expect(result.published).toBe(0);expect(result.events).toBe(0);expect(result.lost).toBe(true);
},120_000);

test("case B: the previous version on the applied head, written by a file that predates the head, is the old file and is not published",async()=>{
 const result=await scenario(["one\n","two\n"],"one\n","head",-3_600_000);
 expect(result.published).toBe(0);expect(result.events).toBe(0);
},120_000);

test("case B: the previous version in a file older than the register row of the applied head, stamped after the head, goes out in a running replica: the content decides, not the stamp",async()=>{
 const result=await scenario(["one\n","two\n"],"one\n","head",5_000,10_000);
 expect(result.published).toBe(1);expect(result.events).toBe(1);expect(result.disk).toBe("one\n");
 assertHeadRecorded(result.ledger,result.store,"two\n");
},120_000);

test("a deliberate revert on the applied head, written after the head, still publishes",async()=>{
 expect((await scenario(["one\n","two\n"],"one\n","head",5_000)).published).toBe(1);
},120_000);

test("an edit on the applied head still publishes",async()=>{
 expect((await scenario(["one\n","two\n"],"two\nthree\n","head",5_000)).published).toBe(1);
},120_000);

test("an edit on a base older than the head merges when the lines do not clash and publishes on the head in the next round",async()=>{
 const result=await scenario(["a\nb\nc\n","a\nb\nc\nd\n"],"A\nb\nc\n","base",5_000);
 expect(result.published).toBe(0);expect(result.disk).toBe("A\nb\nc\nd\n");expect(result.second).toBe(1);
},120_000);

test("an edit on a base older than the head is held as a recorded conflict when the lines clash, the head stays",async()=>{
 const result=await scenario(["a\nb\nc\n","a\nb\nX\n"],"a\nb\nY\n","base",5_000);
 expect(result.published).toBe(0);expect(result.events).toBe(0);expect(result.lost).toBe(true);
},120_000);

test("a new path still publishes",async()=>{
 const store=temp("store"),tree=temp("tree");
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  writeFileSync(join(tree,"fresh.txt"),"brand new\n");
  expect((await publishOnceV1(replica,undefined,["fresh.txt"])).published).toBe(1);
 }finally{await closeReplicaV1(replica);}
},120_000);

test("case B: a restore of the previous version written right after an own publish of the head publishes",async()=>{
 const store=temp("store"),tree=temp("tree");
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  const target=join(tree,path);mkdirSync(dirname(target),{recursive:true});
  for(const text of ["one\n","two\n"]){writeFileSync(target,text);expect((await publishOnceV1(replica,undefined,[path])).published).toBe(1);}
  writeFileSync(target,"one\n");
  expect((await publishOnceV1(replica,undefined,[path])).published).toBe(1);
 }finally{await closeReplicaV1(replica);}
},120_000);

async function queuedOver(stampMs:(now:number)=>number):Promise<{published:number;later:number;disk:string;mid:string;lost:boolean;held:boolean}>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now();
 let previous:string|null=null,held=false;
 for(const [index,text] of ["one\n","two\n","three\n"].entries()){
  const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);
  await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now-9000+index*1000,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base:previous===null?null:sha(previous)}]);
  previous=text;
 }
 let announced=0;
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},event=>{if(event.event==="published")announced+=event.count??0;if(event.event==="held-back"&&event.message?.includes("Konflikt"))held=true;});
 try{
  await refreshV1(replica);
  const target=join(tree,path);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,"work nobody had\n");const at=stampMs(now)/1000;utimesSync(target,at,at);
  for(let turn=0;turn<3;turn++){await followOnceV1(replica);await publishOnceV1(replica,undefined,[path]);}
  const first=announced,mid=readFileSync(target,"utf8"),lostKept=existsSync(join(tree,".cache","f","lost"));
  writeFileSync(target,"work nobody had, saved again\n");
  const later=(await publishOnceV1(replica,undefined,[path])).published;
  return {published:first,later,disk:readFileSync(target,"utf8"),mid,lost:lostKept,held};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

for(const [name,stamp] of [["40 days",(now:number)=>now-3_456_000_000],["one hour",(now:number)=>now-3_600_000]] as const)
 test(`a local file saved ${name} before a foreign head is held with a conflict in EN and DE, replaced by the head with its bytes under lost/, and a later save publishes`,async()=>{
  const result=await queuedOver(stamp);
  expect(result.published).toBe(0);expect(result.held).toBe(true);expect(result.mid).toBe("three\n");expect(result.lost).toBe(true);expect(result.disk).toBe("work nobody had, saved again\n");expect(result.later).toBe(1);
 },120_000);

test("a held local file that changed again between the decision and the replacement is not replaced and not lost",async()=>{
 const store=temp("store"),tree=temp("tree");
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  const target=join(tree,path);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,"decided bytes\n");
  const decided={mtimeMs:statSync(target).mtimeMs,bytes:statSync(target).size},head={hlc:formatHlcV1({ms:Date.now(),counter:0},"good"),operation:"put" as const,sha256:sha("head\n"),bytes:5,executable:false};
  writeFileSync(target,"changed after the decision, longer\n");
  expect(await holdKeptEditV1(replica,path,sha("decided bytes\n"),head,decided)).toBe("changed");
  expect(readFileSync(target,"utf8")).toBe("changed after the decision, longer\n");
  expect(replica.queue.has(path)).toBe(false);
  const fresh={mtimeMs:statSync(target).mtimeMs,bytes:statSync(target).size};
  expect(await holdKeptEditV1(replica,path,sha("changed after the decision, longer\n"),head,fresh)).toBe("replaced");
  expect(existsSync(join(tree,".cache","f","lost"))).toBe(true);
 }finally{await closeReplicaV1(replica);}
},120_000);

test("a synthetic stamp (below the floor of the stale-base policy) is no evidence: new content over a head this replica never applied is held, not published",async()=>{
 const result=await queuedOver(()=>1_700_000_001_000);
 expect(result.published).toBe(0);
},120_000);

async function republished(local:string,stampMs:number):Promise<{published:number;ledger:{path:string;loserSha256:string;retrievable:boolean}[];store:string}>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now();
 const base="a\n";
 const file0=join(source,sha(base));writeFileSync(file0,base);await writeBlobV1(store,"good",sha(base),file0);
 await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now-3_600_000,counter:0},"good"),operation:"put",path,sha256:sha(base),bytes:base.length,executable:false,base:null}]);
 await appendEventsV1(store,"other",[{version:1,hlc:formatHlcV1({ms:now-1000,counter:0},"other"),operation:"put",path,sha256:sha(base),bytes:base.length,executable:false,base:null}]);
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  await refreshV1(replica);
  const id=replica.book.find(path)!,head=replica.manifest.get(path)!;
  replica.queue.removeId(id);
  const target=join(tree,path);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,base);
  setFile(replica,path,{...plain(head),mtimeMs:statSync(target).mtimeMs,seenMs:now});
  writeFileSync(target,local);const at=(now+stampMs)/1000;utimesSync(target,at,at);
  return {published:(await publishOnceV1(replica,undefined,[path])).published,ledger:ledgerOf(tree),store};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

test("case C: an edit written after the content began but before another origin republished it unchanged is an edit and publishes",async()=>{
 expect((await republished("a\nb\n",-600_000)).published).toBe(1);
},120_000);

test("case C: a file older than the first event of its content goes out in a running replica: the content decides, not the stamp",async()=>{
 const result=await republished("a\nb\n",-7_200_000);
 expect(result.published).toBe(1);assertHeadRecorded(result.ledger,result.store,"a\n");
},120_000);
