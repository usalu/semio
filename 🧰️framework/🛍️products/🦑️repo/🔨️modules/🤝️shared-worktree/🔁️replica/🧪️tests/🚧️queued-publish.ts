/** 🚧️ Contract: a put without a base on a path whose head waits in the apply queue was written without having seen the head, so it is held (whatever its content or stamp) until the head is applied and is then an ordinary local edit on it: identical content is dropped, other content publishes with the head as its base. A tracked file and a deleted head wait as well; the TypeScript daemon resolves the concurrent edit afterwards by catching up first (fence, hold-back, `lost/`), the Rust engine publishes it on top.
 * @see ../⚙️engine/🧪️tests/🧫️fixtures/🧬️lineage.json */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,refreshV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-queued-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/notes.txt";

async function publishedOver(local:string,elsewhere?:string,stamp:number=1_700_000_001):Promise<number>{
 let announced=0;
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now();
 const put=async(text:string,offset:number,base:string|null,at:string=path):Promise<void>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},"good"),operation:"put",path:at,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 await put("one\n",-9000,null);if(elsewhere!==undefined)await put(elsewhere,-9500,null,"🎣️tiers/other.txt");await put("two\n",-8000,sha("one\n"));await put("three\n",-7000,sha("two\n"));
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},event=>{if(event.event==="published")announced+=event.count??0;});
 try{
  await refreshV1(replica);
  const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,local);utimesSync(file,stamp,stamp);
  expect(replica.queue.has(path)).toBe(true);
  await publishOnceV1(replica,undefined,[path]);
  for(let turn=0;turn<3&&announced===0;turn++){await followOnceV1(replica);await publishOnceV1(replica,undefined,[path]);}
  return announced;
 }finally{await closeReplicaV1(replica);}
}

test("an untracked file with a content two versions older than the queued head does not publish in any turn",async()=>{expect(await publishedOver("one\n")).toBe(0);},120_000);

test("an untracked file with a content another machine already published, none of the path's own history, does not publish in any turn (the ring is not the evidence)",async()=>{expect(await publishedOver("a copy kept elsewhere\n","a copy kept elsewhere\n")).toBe(0);},120_000);

test("an untracked file with new content on a queued path is held over a head this replica never applied, whatever its stamp: nothing is published",async()=>{expect(await publishedOver("work nobody had\n","a copy kept elsewhere\n",Date.now()/1000)).toBe(0);},120_000);

test("an untracked file with new content and a stamp forty days before the head is a stale copy, however old, and does not publish",async()=>{expect(await publishedOver("work nobody had\n","a copy kept elsewhere\n",Date.now()/1000-3_456_000)).toBe(0);},120_000);

test("a blind put of new content on a queued path publishes nothing before the head applies",async()=>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now();
 const put=async(text:string,offset:number,base:string|null):Promise<void>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 await put("one\n",-9000,null);await put("two\n",-8000,sha("one\n"));
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  await refreshV1(replica);
  const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"two\n");
  expect(replica.queue.has(path)).toBe(true);
  expect((await publishOnceV1(replica,undefined,[path])).published).toBe(0);
  await followOnceV1(replica);
  expect((await publishOnceV1(replica,undefined,[path])).published).toBe(0);
 }finally{await closeReplicaV1(replica);}
},120_000);
