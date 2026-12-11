/** 🕳️ Contract: a live manifest put that the tree lacks and the local state never held is looked after by `absentHeadVerdictV1`: a head of a held origin is only counted, an applicable put with its blob is queued through the normal apply path, one without its blob raises a bilingual `manifest-absent` finding, and no delete is ever published for it.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `AbsentHeadCase` */
import {createHash} from "node:crypto";
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {foldEventsV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,openReplicaV1,publishOnceV1,reconcileAbsentV1,type ReplicaEventV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-absent-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("an absent manifest put is held, queued with its blob or named without it, and never deleted",async()=>{
 const store=temp("store"),fresh=temp("fresh"),apply=temp("apply"),events:ReplicaEventV1[]=[];
 const options=(worktree:string,originId:string)=>({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:50});
 for(const [origin,body] of [["old",{}],["fresh",{publishCode:2}]] as const){const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"attest.json"),JSON.stringify({originId:origin,...body}));}
 writeFileSync(join(fresh,"present.txt"),"has its blob\n");
 const writer=await openReplicaV1(options(fresh,"fresh"),()=>{}),reader=await openReplicaV1(options(apply,"apply"),event=>{events.push(event);});
 try{
  await publishOnceV1(writer);
  const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
  const put=(path:string,text:string,origin:string,counter:number)=>({version:1 as const,hlc:`1796970000000-00000${counter}-${origin}`,operation:"put" as const,path,sha256:sha(text),bytes:Buffer.byteLength(text),base:null});
  foldEventsV1(reader.manifest,[put("present.txt","has its blob\n","fresh",1),put("held.txt","held\n","old",2),put("blobless.txt","no blob\n","fresh",3),{version:1,hlc:"1796970000000-000004-fresh",operation:"delete",path:"gone.txt",base:null}]);
  const report=await reconcileAbsentV1(reader,256,0);
  expect(report).toEqual({held:1,materialised:1,missing:1});
  expect(reader.queue.hasId(reader.book.intern("present.txt"))).toBe(true);
  expect(reader.queue.hasId(reader.book.intern("held.txt"))).toBe(false);
  const finding=events.find(event=>event.event==="error"&&event.path==="blobless.txt");
  expect(finding?.message).toContain("Das Manifest enthält blobless.txt");
  expect(events.some(event=>event.path==="gone.txt")).toBe(false);
 }finally{await closeReplicaV1(writer);await closeReplicaV1(reader);}
},120_000);
