/** 🧩️ Contract: a kept local edit whose applied base is older than the head of another person's edit is judged by its base (the base survives the keep, a restart and a checkpoint): a clean merge is written and published with the head as its base while the original bytes go to lost/ (d1 older, d3 newer); a clash (same lines, d2 older, d4 newer) or a base whose bytes are gone raises a conflict in EN and DE naming the path, both versions and the copies, and the outcome is the one verdict row of the clash policy (today: the local edit on top of the head, the head under lost/).
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `KeptClashCase` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {execFileSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {appendEventsV1,blobPathV1,formatHlcV1,listOriginsV1,readEventSpansV1,readHeadV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,markResumedV1,openReplicaV1,publishOnceV1,refreshV1} from "../🟦️.ts";
import {dropBlindJournalV1} from "../🕳️blind-journal/🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-clash-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/z.ts",B0="l1\nl2\nl3\nl4\n";

type Row={sent:(string|null)[];disk:string;lost:string[];messages:string[]};

/** 🛡️ The invariant of the publish: no put over a path that already has a fleet head is published without a base. Scans the journals of every origin of the store and throws on a put with `base: null` that has an earlier put of a different content at its path. */
async function assertNoBlindPuts(store:string):Promise<void>{
 const rows=new Map<string,{hlc:string;sha:string;base:string|null}[]>();
 for(const origin of await listOriginsV1(store)){
  const head=await readHeadV1(store,origin);if(head===undefined)continue;
  for(const event of (await readEventSpansV1(store,origin,undefined,undefined,head)).events){
   if(event.operation!=="put"||event.path.startsWith(".git/")||event.path.startsWith(".cache/"))continue;
   const list=rows.get(event.path)??[];list.push({hlc:event.hlc,sha:event.sha256!,base:event.base??null});rows.set(event.path,list);
  }
 }
 for(const [path,list] of rows){
  list.sort((one,two)=>one.hlc<two.hlc?-1:one.hlc>two.hlc?1:0);
  list.forEach((row,index)=>{if(row.base===null&&index>0&&list[index-1]!.sha!==row.sha)throw Error(`a put without a base over the head of ${path}: ${JSON.stringify(row)} over ${JSON.stringify(list[index-1])}`);});
 }
}

async function return_(L1:string,H:string,newer:boolean,options:{restart?:boolean;dropBase?:boolean;prior?:string;neverApplied?:boolean;dropState?:boolean;commit?:boolean;ageMs?:number;middle?:string}={}):Promise<Row>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),messages:string[]=[];
 const put=async(text:string,ms:number,base:string|null)=>{const blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,"good",sha(text),blob);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 const open=()=>openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string})=>{if(event.event==="held-back"&&event.message!==undefined)messages.push(event.message);});
 let replica=await open();
 const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});
 try{
  if(options.prior!==undefined)await put(options.prior,now-900_000,null);
  await put(B0,now-700_000,options.prior===undefined?null:sha(options.prior));await refreshV1(replica);
  if(options.neverApplied!==true){await followOnceV1(replica);expect(readFileSync(file,"utf8")).toBe(B0);}
  if(options.dropState===true){await closeReplicaV1(replica);for(const name of readdirSync(join(tree,".cache","f")))if(!name.includes("machine")&&name!=="home.json"&&name!=="lost")rmSync(join(tree,".cache","f",name),{recursive:true,force:true});replica=await open();await refreshV1(replica);await followOnceV1(replica);}
  if(options.middle!==undefined)await put(options.middle,now-5000,sha(B0));
  await put(H,now-1000,sha(options.middle??B0));await refreshV1(replica);
  writeFileSync(file,L1);const stamp=(options.ageMs!==undefined?now-options.ageMs:newer?now+30_000:now-300_000)/1000;utimesSync(file,stamp,stamp);
  if(options.commit===true){const git=(...args:string[])=>execFileSync("git",["-c","core.fsmonitor=false","-c","commit.gpgsign=false","-c","user.name=t","-c","user.email=t@t",...args],{cwd:tree,stdio:"ignore"});git("init","-q");git("add","-A");git("commit","-q","-m","local");}
  if(options.dropBase===true)rmSync(blobPathV1(store,sha(B0)),{force:true});
  await followOnceV1(replica);
  if(options.restart===true){await closeReplicaV1(replica);replica=await open();}
  for(let turn=0;turn<4;turn++){await publishOnceV1(replica,undefined,[path]);await followOnceV1(replica);}
  const head=await readHeadV1(store,"c"),sent:(string|null)[]=[];
  if(head!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,head)).events)if(event.path===path)sent.push(event.base===null?null:event.base.slice(0,8));
  const lost:string[]=[],walk=(directory:string):void=>{if(!existsSync(directory))return;for(const entry of readdirSync(directory,{withFileTypes:true}))entry.isDirectory()?walk(join(directory,entry.name)):lost.push(readFileSync(join(directory,entry.name),"utf8"));};
  walk(join(tree,".cache","f","lost"));
  await assertNoBlindPuts(store);
  return {sent,disk:readFileSync(file,"utf8"),lost:lost.filter(text=>text.includes("l")||text.includes("L")),messages};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

const H1="l1\nl2\nl3\nHHHH\n",L1x="L1xx\nl2\nl3\nl4\n",HC="l1\nHHHH\nl3\nl4\n",LC="l1\nLLLL\nl3\nl4\n";

for(const [name,newer] of [["d1 older",false],["d3 newer",true]] as const)
 test(`${name}, different lines: the merge is written, published with the head as its base, the original bytes are under lost`,async()=>{
  const row=await return_(L1x,H1,newer);
  expect(row.sent).toEqual([sha(H1).slice(0,8)]);expect(row.disk).toBe("L1xx\nl2\nl3\nHHHH\n");expect(row.lost).toContain(L1x);
 },120_000);

test("d2 older stamp, same lines, written after the apply: the edit goes on top of the head whatever its stamp says, the head is under lost, a conflict in EN and DE names the path, both versions and the copy",async()=>{
 const row=await return_(LC,HC,false);
 const message=row.messages.find(each=>each.includes("clash"))??"";
 expect(message).toContain(path);expect(message).toContain("Konflikt");expect(message).toContain(sha(LC).slice(0,12));expect(message).toContain(sha(HC).slice(0,12));expect(message).toContain("lost/");
 expect(row.sent).toEqual([sha(HC).slice(0,8)]);expect(row.disk).toBe(LC);expect(row.lost).toContain(HC);
},120_000);

test("d4 newer, same lines: the local edit goes on top of the head, the head is under lost, a conflict is reported",async()=>{
 const row=await return_(LC,HC,true);
 const message=row.messages.find(each=>each.includes("clash"))??"";
 expect(message).toContain(path);expect(message).toContain("Konflikt");expect(message).toContain(sha(LC).slice(0,12));expect(message).toContain(sha(HC).slice(0,12));
 expect(row.sent).toEqual([sha(HC).slice(0,8)]);expect(row.disk).toBe(LC);expect(row.lost).toContain(HC);
},120_000);

test("the applied base survives a restart between the keep and the publish: the clean merge is still published with the head as base",async()=>{
 const row=await return_(L1x,H1,false,{restart:true});
 expect(row.sent).toEqual([sha(H1).slice(0,8)]);expect(row.disk).toBe("L1xx\nl2\nl3\nHHHH\n");
},120_000);

test("an applied base whose bytes are gone from the store is a clash, visibly",async()=>{
 const row=await return_(L1x,H1,false,{dropBase:true});
 expect(row.messages.some(each=>each.includes("clash")&&each.includes("Konflikt"))).toBe(true);expect(row.sent).toEqual([sha(H1).slice(0,8)]);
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

const OLD="l1\nOLD\nl3\nl4\n",FORTY_DAYS=3_456_000_000,L4="l1\nl2\nl3\nL4xx\n";

test("t1: an old stamp (cp -p, a restored backup) written after the apply with new content goes on top whatever the stamp says",async()=>{
 for(const ageMs of [400_000,FORTY_DAYS]){
  const row=await return_(LC,HC,false,{ageMs});
  expect(row.sent).toEqual([sha(HC).slice(0,8)]);expect(row.disk).toBe(LC);expect(row.lost).toContain(HC);
 }
},120_000);

test("t2: a revert to fleet-known older content after the apply wins whatever the stamp says, and so does a revert to committed git content",async()=>{
 for(const ageMs of [400_000,FORTY_DAYS]){
  const row=await return_(OLD,HC,false,{ageMs,prior:OLD});
  expect(row.sent).toEqual([sha(HC).slice(0,8)]);expect(row.disk).toBe(OLD);expect(row.lost).toContain(HC);
 }
 const committed=await return_(LC,HC,false,{ageMs:400_000,commit:true});
 expect(committed.sent).toEqual([sha(HC).slice(0,8)]);expect(committed.disk).toBe(LC);expect(committed.lost).toContain(HC);
},120_000);

test("t2: known content newer than the applied one that was never applied here is a replay and loses",async()=>{
 const MID="l1\nMID\nl3\nl4\n";
 for(const ageMs of [400_000,FORTY_DAYS]){
  const row=await return_(MID,HC,false,{ageMs,middle:MID});
  expect(row.sent).toEqual([]);expect(row.disk).toBe(HC);expect(row.lost).toContain(MID);
 }
},120_000);

test("t3: a file over a head this replica never applied is held whatever its stamp: the older and the newer both lose to the head with their bytes under lost",async()=>{
 const old=await return_(LC,HC,false,{ageMs:FORTY_DAYS,neverApplied:true});
 expect(old.sent).toEqual([]);expect(old.disk).toBe(HC);expect(old.lost).toContain(LC);
 const fresh=await return_(LC,HC,true,{neverApplied:true});
 expect(fresh.sent).toEqual([]);expect(fresh.disk).toBe(HC);expect(fresh.lost).toContain(LC);
},120_000);

test("t4: a register lost before the edit is rebuilt from the disk content (the applied digest is proven again), so new content written after it goes on top whatever its stamp says",async()=>{
 const row=await return_(LC,HC,false,{ageMs:FORTY_DAYS,dropState:true});
 expect(row.sent).toEqual([sha(HC).slice(0,8)]);expect(row.disk).toBe(LC);
},120_000);

test("t5: the applied digest survives a restart between the keep and the publish, for new content and for a revert",async()=>{
 const top=await return_(LC,HC,false,{ageMs:FORTY_DAYS,restart:true});
 expect(top.sent).toEqual([sha(HC).slice(0,8)]);expect(top.disk).toBe(LC);
 const revert=await return_(OLD,HC,false,{ageMs:FORTY_DAYS,prior:OLD,restart:true});
 expect(revert.sent).toEqual([sha(HC).slice(0,8)]);expect(revert.disk).toBe(OLD);
},120_000);

test("t6: a file equal to the applied digest is no edit and publishes nothing",async()=>{
 const row=await return_(B0,HC,false,{ageMs:FORTY_DAYS});
 expect(row.sent).toEqual([]);expect(row.disk).toBe(HC);
},120_000);

test("t7: new content after the apply that merges cleanly merges first",async()=>{
 const row=await return_(L4,HC,false,{ageMs:FORTY_DAYS});
 expect(row.sent.length).toBe(1);expect(row.disk).toBe("l1\nHHHH\nl3\nL4xx\n");
},120_000);

async function burstReturn(count:number,gapSeconds:number):Promise<{sent:number[];disks:string[];lost:string[];messages:string[];ledger:{path:string;loserSha256:string;retrievable:boolean}[]}>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),messages:string[]=[],names=Array.from({length:count},(_,index)=>`🎣️tiers/burst/f${index}.ts`);
 const put=async(name:string,text:string,ms:number,base:string|null)=>{const blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,"good",sha(text),blob);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms,counter:0},"good"),operation:"put",path:name,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string})=>{if(event.event==="held-back"&&event.message!==undefined)messages.push(event.message);});
 try{
  for(const name of names){await put(name,OLD,now-900_000,null);await put(name,B0,now-700_000,sha(OLD));}
  await refreshV1(replica);await followOnceV1(replica);
  for(const name of names)await put(name,HC,now-1000,sha(B0));
  await refreshV1(replica);
  names.forEach((name,index)=>{const file=join(tree,name);writeFileSync(file,OLD);const stamp=(now-FORTY_DAYS+index*gapSeconds*1000)/1000;utimesSync(file,stamp,stamp);});
  await followOnceV1(replica);
  for(let turn=0;turn<4;turn++){await publishOnceV1(replica,undefined,names);await followOnceV1(replica);}
  const head=await readHeadV1(store,"c"),sent=names.map(()=>0);
  if(head!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,head)).events){const at=names.indexOf(event.path);if(at>=0)sent[at]!++;}
  const lost:string[]=[],walk=(directory:string):void=>{if(!existsSync(directory))return;for(const entry of readdirSync(directory,{withFileTypes:true}))entry.isDirectory()?walk(join(directory,entry.name)):lost.push(readFileSync(join(directory,entry.name),"utf8"));};
  walk(join(tree,".cache","f","lost"));
  const ledgerFile=join(tree,".cache","f","conflicts.json"),ledger=existsSync(ledgerFile)?(JSON.parse(readFileSync(ledgerFile,"utf8")) as {conflicts:{path:string;loserSha256:string;retrievable:boolean}[]}).conflicts:[];
  await assertNoBlindPuts(store);
  return {sent,disks:names.map(name=>readFileSync(join(tree,name),"utf8")),lost,messages,ledger};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

test("burst: three files put back to known older content within two seconds are held as one conflict with a ledger record per file (the m20 case of 03:19:46)",async()=>{
 const row=await burstReturn(3,1);
 expect(row.sent).toEqual([0,0,0]);expect(row.disks.every(text=>text===HC)).toBe(true);
 expect(row.lost.filter(text=>text===OLD).length).toBe(3);
 expect(row.ledger.filter(record=>record.loserSha256===sha(OLD)&&record.retrievable).length).toBe(3);
 const bursts=row.messages.filter(message=>message.includes("put back to known older content"));
 expect(bursts.length).toBe(1);expect(bursts[0]).toContain("Konflikt");expect(bursts[0]).toContain("3 files");
},120_000);

test("burst: two files, or files further apart than the window, still win as undos",async()=>{
 for(const [count,gap] of [[2,1],[3,3]] as const){
  const row=await burstReturn(count,gap);
  expect(row.sent.every(each=>each===1)).toBe(true);expect(row.disks.every(text=>text===OLD)).toBe(true);
  expect(row.messages.some(message=>message.includes("put back to known older content"))).toBe(false);
 }
},120_000);

async function plainBurstReturn(count:number,gapSeconds:number,ageMs:number,own:readonly boolean[]=[],resume:boolean=false):Promise<{headBlob:string;bases:(string|null)[][];sent:number[];disks:string[];lost:string[];messages:string[];ledger:{path:string;loserSha256:string;retrievable:boolean}[]}>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),messages:string[]=[],names=Array.from({length:count},(_,index)=>`🎣️tiers/plain/f${index}.ts`);
 const put=async(name:string,text:string,ms:number,base:string|null,origin:string="good")=>{const blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,origin,sha(text),blob);await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms,counter:0},origin),operation:"put",path:name,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 const openIt=()=>openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string})=>{if(event.event==="held-back"&&event.message!==undefined)messages.push(event.message);});
 let replica=await openIt();
 try{
  for(const [index,name] of names.entries()){await put(name,OLD,now-900_000,null,own[index]===true?"c":"good");await put(name,B0,now-700_000,sha(OLD));await put(name,HC,now-600_000,sha(B0));}
  await refreshV1(replica);await followOnceV1(replica);
  const written=Date.now();
  names.forEach((name,index)=>{const file=join(tree,name);writeFileSync(file,OLD);const stamp=(written-ageMs+index*gapSeconds*1000)/1000;utimesSync(file,stamp,stamp);});
  if(resume){await closeReplicaV1(replica);replica=await openIt();markResumedV1(replica);}
  for(let turn=0;turn<4;turn++){await followOnceV1(replica);await publishOnceV1(replica,undefined,names);}
  await followOnceV1(replica);
  const head=await readHeadV1(store,"c"),sent=names.map(()=>0),bases:(string|null)[][]=names.map(()=>[]);
  if(head!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,head)).events){const at=names.indexOf(event.path);if(at>=0){sent[at]!++;bases[at]!.push(event.base===null?null:event.base.slice(0,8));}}
  const lost:string[]=[],walk=(directory:string):void=>{if(!existsSync(directory))return;for(const entry of readdirSync(directory,{withFileTypes:true}))entry.isDirectory()?walk(join(directory,entry.name)):lost.push(readFileSync(join(directory,entry.name),"utf8"));};
  walk(join(tree,".cache","f","lost"));
  const ledgerFile=join(tree,".cache","f","conflicts.json"),ledger=existsSync(ledgerFile)?(JSON.parse(readFileSync(ledgerFile,"utf8")) as {conflicts:{path:string;loserSha256:string;retrievable:boolean}[]}).conflicts:[];
  await assertNoBlindPuts(store);
  return {headBlob:readFileSync(blobPathV1(store,sha(HC)),"utf8"),bases,sent,disks:names.map(name=>readFileSync(join(tree,name),"utf8")),lost,messages,ledger};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

test("plain burst: three files put back to known older content over an applied head within two seconds are held as one conflict, whatever their stamps say (the m20 case of 03:19:46)",async()=>{
 const row=await plainBurstReturn(3,1,FORTY_DAYS);
 expect(row.sent).toEqual([0,0,0]);expect(row.disks.every(text=>text===HC)).toBe(true);
 expect(row.lost.filter(text=>text===OLD).length).toBe(3);
 expect(row.ledger.filter(record=>record.loserSha256===sha(OLD)&&record.retrievable).length).toBe(3);
 const bursts=row.messages.filter(message=>message.includes("put back to known older content"));
 expect(bursts.length).toBe(1);expect(bursts[0]).toContain("Konflikt");expect(bursts[0]).toContain("3 files");
},120_000);

test("plain burst: a single plain undo, two files, or files further apart than the window still go out",async()=>{
 for(const [count,gap] of [[1,1],[2,1],[3,3]] as const){
  const row=await plainBurstReturn(count,gap,0);
  expect(row.sent.every(each=>each===1)).toBe(true);expect(row.disks.every(text=>text===OLD)).toBe(true);
  expect(row.messages.some(message=>message.includes("put back to known older content"))).toBe(false);
 }
},120_000);

test("a single plain undo stamped 40 days old (cp -p) after the apply goes out with the head as base: the content decides, not the stamp",async()=>{
 const row=await plainBurstReturn(1,1,FORTY_DAYS);
 expect(row.sent).toEqual([1]);expect(row.ledger.filter(record=>record.loserSha256===sha(HC)&&record.retrievable).length).toBe(1);expect(row.headBlob).toBe(HC);expect(row.bases).toEqual([[sha(HC).slice(0,8)]]);expect(row.disks).toEqual([OLD]);expect(row.messages.some(message=>message.includes("put back to known older content"))).toBe(false);
},120_000);

test("a burst of plain re-applies of the writer's own last published content goes out, one foreign older file holds the whole burst (end to end)",async()=>{
 const exempt=await plainBurstReturn(3,1,FORTY_DAYS,[true,true,true]);
 expect(exempt.sent).toEqual([2,2,2]);expect(exempt.disks.every(text=>text===OLD)).toBe(true);
 expect(exempt.messages.some(message=>message.includes("put back to known older content"))).toBe(false);
 const mixed=await plainBurstReturn(3,1,FORTY_DAYS,[true,true,false]);
 expect(mixed.sent).toEqual([1,1,0]);expect(mixed.disks.every(text=>text===HC)).toBe(true);
 expect(mixed.lost.filter(text=>text===OLD).length).toBe(3);expect(mixed.messages.filter(message=>message.includes("put back to known older content")).length).toBe(1);
},120_000);

test("a lone undo with a forty-day stamp goes out in a running replica, the same file after a resume is held with its bytes under lost/ and a ledger row",async()=>{
 const running=await plainBurstReturn(1,1,FORTY_DAYS);
 expect(running.sent).toEqual([1]);expect(running.disks).toEqual([OLD]);
 const resumed=await plainBurstReturn(1,1,FORTY_DAYS,[],true);
 expect(resumed.sent).toEqual([0]);expect(resumed.disks).toEqual([HC]);
 expect(resumed.lost).toContain(OLD);expect(resumed.ledger.some(record=>record.loserSha256===sha(OLD)&&record.retrievable)).toBe(true);
},120_000);

async function deleteHeadReturn(stale:boolean):Promise<{events:{base:string|null;sha:string|undefined}[];exists:boolean;lost:string[];ledger:{loserSha256:string;retrievable:boolean;winnerOperation:string}[]}>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),name="🎣️tiers/gone.ts",FIRST="first content\n",NEW="written anew\n";
 const blob=join(source,sha(FIRST));writeFileSync(blob,FIRST);await writeBlobV1(store,"good",sha(FIRST),blob);
 await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now-700_000,counter:0},"good"),operation:"put",path:name,sha256:sha(FIRST),bytes:FIRST.length,executable:false,base:null}]);
 await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now-600_000,counter:0},"good"),operation:"delete",path:name,base:sha(FIRST)}]);
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  await refreshV1(replica);await followOnceV1(replica);
  const file=join(tree,name);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,stale?FIRST:NEW);
  const at=(stale?now-3_600_000:Date.now()+60_000)/1000;utimesSync(file,at,at);
  for(let turn=0;turn<3;turn++){await publishOnceV1(replica,undefined,[name]);await followOnceV1(replica);}
  const events:{base:string|null;sha:string|undefined}[]=[],head=await readHeadV1(store,"c");
  if(head!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,head)).events)if(event.path===name)events.push({base:event.base??null,sha:event.sha256});
  const lost:string[]=[],walk=(directory:string):void=>{if(!existsSync(directory))return;for(const entry of readdirSync(directory,{withFileTypes:true}))entry.isDirectory()?walk(join(directory,entry.name)):lost.push(readFileSync(join(directory,entry.name),"utf8"));};
  walk(join(tree,".cache","f","lost"));
  const ledgerFile=join(tree,".cache","f","conflicts.json"),ledger=existsSync(ledgerFile)?(JSON.parse(readFileSync(ledgerFile,"utf8")) as {conflicts:{loserSha256:string;retrievable:boolean;winnerOperation:string}[]}).conflicts:[];
  await assertNoBlindPuts(store);
  return {events,exists:existsSync(file),lost,ledger};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

test("a put over a delete that the replica applied names the deleted content as its base",async()=>{
 const row=await deleteHeadReturn(false);
 expect(row.events.length).toBe(1);expect(row.events[0]!.base).toBe(sha("first content\n"));
},120_000);

test("a stale file over a delete head (older than the delete, the reassert case of g1-server) is held with its bytes under lost/ and a ledger row and never resurrects the path",async()=>{
 const row=await deleteHeadReturn(true);
 expect(row.events).toEqual([]);expect(row.exists).toBe(false);expect(row.lost).toContain("first content\n");
 expect(row.ledger.some(record=>record.loserSha256===sha("first content\n")&&record.retrievable)).toBe(true);
},120_000);

test("invariant: no put over an existing head is published without that head as its base on any publish path (table over the worlds of this file)",async()=>{
 for(const ageMs of [400_000,FORTY_DAYS])for(const [local,options] of [[LC,{}],[OLD,{prior:OLD}],[L4,{}],[B0,{}],[LC,{restart:true}],[LC,{neverApplied:true}],[LC,{dropState:true}],[LC,{commit:true}]] as const)await return_(local,HC,false,{ageMs,...options});
 for(const [count,gap,age,own,resume] of [[3,1,FORTY_DAYS,[],false],[3,1,FORTY_DAYS,[true,true,true],false],[3,1,FORTY_DAYS,[true,true,false],false],[1,1,FORTY_DAYS,[],false],[1,1,FORTY_DAYS,[],true],[2,1,0,[],false],[3,3,0,[],false]] as const)await plainBurstReturn(count,gap,age,own,resume);
 for(const [count,gap] of [[3,1],[2,1],[3,3]] as const)await burstReturn(count,gap);
 await deleteHeadReturn(false);await deleteHeadReturn(true);
},300_000);

test("invariant: only the publish round and the reassert construct a put event (a new emitter must be reviewed against the invariant)",()=>{
 const source=readFileSync(join(import.meta.dirname,"..","🟦️.ts"),"utf8");
 const emitters=source.split("\n").filter(line=>/events\.push\(\{version:1,hlc,operation:"put"/.test(line));
 expect(emitters.length).toBe(2);
 expect(emitters.filter(line=>line.includes("base:request.base")).length).toBe(1);
});

test("m10: lockfiles regenerated while sync was off, a foreign head published meanwhile, sync on: held with their bytes and a ledger row, not published, whatever the stamp",async()=>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),names=["Cargo.lock","Cargo.toml"];
 const put=async(name:string,text:string,ms:number)=>{const blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,"good",sha(text),blob);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms,counter:0},"good"),operation:"put",path:name,sha256:sha(text),bytes:text.length,executable:false,base:null}]);};
 for(const name of names)await put(name,`${name} fleet head\n`,now-3_600_000);
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()});
 try{
  for(const name of names){writeFileSync(join(tree,name),`${name} regenerated by cargo\n`);const stamp=(now-600_000)/1000;utimesSync(join(tree,name),stamp,stamp);}
  await refreshV1(replica);
  for(let turn=0;turn<3;turn++){await followOnceV1(replica);await publishOnceV1(replica,undefined,names);}
  expect((await readHeadV1(store,"c"))?.events??0).toBe(0);
  const ledger=JSON.parse(readFileSync(join(tree,".cache","f","conflicts.json"),"utf8")).conflicts as {loserSha256:string;retrievable:boolean}[];
  for(const name of names){
   const digest=sha(`${name} regenerated by cargo\n`);
   expect(ledger.filter(row=>row.loserSha256===digest&&row.retrievable===true).length).toBe(1);
   expect(readFileSync(blobPathV1(store,digest),"utf8")).toBe(`${name} regenerated by cargo\n`);
   expect(readFileSync(join(tree,name),"utf8")).toBe(`${name} fleet head\n`);
  }
  expect(readdirSync(join(tree,".cache","f","lost")).length).toBeGreaterThan(0);
  await assertNoBlindPuts(store);
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
},120_000);

async function restoreReturn(count:number,resume:boolean,foreign:boolean=false):Promise<{sent:(string|null)[][];disks:string[];lost:string[];messages:string[];ledger:{path:string;loserSha256:string;retrievable:boolean}[]}>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),names=Array.from({length:count},(_,index)=>`🎣️tiers/restore/f${index}.ts`),previous="p1\nPREVIOUS\np3\n",written="p1\nWRITTEN\np3\n";
 const put=async(name:string,text:string,ms:number)=>{const blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,"good",sha(text),blob);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms,counter:0},"good"),operation:"put",path:name,sha256:sha(text),bytes:text.length,executable:false,base:null}]);};
 const messages:string[]=[];
 const openIt=()=>openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string})=>{if(event.event==="held-back"&&event.message!==undefined)messages.push(event.message);});
 let replica=await openIt();
 try{
  for(const name of names)await put(name,previous,now-900_000);
  await refreshV1(replica);await followOnceV1(replica);
  const stamp=Math.floor(Date.now()/1000);
  for(const name of names){writeFileSync(join(tree,name),written);utimesSync(join(tree,name),stamp,stamp);}
  await publishOnceV1(replica,undefined,names);await followOnceV1(replica);
  if(foreign){const text="p1\nFOREIGN\np3\n",blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,"other",sha(text),blob);await appendEventsV1(store,"other",[{version:1,hlc:formatHlcV1({ms:Date.now()+1000,counter:0},"other"),operation:"put",path:names[0]!,sha256:sha(text),bytes:text.length,executable:false,base:sha(written)}]);await followOnceV1(replica);}
  for(const name of names){writeFileSync(join(tree,name),previous);utimesSync(join(tree,name),stamp,stamp);}
  if(resume){await closeReplicaV1(replica);replica=await openIt();markResumedV1(replica);}
  for(let turn=0;turn<4;turn++){await followOnceV1(replica);await publishOnceV1(replica,undefined,names);}
  const head=await readHeadV1(store,"c"),sent:(string|null)[][]=names.map(()=>[]);
  if(head!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,head)).events){const at=names.indexOf(event.path);if(at>=0)sent[at]!.push(event.base===null?null:event.base.slice(0,8));}
  const lost:string[]=[],walk=(directory:string):void=>{if(!existsSync(directory))return;for(const entry of readdirSync(directory,{withFileTypes:true}))entry.isDirectory()?walk(join(directory,entry.name)):lost.push(readFileSync(join(directory,entry.name),"utf8"));};
  walk(join(tree,".cache","f","lost"));
  const ledgerFile=join(tree,".cache","f","conflicts.json"),ledger=existsSync(ledgerFile)?(JSON.parse(readFileSync(ledgerFile,"utf8")) as {conflicts:{path:string;loserSha256:string;retrievable:boolean}[]}).conflicts:[];
  await assertNoBlindPuts(store);
  return {sent,disks:names.map(name=>readFileSync(join(tree,name),"utf8")),lost,messages,ledger};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

test("g1-server-1224: a running replica publishes ALL restores of a set it wrote a moment ago, each with the written content as its base and one retrievable ledger row, none is overwritten by the head",async()=>{
 for(const count of [12,60]){
  const row=await restoreReturn(count,false);
  expect(row.sent.every(each=>each.length===2&&each[1]===sha("p1\nWRITTEN\np3\n").slice(0,8))).toBe(true);
  expect(row.disks.every(text=>text==="p1\nPREVIOUS\np3\n")).toBe(true);
  expect(row.ledger.filter(record=>record.loserSha256===sha("p1\nWRITTEN\np3\n")&&record.retrievable).length).toBe(count);
 }
},240_000);

test("g1-server-1224 counterpart: after a resume the same restore is held visibly, each file keeps its bytes under lost/ with one retrievable ledger row and nothing is published",async()=>{
 const row=await restoreReturn(12,true);
 expect(row.sent.every(each=>each.length===1)).toBe(true);
 expect(row.disks.every(text=>text==="p1\nWRITTEN\np3\n")).toBe(true);
 expect(row.lost.filter(text=>text==="p1\nPREVIOUS\np3\n").length).toBe(12);
 expect(row.ledger.filter(record=>record.loserSha256===sha("p1\nPREVIOUS\np3\n")&&record.retrievable).length).toBe(12);
},240_000);

test("own head rule: a foreign edit on top of one file of an own set makes that head foreign again, so a burst restore of the set publishes the other files and holds only that one visibly",async()=>{
 const PR="p1\nPREVIOUS\np3\n",WR="p1\nWRITTEN\np3\n",FO="p1\nFOREIGN\np3\n";
 const row=await restoreReturn(8,false,true),written=sha(WR),previous=sha(PR);
 expect(row.sent[0]!.length).toBe(1);
 for(const each of row.sent.slice(1)){expect(each.length).toBe(2);expect(each[1]).toBe(written.slice(0,8));}
 expect(row.disks[0]).toBe(FO);expect(row.disks.slice(1).every(text=>text===PR)).toBe(true);
 expect(row.lost.filter(text=>text===PR).length).toBe(1);
 expect(row.ledger.filter(record=>record.loserSha256===previous&&record.retrievable).length).toBe(1);
 expect(row.ledger.filter(record=>record.loserSha256===written&&record.retrievable).length).toBe(7);
 const bursts=row.messages.filter(message=>message.includes("put back to known older content"));
 expect(bursts.length).toBe(1);expect(bursts[0]).toContain("f0.ts");expect(bursts[0]).toContain("Konflikt");
},240_000);
