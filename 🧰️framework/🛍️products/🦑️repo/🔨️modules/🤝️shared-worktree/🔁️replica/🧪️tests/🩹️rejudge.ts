/** 🩹️ Contract: a replica announces the blobs it cannot read, a holder of the applied file puts them back, and a head whose blob nobody supplies is judged again against the newest entry of the journals whose blob exists once the want stayed unanswered past the bound (2026-12-13: the 08:17 compaction reclaimed the old head blobs of m08, m14 and m17 while their verdicts kept those heads). Plays `⚙️engine/🧪️tests/🧫️fixtures/🩹️rejudge.json`, which the Rust engine plays too.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `RejudgePolicy`
 * @see ../⚙️engine/🧪️tests/🦀️.rs */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,lstatSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {writeRetirementV1} from "../../🩺️attest/🟦️.ts";
import {appendEventsV1,blobPathV1,storeBlobV1} from "../../📒️journal/🟦️.ts";
import {readWantsV1} from "../🩹️blobs/🟦️.ts";
import {stranded,tendBlobsV1} from "../🛬️materialise/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,rejudgeStrandedV1,type ReplicaV1} from "../🟦️.ts";
import fixture from "../⚙️engine/🧪️tests/🧫️fixtures/🩹️rejudge.json" with {type:"json"};

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-rejudge-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const tree=(root:string):Record<string,string>=>{
 const rows:Record<string,string>={};
 const walk=(directory:string):void=>{for(const item of readdirSync(directory,{withFileTypes:true})){
  const file=join(directory,item.name),path=file.slice(root.length+1);
  if(path===".cache"||path===".git")continue;
  if(lstatSync(file).isSymbolicLink())continue;
  if(item.isDirectory())walk(file);else rows[path]=readFileSync(file,"utf8");
 }};
 walk(root);return rows;
};
const open=(worktree:string,store:string,originId:string,clock:{now:number}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now});
const follow=async(replica:ReplicaV1):Promise<void>=>{await followOnceV1(replica,undefined,false,false);await tendBlobsV1(replica);await rejudgeStrandedV1(replica);await followOnceV1(replica,undefined,false,false);await tendBlobsV1(replica);};
const expectOf=async(replica:ReplicaV1,store:string,who:string,step:Record<string,any>,label:string):Promise<void>=>{
 expect(tree(replica.settings.worktree),`${label}: tree of ${who}`).toEqual(step.tree);
 expect(Object.fromEntries([...stranded.get(replica)??[]].map(([path])=>[path,"blob-missing"])),`${label}: stuck of ${who}`).toEqual(step.stuck);
 expect((await readWantsV1(store,who))?.wants.map(want=>want.path)??[],`${label}: wants of ${who}`).toEqual(step.wants);
};

for(const scenario of fixture.rejudge)test(scenario.name,async()=>{
 const store=temp("store"),clock={now:Date.now()},start=clock.now,source=temp("source");
 for(const row of scenario.events){
  const file=join(source,"content");writeFileSync(file,row.text);
  const stored=await storeBlobV1(store,row.origin,file);
  await appendEventsV1(store,row.origin,[{version:1,hlc:`${String(start+row.atMs).padStart(13,"0")}-000000-${row.origin}`,operation:"put",path:row.path,sha256:stored.sha256,bytes:stored.bytes,executable:false,kind:"file",base:null}]);
 }
 for(const row of scenario.retired)await writeRetirementV1(store,{version:1,originId:row.origin,by:"server",hlc:`${String(start+row.sinceMs).padStart(13,"0")}-000000-server`,wallMs:start+row.sinceMs,reason:"test",retired:true});
 for(const text of scenario.reclaim)rmSync(blobPathV1(store,sha(text)));
 const replica=await open(temp("c"),store,"c",clock);
 try{
  for(const step of scenario.steps as Record<string,any>[]){
   if(step.do==="follow")await follow(replica);
   else if(step.do==="advance")clock.now+=step.ms;
   else if(step.do==="expect")await expectOf(replica,store,"c",step,scenario.name);
  }
 }finally{await closeReplicaV1(replica);}
},120_000);

for(const scenario of fixture.repair)test(scenario.name,async()=>{
 const store=temp("store"),clock={now:Date.now()},people=new Map<string,{worktree:string;replica?:ReplicaV1}>();
 const get=(name:string)=>{let who=people.get(name);if(who===undefined){who={worktree:temp(name)};people.set(name,who);}return who;};
 try{
  for(const step of scenario.steps as Record<string,any>[]){
   const who=get(step.who??"a"),name=(step.who??"a") as string;
   if(step.do==="write"){const target=join(who.worktree,...step.path.split("/"));mkdirSync(dirname(target),{recursive:true});writeFileSync(target,step.text);utimesSync(target,Math.floor(clock.now/1000)-120,Math.floor(clock.now/1000)-120);continue;}
   if(step.do==="reclaim"){rmSync(blobPathV1(store,sha(step.text)));continue;}
   if(step.do==="advance"){clock.now+=step.ms;continue;}
   who.replica??=await open(who.worktree,store,name,clock);
   if(step.do==="publish")await publishOnceV1(who.replica);
   else if(step.do==="follow")await follow(who.replica);
   else if(step.do==="expect")await expectOf(who.replica,store,name,step,scenario.name);
  }
 }finally{for(const who of people.values())if(who.replica!==undefined)await closeReplicaV1(who.replica);}
},120_000);
