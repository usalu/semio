/** 🔗️ Contract: the chain of versions a replica recorded for a path survives a restart, so a put written on a base that the applied version already superseded is recognised as a stale writer (reason `stale-base`, the unedited local bytes kept under `lost/`) after the restart exactly as before it.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `LineageRelationCase`
 * @see ../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/design-lineage-atm.md */
import {lostCopyV1} from "../🗃️lost-layout/🟦️.ts";
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {releaseHeldPutsV1} from "../🚧️quarantine/🟦️.ts";
import {closeReplicaV1,followOnceV1,jumps,openReplicaV1,persist,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-lineage-persist-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/notes.txt";

async function world(){
 const store=temp("store"),tree=temp("tree"),source=temp("blobs"),now=Date.now(),events:ReplicaEventV1[]=[];
 const blob=async(text:string,origin:string):Promise<string>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,origin,sha(text),file);return sha(text);};
 const put=async(origin:string,text:string,offset:number,base:string|null,reassert=false):Promise<void>=>{await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},origin),operation:"put",path,sha256:await blob(text,origin),bytes:text.length,executable:false,...(reassert?{kind:"file" as const,reassert:true as const}:{}),base}]);};
 const open=():Promise<ReplicaV1>=>openReplicaV1({worktree:tree,storeRoot:store,originId:"b",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000},event=>events.push(event));
 return {store,tree,put,open,events};
}

for(const restart of [false,true])test(`a put on a superseded base is a stale writer ${restart?"after":"without"} a restart: the applied bytes are kept under lost and the event names the reason`,async()=>{
 const {tree,put,open,events}=await world();
 let b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await put("good","three\n",-7000,sha("two\n"));await followOnceV1(b);
  if(restart){await persist(b,true);await closeReplicaV1(b);b=await open();}
  await put("m08","four from a stale copy\n",-500,sha("one\n"));await followOnceV1(b);
  const finding=events.find(event=>event.event==="held-back"&&event.reason==="stale-base");
  expect(finding?.path).toBe(path);
  expect(readFileSync(lostCopyV1(b.paths.lost,finding!.hlc!,path),"utf8")).toBe("three\n");
 }finally{await closeReplicaV1(b);}
},120_000);
