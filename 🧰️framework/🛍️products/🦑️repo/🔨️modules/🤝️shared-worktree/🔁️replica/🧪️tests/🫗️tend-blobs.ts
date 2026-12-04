import {afterAll,expect,spyOn,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {blobPathV1} from "../../📒️journal/🟦️.ts";
import {writeWantsV1} from "../🩹️blobs/🟦️.ts";
import {tendBlobsV1} from "../🛬️materialise/🟦️.ts";
import {closeReplicaV1,openReplicaV1,publishOnceV1,type ReplicaEventV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-tend-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");

test("the tend answers every want of the fleet in one pass over the manifest: it repairs the blob this machine holds, skips the ones it does not, pauses a repaired hash and builds no id array per want",async()=>{
 const store=temp("store"),worktree=temp("a"),events:ReplicaEventV1[]=[];
 const replica=await openReplicaV1({worktree,storeRoot:store,originId:"a",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0},event=>events.push(event));
 try{
  for(let index=0;index<200;index++){mkdirSync(join(worktree,"tree"),{recursive:true});writeFileSync(join(worktree,"tree",`${index}.txt`),`file ${index}\n`);}
  await publishOnceV1(replica);
  const held=sha("file 7\n"),blob=blobPathV1(store,held);
  expect(readFileSync(blob,"utf8")).toBe("file 7\n");
  writeFileSync(blob,"damaged");
  mkdirSync(join(store,"v1","origins","b"),{recursive:true});
  const missing=Array.from({length:63},(_,index)=>({sha256:sha(`absent ${index}`),path:`absent/${index}`}));
  await writeWantsV1(store,{version:1,originId:"b",wallMs:1,wants:[...missing,{sha256:held,path:"tree/7.txt"}]});
  const ids=spyOn(replica.manifest,"ids");
  try{
   expect(await tendBlobsV1(replica)).toEqual({announced:0,repaired:1});
   expect(ids).not.toHaveBeenCalled();
  }finally{ids.mockRestore();}
  expect(readFileSync(blob,"utf8")).toBe("file 7\n");
  expect(events.filter(event=>event.event==="blob-repaired").map(event=>[event.path,event.reason])).toEqual([["tree/7.txt",held]]);
  writeFileSync(blob,"damaged again");
  expect(await tendBlobsV1(replica)).toEqual({announced:0,repaired:0});
  expect(readFileSync(blob,"utf8")).toBe("damaged again");
 }finally{await closeReplicaV1(replica);}
},120_000);
