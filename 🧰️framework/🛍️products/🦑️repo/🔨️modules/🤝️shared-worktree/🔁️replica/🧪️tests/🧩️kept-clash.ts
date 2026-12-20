/** 🧩️ Contract: a kept local edit whose applied base is older than the head of another person's edit is judged by its base (the base survives the keep, a restart and a checkpoint): a clean merge is written and published with the head as its base while the original bytes go to lost/ (d1 older, d3 newer); a clash (same lines, d2 older, d4 newer) or a base whose bytes are gone raises a conflict in EN and DE naming the path, both versions and the copies, and the outcome is the one verdict row of the clash policy (today: the local edit on top of the head, the head under lost/).
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `KeptClashCase` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {appendEventsV1,blobPathV1,formatHlcV1,readEventSpansV1,readHeadV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,refreshV1} from "../🟦️.ts";
import {dropBlindJournalV1} from "../🕳️blind-journal/🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-clash-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/z.ts",B0="l1\nl2\nl3\nl4\n";

type Row={sent:(string|null)[];disk:string;lost:string[];messages:string[]};

async function return_(L1:string,H:string,newer:boolean,options:{restart?:boolean;dropBase?:boolean}={}):Promise<Row>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),messages:string[]=[];
 const put=async(text:string,ms:number,base:string|null)=>{const blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,"good",sha(text),blob);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 const open=()=>openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string})=>{if(event.event==="held-back"&&event.message!==undefined)messages.push(event.message);});
 let replica=await open();
 const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});
 try{
  await put(B0,now-700_000,null);await refreshV1(replica);await followOnceV1(replica);
  expect(readFileSync(file,"utf8")).toBe(B0);
  await put(H,now-1000,sha(B0));await refreshV1(replica);
  writeFileSync(file,L1);const stamp=(newer?now+30_000:now-300_000)/1000;utimesSync(file,stamp,stamp);
  if(options.dropBase===true)rmSync(blobPathV1(store,sha(B0)),{force:true});
  await followOnceV1(replica);
  if(options.restart===true){await closeReplicaV1(replica);replica=await open();}
  for(let turn=0;turn<4;turn++){await publishOnceV1(replica,undefined,[path]);await followOnceV1(replica);}
  const head=await readHeadV1(store,"c"),sent:(string|null)[]=[];
  if(head!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,head)).events)if(event.path===path)sent.push(event.base===null?null:event.base.slice(0,8));
  const lost:string[]=[],walk=(directory:string):void=>{if(!existsSync(directory))return;for(const entry of readdirSync(directory,{withFileTypes:true}))entry.isDirectory()?walk(join(directory,entry.name)):lost.push(readFileSync(join(directory,entry.name),"utf8"));};
  walk(join(tree,".cache","f","lost"));
  return {sent,disk:readFileSync(file,"utf8"),lost:lost.filter(text=>text.includes("l")||text.includes("L")),messages};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

const H1="l1\nl2\nl3\nHHHH\n",L1x="L1xx\nl2\nl3\nl4\n",HC="l1\nHHHH\nl3\nl4\n",LC="l1\nLLLL\nl3\nl4\n";

for(const [name,newer] of [["d1 older",false],["d3 newer",true]] as const)
 test(`${name}, different lines: the merge is written, published with the head as its base, the original bytes are under lost`,async()=>{
  const row=await return_(L1x,H1,newer);
  expect(row.sent).toEqual([sha(H1).slice(0,8)]);expect(row.disk).toBe("L1xx\nl2\nl3\nHHHH\n");expect(row.lost).toContain(L1x);
 },120_000);

test("d2 older, same lines: last writer wins per path, the head stays, the local bytes are under lost, a conflict in EN and DE names the path, both versions and the copy",async()=>{
 const row=await return_(LC,HC,false);
 const message=row.messages.find(each=>each.includes("clash"))??"";
 expect(message).toContain(path);expect(message).toContain("Konflikt");expect(message).toContain(sha(LC).slice(0,12));expect(message).toContain(sha(HC).slice(0,12));expect(message).toContain("lost/");
 expect(row.sent).toEqual([]);expect(row.disk).toBe(HC);expect(row.lost).toContain(LC);
},120_000);

test("d4 newer, same lines: the local edit goes on top of the head, the head is under lost, a conflict is reported",async()=>{
 const row=await return_(LC,HC,true);
 const message=row.messages.find(each=>each.includes("clash"))??"";
 expect(message).toContain(path);expect(message).toContain("Konflikt");expect(message).toContain(sha(LC).slice(0,12));expect(message).toContain(sha(HC).slice(0,12));
 expect(row.sent).toEqual([null]);expect(row.disk).toBe(LC);expect(row.lost).toContain(HC);
},120_000);

test("the applied base survives a restart between the keep and the publish: the clean merge is still published with the head as base",async()=>{
 const row=await return_(L1x,H1,false,{restart:true});
 expect(row.sent).toEqual([sha(H1).slice(0,8)]);expect(row.disk).toBe("L1xx\nl2\nl3\nHHHH\n");
},120_000);

test("an applied base whose bytes are gone from the store is a clash, visibly",async()=>{
 const row=await return_(L1x,H1,false,{dropBase:true});
 expect(row.messages.some(each=>each.includes("clash")&&each.includes("Konflikt"))).toBe(true);expect(row.sent).toEqual([]);
},120_000);

test("X, Y, X again: the first appearance of the head content ever decides older and newer, so the author's edit made after X first appeared wins over a later republish of X",async()=>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),day=86_400_000;
 const W="l1\nl2\nl3\nl4\n",X="l1\nXXXX\nl3\nl4\n",Y="l1\nYYYY\nl3\nl4\n",L="l1\nLLLL\nl3\nl4\n";
 const put=async(origin:string,text:string,ms:number,base:string|null)=>{const blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,origin,sha(text),blob);await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms,counter:0},origin),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 const messages:string[]=[],replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string;reason?:string})=>{messages.push(`${event.event}:${event.reason??""}`);});
 const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});
 try{
  await put("good",W,now-3*day,null);await refreshV1(replica);await followOnceV1(replica);
  await put("good",X,now-2*day,sha(W));await put("good",Y,now-12*3_600_000,sha(X));await put("other",X,now-3_600_000,sha(Y));await refreshV1(replica);
  writeFileSync(file,L);const stamp=(now-day)/1000;utimesSync(file,stamp,stamp);
  await followOnceV1(replica);
  for(let turn=0;turn<4;turn++){await publishOnceV1(replica,undefined,[path]);await followOnceV1(replica);}
  const head=await readHeadV1(store,"c"),sent:(string|null)[]=[];
  if(head!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,head)).events)if(event.path===path)sent.push(event.base===null?null:event.base.slice(0,8));
  expect(sent.length).toBe(1);expect(readFileSync(file,"utf8")).toBe(L);
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
},120_000);
