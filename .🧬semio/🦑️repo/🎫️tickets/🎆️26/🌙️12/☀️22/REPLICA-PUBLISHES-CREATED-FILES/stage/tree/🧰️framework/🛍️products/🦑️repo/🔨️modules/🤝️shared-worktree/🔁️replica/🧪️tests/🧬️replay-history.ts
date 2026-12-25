/** 🧬️ Contract: a put without a base whose bytes committed history holds, over a different head of another origin, is a replay and is never sent: nothing is published, the bytes go to lost/ and the head replaces the file, with a conflict in EN and DE. A put on the applied head (a deliberate restore) names the head as its base and publishes; bytes git does not know publish as today; git that cannot answer holds and repeats the check; without a .git folder the check cannot decide and publishes.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `ReplayCase` */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {appendEventsV1,formatHlcV1,readEventSpansV1,readHeadV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,plain,publishOnceV1,refreshV1,setFile} from "../🟦️.ts";
import {dropBlindJournalV1} from "../🕳️blind-journal/🟦️.ts";
import historyRetry from "../⚙️engine/🧪️tests/🧫️fixtures/⏳️history-retry.json" with {type:"json"};
import baseless from "../⚙️engine/🧪️tests/🧫️fixtures/📭️baseless-put.json" with {type:"json"};

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-replay-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/x.ts",old="an old committed version\n",head="newer fleet work\n";
const git=(cwd:string,...args:string[]):void=>{const run=spawnSync("git",["-c","core.fsmonitor=false","-c","user.name=t","-c","user.email=t@t","-c","commit.gpgsign=false","-c","tag.gpgsign=false",...args],{cwd,windowsHide:true});if(run.status!==0)throw Error(String(run.stderr));};

type State="applied"|"queued"|"missing"|"reset";
type Row={events:number;bases:(string|null)[];disk:string;lost:boolean;conflict:boolean;blocked:boolean};

async function replay(state:State,options:{stamp:"fresh"|"synthetic";committed?:boolean;repository?:boolean;breakGit?:boolean}):Promise<Row>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),messages:string[]=[];
 const file=join(tree,path);mkdirSync(dirname(file),{recursive:true});
 if(options.repository!==false){
  git(tree,"init","-q");
  if(options.committed!==false){writeFileSync(file,old);git(tree,"add","-A");git(tree,"commit","-q","-m","old");}
 }
 const put=async(text:string,offset:number,base:string|null)=>{const blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,"good",sha(text),blob);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},"good"),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 await put(head,-9000,null);
 const open=()=>openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string})=>{if(event.message!==undefined)messages.push(`${event.event}:${event.message}`);});
 let replica=await open();
 try{
  await refreshV1(replica);
  const stamp=(options.stamp==="fresh"?Date.now()+2_000:1_700_000_001_000)/1000;
  const write=():void=>{writeFileSync(file,old);utimesSync(file,stamp,stamp);};
  if(state==="applied"){rmSync(file,{force:true});await followOnceV1(replica);write();}
  if(state==="queued"){write();}
  if(state==="missing"){for(const id of [...replica.manifest.ids()]){replica.files.clearId(id);replica.queue.removeId(id);replica.manifest.clearId(id);}write();}
  if(state==="reset"){rmSync(file,{force:true});await followOnceV1(replica);await closeReplicaV1(replica);rmSync(join(tree,".cache","f"),{recursive:true,force:true});write();replica=await open();}
  if(options.breakGit===true)writeFileSync(join(tree,".git","HEAD"),"garbage\n");
  for(let turn=0;turn<3;turn++){await publishOnceV1(replica,undefined,[path]);if(state!=="applied")await followOnceV1(replica);}
  const bases:(string|null)[]=[];
  const journal=await readHeadV1(store,"c");
  if(journal!==undefined){const read=await readEventSpansV1(store,"c",undefined,undefined,journal);for(const event of read.events)bases.push(event.base);}
  return {events:bases.length,bases,disk:readFileSync(file,"utf8"),lost:existsSync(join(tree,".cache","f","lost"))&&readdirSync(join(tree,".cache","f","lost")).length>0,conflict:messages.some(message=>message.includes("replays a version")&&message.includes("Konflikt")),blocked:messages.some(message=>message.includes("replay")||message.includes("festgeschriebene Geschichte oder das Journal"))};
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
}

for(const state of ["queued","missing","reset"] as const)for(const stamp of ["fresh","synthetic"] as const)
 test(`${state}, ${stamp} stamp: a replay of committed bytes over a foreign head is never sent, the head replaces the file and its bytes are under lost`,async()=>{
  const row=await replay(state,{stamp});
  expect(row.events).toBe(0);expect(row.disk).toBe(head);expect(row.lost).toBe(true);expect(row.conflict).toBe(true);
 },120_000);

test("applied head, fresh stamp: a deliberate restore publishes and names the head as its base",async()=>{
 const row=await replay("applied",{stamp:"fresh"});
 expect(row.events).toBe(1);expect(row.bases).toEqual([sha(head)]);
},120_000);

test("bytes that committed history does not hold are new work, but over a head this replica never applied they are held, not published",async()=>{
 const row=await replay("queued",{stamp:"fresh",committed:false});
 expect(row.events).toBe(0);
},120_000);

test("without a .git folder the check cannot decide, and the file over a head this replica never applied is held, not published",async()=>{
 const row=await replay("queued",{stamp:"fresh",repository:false});
 expect(row.events).toBe(0);
},120_000);

test("git that cannot answer holds and repeats the check, nothing is published",async()=>{
 const row=await replay("queued",{stamp:"fresh",breakGit:true});
 expect(row.events).toBe(0);expect(row.blocked).toBe(true);
},120_000);

test("a round checks at most the limit and holds the rest visibly: 70 replays and one new file, no replay is sent over any round, the new file is published and the rounds end",async()=>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),notes:string[]=[],count=70;
 git(tree,"init","-q");
 const paths=Array.from({length:count},(_,index)=>`🎣️tiers/replay-${index}.ts`);
 for(const [index,name] of paths.entries()){mkdirSync(dirname(join(tree,name)),{recursive:true});writeFileSync(join(tree,name),`old ${index}\n`);}
 git(tree,"add","-A");git(tree,"commit","-q","-m","old");
 for(const [index,name] of paths.entries()){const text=`newer ${index}\n`,blob=join(source,sha(text));writeFileSync(blob,text);await writeBlobV1(store,"good",sha(text),blob);await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:now-9000+index,counter:0},"good"),operation:"put",path:name,sha256:sha(text),bytes:text.length,executable:false,base:null}]);}
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string})=>{if(event.event==="blocked"&&event.message!==undefined)notes.push(event.message);});
 try{
  await refreshV1(replica);
  const fresh=join(tree,"fresh.txt");writeFileSync(fresh,"genuinely new work\n");
  for(const name of paths)utimesSync(join(tree,name),Date.now()/1000+2,Date.now()/1000+2);
  let rounds=0;
  for(;rounds<12;rounds++){
   const result=await publishOnceV1(replica,undefined,[...paths,"fresh.txt"]);
   await followOnceV1(replica);
   if(result.retry.length===0&&paths.every((name,index)=>readFileSync(join(tree,name),"utf8")===`newer ${index}\n`))break;
  }
  const journal=await readHeadV1(store,"c"),sent:string[]=[];
  if(journal!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,journal)).events)sent.push(event.path);
  expect(sent.filter(name=>name.includes("replay-"))).toEqual([]);
  expect(sent).toContain("fresh.txt");
  expect(rounds).toBeLessThan(12);
  expect(notes.filter(note=>note.includes("wait for a later round")).length).toBe(1);
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
},300_000);

test("a burst of new files that no commit ever touched is published in one pass and never held by the check limit",async()=>{
 const store=temp("store"),tree=temp("tree"),notes:string[]=[],names=Array.from({length:150},(_,index)=>`🎣️tiers/new-${index}.ts`);
 git(tree,"init","-q");writeFileSync(join(tree,"seed.txt"),"seed\n");git(tree,"add","-A");git(tree,"commit","-q","-m","seed");
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},(event:{event:string;message?:string})=>{if(event.message!==undefined)notes.push(event.message);});
 try{
  for(const name of names){mkdirSync(dirname(join(tree,name)),{recursive:true});writeFileSync(join(tree,name),`new ${name}\n`);}
  const result=await publishOnceV1(replica,undefined,names);
  expect(result.published).toBe(150);expect(result.retry).toEqual([]);
  expect(notes.some(note=>note.includes("wait for a later round"))).toBe(false);
 }finally{await closeReplicaV1(replica);}
},120_000);

for(const row of baseless.cases)test(row.name,async()=>{
 const store=temp("store"),source=temp("blobs"),tree=temp("tree"),now=Date.now(),target=join(tree,row.path);
 git(tree,"init","-q");
 const writeAt=(name:string,text:string):void=>{mkdirSync(dirname(join(tree,name)),{recursive:true});writeFileSync(join(tree,name),text);};
 for(const [step,files] of [["committed",baseless.committed],["later",baseless.later]] as const){
  for(const [name,text] of Object.entries(files))writeAt(name,text);
  git(tree,"add","-A");git(tree,"commit","-q","-m",step);
 }
 if(!row.complete){const id=spawnSync("git",["rev-parse",`HEAD:${baseless.lost}`],{cwd:tree,windowsHide:true}).stdout.toString().trim();rmSync(join(tree,".git","objects",id.slice(0,2),id.slice(2)),{force:true});}
 for(const name of Object.keys(baseless.committed))rmSync(join(tree,name));
 if(row.fleet==="put"||row.fleet==="tombstone"){
  const blob=join(source,sha(baseless.fleet)),event=(offset:number)=>({version:1 as const,hlc:formatHlcV1({ms:now+offset,counter:0},"good"),path:row.path});
  writeFileSync(blob,baseless.fleet);await writeBlobV1(store,"good",sha(baseless.fleet),blob);
  await appendEventsV1(store,"good",[{...event(-9000),operation:"put",sha256:sha(baseless.fleet),bytes:Buffer.byteLength(baseless.fleet),executable:false,base:null}]);
  if(row.fleet==="tombstone")await appendEventsV1(store,"good",[{...event(-8000),operation:"delete",base:sha(baseless.fleet)}]);
 }
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()},()=>{});
 try{
  mkdirSync(dirname(target),{recursive:true});writeFileSync(target,row.content);utimesSync(target,Date.now()/1000+2,Date.now()/1000+2);
  for(let turn=0;turn<3;turn++)await publishOnceV1(replica,undefined,[row.path]);
  const journal=await readHeadV1(store,"c"),sent:string[]=[];
  if(journal!==undefined)for(const event of (await readEventSpansV1(store,"c",undefined,undefined,journal)).events)sent.push(event.path);
  expect(sent.includes(row.path)).toBe(row.sent);
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
},120_000);

for(const row of historyRetry.cases)test(`history retry: ${row.name}`,async()=>{
 const store=temp("store"),tree=temp("tree"),began=Date.now(),reports:string[]=[];let clock=began;
 git(tree,"init","-q");
 const writeAt=(name:string,text:string):void=>{mkdirSync(dirname(join(tree,name)),{recursive:true});writeFileSync(join(tree,name),text);};
 for(const [step,files] of [["committed",historyRetry.committed],["later",historyRetry.later]] as const){
  for(const [name,text] of Object.entries(files))writeAt(name,text);
  git(tree,"add","-A");git(tree,"commit","-q","-m",step);
 }
 const id=spawnSync("git",["rev-parse",`HEAD:${historyRetry.lost}`],{cwd:tree,windowsHide:true}).stdout.toString().trim(),object=join(tree,".git","objects",id.slice(0,2),id.slice(2)),bytes=readFileSync(object);
 rmSync(object,{force:true});
 const replica=await openReplicaV1({worktree:tree,storeRoot:store,originId:"c",groupId:"g1",moduleHold:{enabled:false},echoRevertSeconds:0,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock},(event:{event:string;reason?:string;message?:string})=>{if(event.reason==="history-unreadable")reports.push(event.message??"");});
 const sent=async(name:string):Promise<boolean>=>{const journal=await readHeadV1(store,"c");return journal!==undefined&&(await readEventSpansV1(store,"c",undefined,undefined,journal)).events.some(event=>event.path===name);};
 try{
  let first=true;
  for(const look of row.looks){
   clock=began+look.atMs;
   if(look.restore)writeFileSync(object,bytes);
   const asked=first?[historyRetry.path]:[historyRetry.path,historyRetry.fresh];
   if(!first)writeAt(historyRetry.fresh,`new at ${look.atMs}\n`);
   const result=await publishOnceV1(replica,undefined,asked);
   expect(result.retry.includes(historyRetry.path)).toBe(look.held);
   expect(await sent(historyRetry.path)).toBe(look.sent);
   if(!first)expect(await sent(historyRetry.fresh)).toBe(true);
   if(look.reported)expect(reports.length).toBe(1);else if(!look.sent)expect(reports).toEqual([]);
   first=false;
  }
  for(const report of reports){expect(report).toContain(historyRetry.path);expect(report).toContain(" / ");}
 }finally{await closeReplicaV1(replica);dropBlindJournalV1(store);}
},120_000);
