/** 🪦️ Contract: an incoming put that republishes a content its path held before the fleet deleted it, on no base, from an origin that did not author the delete (the shape of the g1-m14 events of 2026-12-12 04:26) is held, not applied and audited; a put of new content, a put derived from a base, the author's own put and an explicit `reassert` apply on top of the delete.
 * @see ../../🎣️tiers/🟦️.ts `deletedPutVerdictV1` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {deletedPutVerdictV1} from "../../🎣️tiers/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,type ReplicaEventV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-deleted-put-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/gone.txt";

async function world(){
 const store=temp("store"),tree=temp("tree"),source=temp("blobs"),now=Date.now(),events:ReplicaEventV1[]=[];
 const put=async(origin:string,text:string,offset:number,base:string|null,reassert=false):Promise<void>=>{
  const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,origin,sha(text),file);
  await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},origin),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,...(reassert?{kind:"file" as const,reassert:true as const}:{}),base}]);
 };
 const remove=(origin:string,offset:number,base:string):Promise<void>=>appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},origin),operation:"delete",path,base}]).then(()=>undefined);
 const open=()=>openReplicaV1({worktree:tree,storeRoot:store,originId:"b",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000},event=>events.push(event));
 return {tree,store,put,remove,open,events};
}

test("the verdict holds only a blind put of a past content from a foreign origin without the marker",()=>{
 expect(deletedPutVerdictV1(true,true,false,false)).toBe("hold");
 for(const [past,blind,authored,reassert] of [[false,true,false,false],[true,false,false,false],[true,true,true,false],[true,true,false,true]] as const)expect(deletedPutVerdictV1(past,blind,authored,reassert)).toBe("apply");
});

test("a blind put of a pre-delete content from a foreign origin is held, new content and a reassert apply",async()=>{
 const {tree,put,remove,open,events}=await world();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await put("good","two\n",-8000,sha("one\n"));await followOnceV1(b);
  await remove("good",-7000,sha("two\n"));await followOnceV1(b);
  expect(existsSync(join(tree,path))).toBe(false);
  await put("m14","one\n",-1000,null);await followOnceV1(b);
  expect(existsSync(join(tree,path))).toBe(false);
  expect(events.find(event=>event.event==="stale-put-held")?.origin).toBe("m14");
  const rows=readFileSync(join(tree,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(rows.length).toBe(1);expect(rows[0].head).toBe("delete");expect(rows[0].sha256).toBe(sha("one\n"));
  await put("fresh","brand new\n",-500,null);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("brand new\n");
 }finally{await closeReplicaV1(b);}
});

test("a restore under the explicit marker and the author's own put apply on top of the delete",async()=>{
 const {tree,put,remove,open}=await world();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await remove("good",-8000,sha("one\n"));await followOnceV1(b);
  expect(existsSync(join(tree,path))).toBe(false);
  await put("restorer","one\n",-1000,null,true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\n");
  await remove("good",-900,sha("one\n"));await followOnceV1(b);
  await put("good","one\n",-100,null);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\n");
 }finally{await closeReplicaV1(b);}
});

test("a replica that applied the delete publishes its restore of the old content under the marker",async()=>{
 const {tree,store,put,remove,open}=await world();
 const b=await open();
 try{
  await put("good","one\n",-9000,null);await followOnceV1(b);
  await remove("good",-8000,sha("one\n"));await followOnceV1(b);
  expect(existsSync(join(tree,path))).toBe(false);
  mkdirSync(join(tree,"🎣️tiers"),{recursive:true});writeFileSync(join(tree,path),"one\n");
  await publishOnceV1(b);
  const segments=join(store,"v1","origins","b","segments"),rows=readdirSync(segments).flatMap(name=>readFileSync(join(segments,name),"utf8").trim().split("\n")).filter(line=>line.length>0).map(line=>JSON.parse(line));
  const restore=rows.find(row=>row.path===path&&row.operation==="put");
  expect(restore?.reassert).toBe(true);
 }finally{await closeReplicaV1(b);}
});
