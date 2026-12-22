/** 🕳️ Contract: a replica that lost its register or its manifest (a state reload, a rebaseline, a corrupt checkpoint) publishes nothing for a file that equals the fleet head of its path and nothing for an older content of the path on no base, whatever its own state says; new content still publishes. The 2026-12-20 flood of g1-m04 (189,589 blind puts, 189,226 of them equal to the fleet head) is the recorded case.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `BlindPutCase` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {appendEventsV1,formatHlcV1,readHeadV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,openReplicaV1,publishOnceV1,refreshV1} from "../🟦️.ts";
import {dropBlindJournalV1} from "../🕳️blind-journal/🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-blind-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/notes.txt";

const pick=(row:{published:number;events:number}):{published:number;events:number}=>({published:row.published,events:row.events});
type Loss="both"|"register";

async function publishedAfterLoss(local:string,loss:Loss):Promise<{published:number;events:number;lost:boolean}>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now();
 const put=async(text:string,offset:number,base:string|null):Promise<void>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 await put("one\n",-9000,null);await put("two\n",-8000,sha("one\n"));
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  await refreshV1(replica);
  const known=[...replica.manifest.ids()];
  for(const id of known){replica.files.clearId(id);replica.queue.removeId(id);if(loss==="both")replica.manifest.clearId(id);}
  const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,local);
  const result=await publishOnceV1(replica,undefined,[path]);
  return {published:result.published,events:(await readHeadV1(store,"c"))?.events??0,lost:existsSync(join(tree,".cache","f","lost"))};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

test("a file equal to the fleet head is not published when the register and the manifest are lost",async()=>{expect(pick(await publishedAfterLoss("two\n","both"))).toEqual({published:0,events:0});},120_000);

test("a file equal to the fleet head is not published when only the register is lost",async()=>{expect(pick(await publishedAfterLoss("two\n","register"))).toEqual({published:0,events:0});},120_000);

test("an older content on no base is not published over the newer head when the register and the manifest are lost",async()=>{expect(pick(await publishedAfterLoss("one\n","both"))).toEqual({published:0,events:0});},120_000);

test("new content on a path of the fleet is held when the register and the manifest are lost: the replica never applied that head, so the bytes are kept under lost/ and recorded, whatever the stamp of the file",async()=>{const result=await publishedAfterLoss("work nobody had\n","both");expect(result.published).toBe(0);expect(result.events).toBe(0);expect(result.lost).toBe(true);},120_000);
