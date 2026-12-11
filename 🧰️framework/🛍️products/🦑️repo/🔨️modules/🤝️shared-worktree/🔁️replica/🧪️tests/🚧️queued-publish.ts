/** 🚧️ Contract: a path whose head waits in the apply queue keeps a tracked file, a deleted head and an untracked content the head replaced out of the publish; the TypeScript daemon resolves a concurrent edit of other content by catching up first (fence, hold-back, `lost/`), the Rust engine publishes it on top (engine lineage fixture, scenario "a blind put of new content is not stale"); both never publish an older content again.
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

async function publishedOver(local:string):Promise<number>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now();
 const put=async(text:string,offset:number,base:string|null):Promise<void>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 await put("one\n",-9000,null);await put("two\n",-8000,sha("one\n"));await put("three\n",-7000,sha("two\n"));
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  await refreshV1(replica);
  const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,local);utimesSync(file,1_700_000_001,1_700_000_001);
  expect(replica.queue.has(path)).toBe(true);
  let published=(await publishOnceV1(replica,undefined,[path])).published;
  for(let turn=0;turn<3&&published===0;turn++){await followOnceV1(replica);published+=(await publishOnceV1(replica,undefined,[path])).published;}
  return published;
 }finally{await closeReplicaV1(replica);}
}

test("an untracked file with a content two versions older than the queued head does not publish in any turn",async()=>{expect(await publishedOver("one\n")).toBe(0);},120_000);
