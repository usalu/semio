import {releasedWorktreeV1} from "../../🗜️compaction/✋️hold/🧪️tests/🧰️released.ts";
import {afterAll,expect,test} from "bun:test";
import {lostCopyV1} from "../🗃️lost-layout/🟦️.ts";
import {createHash} from "node:crypto";
import {testPythonV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import Ajv from "ajv";
import {appendFileSync,chmodSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,readlinkSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fleetProtocolV1,REPLICA_PROTOCOL_V1} from "../📶️protocol/🟦️.ts";
import {parkV1,unparkV1} from "../🅿️park/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {parseReplicaArgumentsV1} from "../⌨️command/🟦️.ts";
import {readRetirementV1,retiredPathV1,writeRetirementV1,type RetirementV1} from "../../🩺️attest/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import inboundSlice from "./🧫️fixtures/⏳️inbound-slice.json" with {type:"json"};
import stateSchema from "../💾️state/🧬️schema/🔣️.json" with {type:"json"};
import {decodeRecordsV1,frameV1,payloadsV1,readCheckpointV1,scanWalV1,walHeaderV1} from "../💾️state/🟦️.ts";
import {appendEventsV1,blobPathV1,foldEventsV1,formatHlcV1,readEventsV1,readHeadV1,readNewestSnapshotV1,type FleetEventV1,type FleetManifestEntryV1} from "../../📒️journal/🟦️.ts";
import {REBASELINE_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import {readLocalConflictsV1} from "../📣️conflicts/🟦️.ts";
import {checkpointReplicaV1,closeReplicaV1,walkYieldV1,flushRefusalsV1,repairV1,holdInboundForPublishV1,inboundSliceV1,inboundYieldsV1,publishLagV1,CompactTableV1,compactV1,followOnceV1,foldStoreV1,storeHeldFoldV1,joinV1,localPathsV1,openReplicaV1,publishOnceV1,recallV1,ReplicaBookV1,scanDelayV1,ReplicaBusyV1,ReplicaFoldsV1,requireReplicaShapeV1,runV1,seedV1,setSyncEnabledV1,snapshotV1,statusV1,syncEnabledV1,verifyV1,type ReplicaEventV1,type ReplicaOptionsV1,type ReplicaV1} from "../🟦️.ts";
import {homedOriginsV1,relayOnceV1,relayV1} from "../🛰️relay/🟦️.ts";
import {WATCH_POLICY_V1} from "../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts";
import {ownProcessIdentityV1,readProcessStartV1} from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const ajv=new Ajv({strict:true,allowUnionTypes:true}),validator=(definition:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${definition}`}),headerValidator=ajv.compile({$schema:stateSchema.$schema,definitions:stateSchema.definitions,$ref:"#/definitions/Header"}),python=testPythonV1(),scratch:string[]=[];
const oracle=join(import.meta.dirname,"🐍️.py"),fixturePath=join(import.meta.dirname,"🧫️fixtures","🔣️.json"),posixTest=process.platform==="win32"?test.skip:test;
const temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`replica-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});},300_000);

type Machine={name:string;options:ReplicaOptionsV1;events:ReplicaEventV1[];replica?:ReplicaV1};
const fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,space:async()=>({free:2**40,total:2**41})};
let clockTick=1_700_000_000;

function machine(name:string,store:string,group="g1"):Machine{return {name,events:[],options:{worktree:temp(name),storeRoot:store,originId:name,groupId:group,...fast}};}
const at=(who:Machine,path:string)=>join(who.options.worktree,...path.split("/"));
function write(who:Machine,path:string,text:string,kind:"future"|"old"|undefined=undefined):void{
 const file=at(who,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);
 const stamp=kind==="future"?Math.floor(Date.now()/1000)+3600:kind==="old"?Math.floor(Date.now()/1000)-86_400:clockTick++;
 utimesSync(file,stamp,stamp);
}
const read=(who:Machine,path:string):string|undefined=>existsSync(at(who,path))?readFileSync(at(who,path),"utf8"):undefined;
async function open(who:Machine):Promise<ReplicaV1>{who.replica=await openReplicaV1(who.options,event=>who.events.push(event));return who.replica;}
async function shut(who:Machine):Promise<void>{if(who.replica){await closeReplicaV1(who.replica);who.replica=undefined;}}
const publish=(who:Machine)=>publishOnceV1(who.replica!);
const follow=(who:Machine)=>followOnceV1(who.replica!);
async function settle(machines:readonly Machine[]):Promise<void>{for(let round=0;round<3;round++){for(const who of machines)await publish(who);for(const who of machines)await follow(who);}}
async function fleet(names:readonly string[],store:string=temp("store")){
 const machines=names.map(name=>machine(name,store));
 write(machines[0]!,".gitignore",fixture.gitignore);
 await seedV1(machines[0]!.options);
 for(const other of machines.slice(1))await joinV1(other.options);
 for(const who of machines)await open(who);
 return {store,machines};
}
const walk=(directory:string):string[]=>existsSync(directory)?readdirSync(directory,{withFileTypes:true}).flatMap(item=>item.isDirectory()?walk(join(directory,item.name)):[join(directory,item.name)]):[];
const hidden=(path:string)=>path.split("/").some(part=>part===".cache"||part===".git"||part==="ignored"||part.endsWith(".log"));
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
function shared(who:Machine):Record<string,string>{
 const root=who.options.worktree,rows:Record<string,string>={};
 for(const file of walk(root)){const path=file.slice(root.length+1).split("\\").join("/");if(!hidden(path))rows[path]=lstatSync(file).isSymbolicLink()?`-> ${readlinkSync(file)}`:readFileSync(file,"utf8");}
 return rows;
}
const lostFiles=(who:Machine)=>walk(join(who.options.worktree,".cache","f","lost")).filter(file=>!file.endsWith("/.lost.json"));
async function until(condition:()=>boolean,milliseconds=15000):Promise<void>{
 const end=Date.now()+milliseconds;
 while(!condition()){if(Date.now()>end)throw Error("Timed out waiting for the replica");await Bun.sleep(20);}
}
function oracleCompare(store:string,who:Machine):{status:number|null;report:{ok:boolean;drift:{path:string;kind:string}[]}}{
 const result=Bun.spawnSync([python!,"-I",oracle,"compare",store,who.options.worktree,...fixture.ignorePatterns],{stdout:"pipe",stderr:"pipe"});
 return {status:result.exitCode,report:JSON.parse(result.stdout.toString())};
}

type Step={machine:string;op:"write"|"remove"|"publish"|"follow"|"settle";path?:string;text?:string;mtime?:"future"|"old"};
type Scenario={name:string;machines:string[];steps:Step[];expect:{tree?:Record<string,string>;absent?:string[];absentOn?:string[];absentFromStore?:string[];converged?:string[];lost?:Record<string,number>;lostTexts?:Record<string,string[]>;staleOn?:string[];keptOn?:string[];mergedOn?:string[];silent?:string[];heldBackOn?:string[]}};

/** 🚧️ Scenarios whose outcome the JavaScript engine does not reach yet, with the reason: the expectation stays, the test passes only while it still fails. */
const knownFailures=new Map<string,string>([["offline-edit-older-than-the-first-appearance-of-the-remote-content-loses-last-writer-wins-per-path-and-is-kept-under-lost","the real-stamp path of the clash verdict (an older real-stamped local edit must lose against the first appearance of the head content) is not implemented in the JavaScript engine; only m04 and m05 run it and stay off sync until it is fixed"]]);
for(const scenario of fixture.scenarios as unknown as Scenario[])(knownFailures.has(scenario.name)?test.failing:test)(`scenario ${scenario.name} converges and agrees with the Python oracle${knownFailures.has(scenario.name)?` (known failure: ${knownFailures.get(scenario.name)})`:""}`,async()=>{
 const {store,machines}=await fleet(scenario.machines),by=new Map(machines.map(who=>[who.name,who] as const));
 try{
  for(const step of scenario.steps){
   if(step.op==="settle"){await settle(machines);continue;}
   const who=by.get(step.machine)!;
   if(step.op==="write")write(who,step.path!,step.text!,step.mtime);
   else if(step.op==="remove")rmSync(at(who,step.path!));
   else if(step.op==="publish")await publish(who);
   else await follow(who);
  }
  const wanted=scenario.expect;
  for(const [path,text] of Object.entries(wanted.tree??{}))for(const who of machines)expect(read(who,path)).toBe(text);
  for(const path of wanted.absent??[])for(const name of wanted.absentOn??scenario.machines)expect(existsSync(at(by.get(name)!,path))).toBe(false);
  if(wanted.converged!==undefined){const reference=shared(by.get(wanted.converged[0]!)!);for(const name of wanted.converged)expect(shared(by.get(name)!)).toEqual(reference);}
  for(const [name,count] of Object.entries(wanted.lost??{}))expect(lostFiles(by.get(name)!)).toHaveLength(count);
  for(const [name,texts] of Object.entries(wanted.lostTexts??{}))expect(lostFiles(by.get(name)!).map(file=>readFileSync(file,"utf8")).sort()).toEqual([...texts].sort());
  for(const name of wanted.heldBackOn??[])expect(by.get(name)!.events.some(event=>event.event==="held-back")).toBe(true);
  for(const name of wanted.keptOn??[])expect(by.get(name)!.events.some(event=>event.event==="kept")).toBe(true);
  for(const name of wanted.mergedOn??[])expect(by.get(name)!.events.filter(event=>event.event==="merged"||event.event==="held-back").map(event=>event.event)).toEqual(["merged"]);
  for(const name of wanted.silent??[])expect(await readHeadV1(store,name)).toBeUndefined();
  const journal=walk(store).filter(file=>file.includes("origins")).map(file=>readFileSync(file,"utf8")).join("\n"),names=walk(store).join("\n");
  for(const needle of wanted.absentFromStore??[]){expect(journal).not.toContain(needle);expect(names).not.toContain(needle);}
  if(python)for(const who of machines){const {status,report}=oracleCompare(store,who);expect({machine:who.name,status,drift:report.drift}).toEqual({machine:who.name,status:0,drift:[]});}
 }finally{for(const who of machines)await shut(who);}
},60000);

test("fold vectors give the same manifest in TypeScript and in the Python oracle",()=>{
 for(const vector of fixture.folds){
  const manifest=new Map<string,FleetManifestEntryV1>();
  foldEventsV1(manifest,vector.events as unknown as FleetEventV1[]);
  expect({vector:vector.name,manifest:Object.fromEntries(manifest)}).toEqual({vector:vector.name,manifest:vector.manifest as unknown as Record<string,FleetManifestEntryV1>});
 }
 if(python){const result=Bun.spawnSync([python,"-I",oracle,"fold",fixturePath],{stdout:"pipe",stderr:"pipe"});expect(result.exitCode).toBe(0);}
});

test("an unmergeable local edit is kept whatever its age: the fleet content goes to lost, the clash is recorded with base, local and fleet hash, and the edit publishes on top",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"x.txt","base");await publish(a);await follow(b);
 write(b,"x.txt","b newer","future");write(a,"x.txt","a older");await publish(a);
 expect(await follow(b)).toMatchObject({kept:1,applied:0,queued:0});
 const held=b.events.find(event=>event.event==="held-back")!;
 expect(held).toMatchObject({path:"x.txt",winner:"a"});
 expect(validator("ProgressEvent")(JSON.parse(JSON.stringify(held)))).toBe(true);
 expect(b.events.some(event=>event.event==="overwritten")).toBe(false);
 const ledger=(await readLocalConflictsV1({directory:b.replica!.paths.directory,storeRoot:store,originId:"b",now:()=>Date.now()}))[0]!;
 const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
 expect(ledger).toMatchObject({path:"x.txt",loserOrigin:"a",loserSha256:sha("a older"),winnerOrigin:"b",winnerSha256:sha("b newer"),baseSha256:sha("base")});
 await publish(b);await settle(machines);await settle(machines);
 expect(read(a,"x.txt")).toBe("b newer");expect(read(b,"x.txt")).toBe("b newer");
 expect(lostFiles(a)).toHaveLength(0);expect(lostFiles(b).map(file=>readFileSync(file,"utf8"))).toEqual(["a older"]);
});

test("an incoming republication of the content the replica already holds never replaces a local edit",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"e.txt","base");await publish(a);await follow(b);
 write(b,"e.txt","b edit","future");
 writeFileSync(at(a,"e.txt"),"base");utimesSync(at(a,"e.txt"),new Date(Date.now()+2000),new Date(Date.now()+2000));await publish(a);
 await follow(b);
 expect(read(b,"e.txt")).toBe("b edit");
 expect(lostFiles(b)).toHaveLength(0);
 await publish(b);await settle(machines);await settle(machines);
 expect(read(a,"e.txt")).toBe("b edit");
});

test("a full walk yields up to three turns to reported edits and then runs",()=>{
 for(const vector of fixture.walkYield)expect(walkYieldV1(vector.due,vector.touched,vector.deferrals)).toEqual(vector.expect);
});

async function lagging(probe:number|undefined,budget?:number){
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 await shut(b);Object.assign(b.options,{concurrentEditMilliseconds:1,...probe===undefined?{}:{catchUpProbeEvents:probe},...budget===undefined?{}:{catchUpMilliseconds:budget}});await open(b);
 write(a,"e.txt","base");write(a,"f.txt","base");await publish(a);await follow(b);
 for(let index=0;index<8;index++)write(a,`backlog/${index}.txt`,`backlog ${index}`);
 write(a,"e.txt","a edit");await publish(a);
 await new Promise(done=>setTimeout(done,30));
 return {a,b};
}

test("a local edit publishes at once while the replica lags behind a backlog that does not touch its path",async()=>{
 const {a,b}=await lagging(undefined);
 write(b,"f.txt","b edit");
 const result=await publish(b);
 expect(result.published).toBe(1);
 expect(b.events.some(item=>item.event==="blocked")).toBe(false);
 await settle([a,b]);expect(read(a,"f.txt")).toBe("b edit");
});

test("when the probe of unread events is cut off the fence fails open: the local edit publishes, a warning is recorded and the fleet content is reconciled when applied",async()=>{
 const {a,b}=await lagging(3,0);
 write(b,"e.txt","b edit");
 expect((await publish(b)).published).toBe(1);
 expect(b.events.some(item=>item.event==="blocked")).toBe(false);
 expect(b.events.filter(item=>item.event==="fence-open")).toHaveLength(1);
 await settle([a,b]);await settle([a,b]);
 expect(read(a,"e.txt")).toBe("b edit");expect(read(b,"e.txt")).toBe("b edit");
});

test("an offline edit written within the concurrency window still wins by modification time and is published once",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"w.txt","base");await publish(a);await follow(b);
 write(a,"w.txt","a older");await publish(a);
 const remote=(await readHeadV1(store,"a"))!.hlc;
 write(b,"w.txt","b newer");utimesSync(at(b,"w.txt"),new Date(Date.now()+5000),new Date(Date.now()+5000));
 expect(await follow(b)).toMatchObject({kept:1,applied:0,queued:0});
 const events=(await readEventsV1(store,"b",undefined)).events;
 expect(events).toHaveLength(1);
 expect(events[0]).toMatchObject({operation:"put",path:"w.txt"});
 expect(events[0]!.base??null,"the kept row names the head b never held on disk, the edit over it carries that head as its base, never none").toBe(sha("a older"));
 expect(events[0]!.hlc>remote).toBe(true);
 await settle(machines);await settle(machines);
 expect(read(a,"w.txt")).toBe("b newer");expect(read(b,"w.txt")).toBe("b newer");
});

test("a file that is rewritten again and again ships a few times and its newest state after a quiet period, whatever the path is",async()=>{
 const store=temp("store"),who=machine("a",store);
 let clock=1_700_000_000_000;
 who.options={...who.options,now:()=>clock};
 write(who,".gitignore",fixture.gitignore);await seedV1(who.options);await open(who);
 const puts=async(path:string)=>(await readEventsV1(store,"a",undefined)).events.filter(event=>event.path===path&&event.operation==="put");
 const {freeChanges,quietMilliseconds}=WATCH_POLICY_V1.coalesce;
 let held:readonly string[]=[];
 for(let save=1;save<=freeChanges+3;save++){clock+=1000;write(who,"✏️s/save.ts","x".repeat(save));held=(await publish(who)).retry;}
 expect(await puts("✏️s/save.ts")).toHaveLength(freeChanges);
 expect(held).toContain("✏️s/save.ts");
 clock+=quietMilliseconds;
 expect((await publish(who)).retry).not.toContain("✏️s/save.ts");
 const all=await puts("✏️s/save.ts");
 expect(all).toHaveLength(freeChanges+1);
 expect(all.at(-1)).toMatchObject({bytes:freeChanges+3,sha256:createHash("sha256").update("x".repeat(freeChanges+3)).digest("hex")});
 for(let save=1;save<=freeChanges+3;save++){clock+=1000;write(who,".git/objects/aa/bb",`o${save}`);await publish(who);}
 expect((await readEventsV1(store,"a",undefined)).events.filter(event=>event.path===".git/objects/aa/bb")).toHaveLength(freeChanges+3);
 await shut(who);
});

test("a local delete has no modification time: the remote put wins, the file comes back and nothing is published",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"y.txt","base");await publish(a);await follow(b);
 rmSync(at(b,"y.txt"));write(a,"y.txt","a again");await publish(a);
 expect(await follow(b)).toMatchObject({applied:1,kept:0});
 expect(read(b,"y.txt")).toBe("a again");
 expect(await publish(b)).toMatchObject({published:0,deleted:0});
 expect(await readHeadV1(store,"b")).toBeUndefined();
});

test("a local delete beats a stale replay of the content it deleted: the file stays deleted and the delete is published",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"y.txt","base");await publish(a);await follow(b);
 rmSync(at(b,"y.txt"));
 writeFileSync(at(a,"y.txt"),"base");utimesSync(at(a,"y.txt"),new Date(Date.now()+2000),new Date(Date.now()+2000));await publish(a);
 await follow(b);
 expect(read(b,"y.txt")).toBeUndefined();
 expect(await publish(b)).toMatchObject({deleted:1});
 await settle(machines);await settle(machines);
 expect(read(a,"y.txt")).toBeUndefined();expect(read(b,"y.txt")).toBeUndefined();
 expect(await readLocalConflictsV1({directory:b.replica!.paths.directory,storeRoot:store,originId:"b",now:()=>Date.now()})).toHaveLength(0);
});

test("a local delete meets a concurrent remote edit of the deleted content: the edit wins, comes back and the delete is recorded as the loser",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"y.txt","base");await publish(a);await follow(b);
 rmSync(at(b,"y.txt"));write(a,"y.txt","a edit");await publish(a);
 await follow(b);
 expect(read(b,"y.txt")).toBe("a edit");
 const [record]=await readLocalConflictsV1({directory:b.replica!.paths.directory,storeRoot:store,originId:"b",now:()=>Date.now()});
 expect(record).toMatchObject({path:"y.txt",loserOrigin:"b",winnerOrigin:"a",winnerOperation:"put",winnerSha256:sha("a edit"),loserSha256:sha("base"),baseSha256:sha("base")});
 await settle(machines);expect(read(a,"y.txt")).toBe("a edit");
});

test("a restarted daemon keeps an offline edit over what the other machine published meanwhile and publishes it on top",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"d.txt","base");await publish(a);await follow(b);await shut(b);
 write(a,"d.txt","a while b was down");await publish(a);
 write(b,"d.txt","b offline newer","future");
 await Bun.sleep(300);
 const controller=new AbortController(),events:ReplicaEventV1[]=[],running=runV1({...b.options},controller.signal,event=>events.push(event));
 await until(()=>events.some(event=>event.event==="held-back"));
 for(let waited=0;(await readHeadV1(store,"b"))===undefined&&waited<150;waited++)await Bun.sleep(100);
 controller.abort();await running;
 await follow(a);
 expect(read(a,"d.txt")).toBe("b offline newer");expect(read(b,"d.txt")).toBe("b offline newer");
 expect(lostFiles(a)).toHaveLength(0);expect(lostFiles(b).map(file=>readFileSync(file,"utf8"))).toEqual(["a while b was down"]);
},60000);

test("the path book interns many unicode paths exactly once across pages and rejects lone surrogates",()=>{
 const book=new ReplicaBookV1(),paths=Array.from({length:12000},(_,index)=>`dir-${index%37}/🧬️ é/${"ü".repeat(index%300)}${index}.txt`);
 const ids=paths.map(path=>book.intern(path));
 expect(new Set(ids).size).toBe(12000);expect(book.count).toBe(12000);
 for(const [index,path] of paths.entries()){expect(book.find(path)).toBe(ids[index]);expect(book.name(ids[index]!)).toBe(path);}
 expect(paths.reduce((sum,path)=>sum+Buffer.byteLength(path),0)).toBeGreaterThan(2*1024*1024);
 expect(book.intern(paths[7]!)).toBe(ids[7]);expect(book.find("absent/path")).toBeUndefined();
 expect(()=>book.intern("bad\ud800.txt")).toThrow("Closed replica path required");
 expect(book.count).toBe(12000);
});

test("the compact tables behave like maps, keep sha256 as 32 bytes and fold case without a copy of every path",()=>{
 const book=new ReplicaBookV1(),files=new CompactTableV1(book,true),manifest=new CompactTableV1(book,false);
 const put={hlc:formatHlcV1({ms:1731000000000,counter:2},"alpha"),operation:"put" as const,sha256:"ab".repeat(32),bytes:5,executable:true};
 const link={hlc:formatHlcV1({ms:1731000000001,counter:0},"beta"),operation:"link" as const,target:"é/target"};
 const gone={hlc:formatHlcV1({ms:1731000000002,counter:0},"alpha"),operation:"delete" as const};
 files.set("é/🧬️.txt",{...put,mtimeMs:12.5,seenMs:20}).set("l",{...link,mtimeMs:3}).set("d",{...gone,mtimeMs:0});
 expect(files.size).toBe(3);expect(files.get("é/🧬️.txt")).toEqual({...put,mtimeMs:12.5,seenMs:20});
 expect(files.get("l")).toEqual({...link,mtimeMs:3});expect(files.get("d")).toEqual({...gone,mtimeMs:0});
 expect(files.get("nope")).toBeUndefined();expect(files.has("d")).toBe(true);
 expect(files.sha.length).toBeGreaterThanOrEqual(3*32);expect(files.count("delete")).toBe(1);
 expect([...files.keys()]).toEqual(["é/🧬️.txt","l","d"]);expect([...files].map(([path])=>path)).toEqual(["é/🧬️.txt","l","d"]);
 files.set("l",{...put,hlc:link.hlc,mtimeMs:1});expect(files.get("l")).toEqual({...put,hlc:link.hlc,mtimeMs:1});expect(files.targets.size).toBe(0);
 expect(files.get("l")?.seenMs).toBeUndefined();
 manifest.copyRow(files,book.find("é/🧬️.txt")!);expect(manifest.get("é/🧬️.txt")).toEqual(put as never);expect(manifest.sameHlcAs(files,book.find("é/🧬️.txt")!)).toBe(true);
 expect(files.delete("l")).toBe(true);expect(files.delete("l")).toBe(false);expect(files.size).toBe(2);
 files.clear();expect(files.size).toBe(0);expect([...files]).toEqual([]);
 expect(()=>manifest.set("bad",{...put,sha256:"zz"})).toThrow("Closed replica entry required");
 expect(()=>manifest.set("bad",{...put,hlc:"1731-1-a"})).toThrow("Closed replica hlc required");
 const folds=new ReplicaFoldsV1(book);
 for(const path of ["Docs/Read.md","docs/other.md"])folds.add(book.intern(path));
 expect(folds.find("DOCS/READ.MD")).toBe("Docs/Read.md");expect(folds.find("docs/read.md")).toBe("Docs/Read.md");expect(folds.find("docs/none.md")).toBeUndefined();
 folds.remove(book.find("Docs/Read.md")!);expect(folds.find("docs/read.md")).toBeUndefined();expect(folds.find("DOCS/OTHER.md")).toBe("docs/other.md");
});

test("a directory that was renamed and recreated under the old name publishes the deletions of the files that left it, even when the watcher reports only a change of the directory",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"keep/one.txt","1");write(a,"keep/sub/two.txt","2");write(a,"keep/three.txt","3");
 await settle([a,b]);
 expect(read(b,"keep/sub/two.txt")).toBe("2");
 renameSync(at(a,"keep"),at(a,"moved"));
 write(a,"keep/three.txt","3");write(a,"keep/four.txt","4");
 await publishOnceV1(a.replica!,undefined,["keep","moved","keep/four.txt"]);
 await follow(b);
 expect(shared(b)).toEqual(shared(a));
 expect(read(b,"keep/one.txt")).toBeUndefined();expect(read(b,"keep/sub/two.txt")).toBeUndefined();
 expect(read(b,"moved/sub/two.txt")).toBe("2");expect(read(b,"keep/four.txt")).toBe("4");
 for(const who of machines)await shut(who);
},60000);

test("a case-only rename is published as one put and one delete, from a watcher event and from a full scan, so that no machine ends without the file (found on Linux and on macOS next to each other)",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine],docs=(who:Machine)=>Object.fromEntries(Object.entries(shared(who)).filter(([path])=>path.startsWith("docs/")));
 write(a,"docs/readme.txt","one");
 await settle([a,b]);
 expect(shared(b)["docs/readme.txt"]).toBe("one");
 renameSync(at(a,"docs/readme.txt"),at(a,"docs/README.txt"));
 const touched=await publishOnceV1(a.replica!,undefined,["docs/readme.txt","docs/README.txt"]);
 expect([touched.published,touched.deleted]).toEqual([1,1]);
 await settle([a,b]);
 expect(docs(a)).toEqual({"docs/README.txt":"one"});
 expect(docs(b)).toEqual({"docs/README.txt":"one"});
 renameSync(at(a,"docs/README.txt"),at(a,"docs/Readme.txt"));
 const walked=await publishOnceV1(a.replica!);
 expect([walked.published,walked.deleted]).toEqual([1,1]);
 await settle([a,b]);
 expect(docs(b)).toEqual({"docs/Readme.txt":"one"});
 expect(oracleCompare(machines[0]!.options.storeRoot,b).report.ok).toBe(true);
 for(const who of machines)await shut(who);
},60000);

test("a store that vanished during a follow queues the work silently instead of reporting every blob as missing",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"late.txt","payload");await publish(a);
 const sha=createHash("sha256").update("payload").digest("hex");
 renameSync(blobPathV1(store,sha),join(store,"blob.away"));
 await follow(b);
 expect(b.events.filter(event=>event.event==="blob-missing")).toHaveLength(1);
 await shut(b);b.events.length=0;
 renameSync(join(store,"v1"),join(store,"away"));
 await open(b);await follow(b);
 expect(b.events.filter(event=>event.event==="blob-missing")).toHaveLength(0);
 renameSync(join(store,"away"),join(store,"v1"));
 renameSync(join(store,"blob.away"),blobPathV1(store,sha));
 await follow(b);
 expect(read(b,"late.txt")).toBe("payload");
 for(const who of machines)await shut(who);
},60000);

test("the safety-net scan interval is spread over 75 to 125 percent so that machines started together do not scan together",()=>{
 expect(scanDelayV1(900,0)).toBe(675_000);
 expect(scanDelayV1(900,0.5)).toBe(900_000);
 expect(scanDelayV1(900,0.999999)).toBeLessThanOrEqual(1_125_000);
 const spread=new Set(Array.from({length:50},()=>Math.floor(scanDelayV1(900)/10_000)));
 expect(spread.size).toBeGreaterThan(10);
});

test("events the own journal holds but the state never recorded (a crash between append and persist) are replayed, so a file that left the disk meanwhile is deleted everywhere",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 await shut(a);
 const cache=join(a.options.worktree,".cache","f"),saved=new Map(["state.ckp","state.wal","cursor.json"].map(name=>[name,existsSync(join(cache,name))?readFileSync(join(cache,name)):undefined] as const));
 await open(a);
 write(a,"crash/x.txt","published, then the daemon dies");write(a,"crash/y.txt","stays");
 await publish(a);await follow(b);
 expect(read(b,"crash/x.txt")).toBe("published, then the daemon dies");
 await shut(a);
 for(const [name,data] of saved)if(data===undefined)rmSync(join(cache,name),{force:true});else writeFileSync(join(cache,name),data);
 rmSync(at(a,"crash/x.txt"));
 await open(a);
 await publish(a);await follow(b);
 expect(read(b,"crash/x.txt")).toBeUndefined();expect(read(b,"crash/y.txt")).toBe("stays");
 expect(shared(b)).toEqual(shared(a));
 for(const who of machines)await shut(who);
},60000);

test("the folds table counts the live paths below every directory, in step with adds and removes",()=>{
 const book=new ReplicaBookV1(),folds=new ReplicaFoldsV1(book);
 const ids=["a/b/one.txt","a/b/two.txt","a/c/three.txt","top.txt"].map(path=>book.intern(path));
 for(const id of ids){folds.add(id);folds.add(id);}
 expect([folds.below("a"),folds.below("a/b"),folds.below("a/c"),folds.below("zzz")]).toEqual([3,2,1,0]);
 folds.remove(ids[0]!);folds.remove(ids[0]!);
 expect([folds.below("a"),folds.below("a/b")]).toEqual([2,1]);
 folds.add(ids[0]!);
 expect(folds.below("a/b")).toBe(2);
});

test("a follow does not echo: the observer publishes nothing for what the follower materialised",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"echo.txt","once");await publish(a);
 const followed=await follow(b);
 expect(followed.applied).toBe(1);expect(read(b,"echo.txt")).toBe("once");
 const again=await publish(b);
 expect(again).toMatchObject({published:0,deleted:0,retry:[]});
 expect(await readHeadV1(store,"b")).toBeUndefined();
 const partial=await publishOnceV1(b.replica!,undefined,["echo.txt"]);
 expect(partial).toMatchObject({published:0,deleted:0});
});

test("state, cursors and clock survive a restart and are closed documents",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"one.txt","1");await publish(a);await follow(b);await shut(b);
 const directory=join(b.options.worktree,".cache","f");
 requireReplicaShapeV1("Machine",JSON.parse(readFileSync(join(directory,"machine.json"),"utf8")),"machine");
 expect(headerValidator(await readCheckpointV1(localPathsV1(b.options.worktree).checkpoint,()=>undefined))).toBe(true);
 expect(validator("Machine")(JSON.parse(readFileSync(join(directory,"machine.json"),"utf8")))).toBe(true);
 expect(existsSync(join(directory,"cursor.json"))||existsSync(join(directory,"clock.json"))).toBe(false);
 const reopened=await open(b);
 const memo=(name:string):Record<string,unknown>=>JSON.parse(Buffer.from(recallV1(reopened,name)!).toString("utf8")) as Record<string,unknown>;
 expect(validator("Cursor")({version:1,cursors:memo("cursors")})).toBe(true);expect(validator("Clock")({version:1,...memo("clock")})).toBe(true);
 expect(await publish(b)).toMatchObject({published:0,deleted:0});
 write(a,"two.txt","2");await publish(a);
 expect(await follow(b)).toMatchObject({events:1,applied:1});
 expect(read(b,"two.txt")).toBe("2");
});

test("the fleet content that cannot be merged with a local edit is kept under lost/<hlc>/<path> and reported as held back",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"c.txt","base text");await publish(a);await follow(b);
 write(a,"c.txt","A is held back");write(b,"c.txt","B stays");
 await publish(a);await follow(b);
 const held=b.events.find(event=>event.event==="held-back");
 expect(held?.path).toBe("c.txt");
 expect(readFileSync(join(b.options.worktree,".cache","f",held!.lost!),"utf8")).toBe("A is held back");
 expect(read(b,"c.txt")).toBe("B stays");
 await settle(machines);await settle(machines);
 expect(read(a,"c.txt")).toBe("B stays");
});

test("a read-only copy left under lost by an earlier round is written again instead of blocking the path, and the kept copy stays writable",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"s.txt","base text");await publish(a);await follow(b);
 write(a,"s.txt","A is held back again");write(b,"s.txt","B stays again");await publish(a);
 const hlc=a.replica!.files.get("s.txt")?.hlc;
 expect(typeof hlc,"the publisher records the clock of its event").toBe("string");
 const earlier=lostCopyV1(join(b.options.worktree,".cache","f","lost"),hlc as string,"s.txt");mkdirSync(join(earlier,".."),{recursive:true});writeFileSync(earlier,"half");chmodSync(earlier,0o444);
 await follow(b);
 const again=b.events.find(event=>event.event==="held-back"&&event.path==="s.txt"),copy=join(b.options.worktree,".cache","f",again!.lost!);
 expect(copy,"the copy is the one the earlier round left").toBe(earlier);
 expect(readFileSync(copy,"utf8")).toBe("A is held back again");expect(statSync(copy).mode&0o200,"the kept copy is writable").toBe(0o200);expect(read(b,"s.txt")).toBe("B stays again");
 expect(b.events.filter(event=>event.event==="blocked")).toEqual([]);
});

test("a .gitignore change is honoured by publish and by the next scan",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,".gitignore",`${fixture.gitignore}*.tmp\n`);await publish(a);await follow(b);
 write(b,"scratch.tmp","local only");
 expect((await publish(b)).published).toBe(0);
 expect(b.events.some(event=>event.event==="ignore-reloaded")).toBe(true);
 expect(await readHeadV1(store,"b")).toBeUndefined();
 write(a,".gitignore",fixture.gitignore,"future");await publish(a);await follow(b);
 expect((await publish(b)).published).toBe(1);
 await follow(a);
 expect(read(a,"scratch.tmp")).toBe("local only");
});

test("a commit replicates, and a gitignored file, a git lock, the index, the config and the reflog stay on the machine that wrote them",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"src/note.txt","edited");
 write(a,".git/index","staged note");
 write(a,".git/HEAD","ref: refs/heads/main\n");
 write(a,".git/refs/heads/main","abc123\n");
 write(a,".git/objects/ab/cd","blob");
 write(a,"noise.log","local log");
 write(a,".git/index.lock","lock");
 write(a,".git/info/exclude","*.mine\n");
 write(a,".git/config","[core]\n\tfilemode = true\n");
 write(a,".git/logs/HEAD","reflog line\n");
 write(a,".git/hooks/pre-commit","#!/bin/sh\n");
 expect((await publish(a)).published).toBe(4);
 await follow(b);
 expect(read(b,"src/note.txt")).toBe("edited");
 expect(existsSync(at(b,".git/index"))).toBe(false);
 for(const private_ of [".git/config",".git/logs/HEAD",".git/hooks/pre-commit"])expect(existsSync(at(b,private_))).toBe(false);
 expect(read(b,".git/HEAD")).toBe("ref: refs/heads/main\n");
 expect(read(b,".git/refs/heads/main")).toBe("abc123\n");
 expect(read(b,".git/objects/ab/cd")).toBe("blob");
 expect(existsSync(at(b,"noise.log"))).toBe(false);
 expect(existsSync(at(b,".git/index.lock"))).toBe(false);
 expect(existsSync(at(b,".git/info/exclude"))).toBe(false);
});

test("a join starts from the newest snapshot, replays the journal after it and refuses an unrelated worktree",async()=>{
 const {store,machines}=await fleet(["a"]),[a]=machines as [Machine];
 write(a,"keep.txt","keep");write(a,"gone.txt","gone");write(a,"dir/x.txt","x");await publish(a);
 const snapshot=await snapshotV1(store,"a");
 expect(snapshot?.created).toBe(true);
 expect((await readNewestSnapshotV1(store))?.manifest.size).toBe(4);
 rmSync(at(a,"gone.txt"));write(a,"keep.txt","keep v2");write(a,"late.txt","late");await publish(a);
 const c=machine("c",store),progress:ReplicaEventV1[]=[];
 await joinV1(c.options,undefined,event=>progress.push(event));
 expect(progress.some(event=>event.event==="progress"&&event.stage==="join"&&event.done===event.total)).toBe(true);
 await open(c);
 expect(shared(c)).toEqual(shared(a));
 expect(read(c,"gone.txt")).toBeUndefined();
 await shut(c);
 expect(await verifyV1(c.options)).toMatchObject({ok:true,drift:[]});
 const d=machine("d",store);
 write(d,"keep.txt","something else");
 const past=(Date.now()-60_000)/1000;utimesSync(at(d,"keep.txt"),past,past);
 const joined=await joinV1(d.options);
 expect(joined).toMatchObject({adopted:0,differing:1});
 expect(read(d,"keep.txt")).toBe("keep v2");expect(read(d,"late.txt")).toBe("late");
 expect(existsSync(at(d,".cache/f/boot/rebaseline.json"))).toBe(true);
 const lost=at(d,".cache/f/lost"),kept=readdirSync(lost,{recursive:true}).map(String).filter(name=>name.endsWith("keep.txt")).map(name=>readFileSync(join(lost,name),"utf8"));
 expect(kept).toContain("something else");
});

test("compaction snapshots, drops unreferenced old blobs only when asked to (group servers) and leaves a store that can still be joined",async()=>{
 const {store,machines}=await fleet(["a"]),[a]=machines as [Machine];
 write(a,"f.txt","first version");await publish(a);write(a,"f.txt","second version, longer");await publish(a);
 const later=()=>Date.now()+60000,blobCount=()=>walk(join(store,"v1","blobs")).length;
 const before=blobCount(),skipped=await compactV1(store,"a",0,undefined,()=>{},later,{worktree:releasedWorktreeV1()});
 expect(skipped.snapshot).toBeDefined();expect(skipped.blobs).toBe(0);expect(blobCount()).toBe(before);
 const result=await compactV1(store,"a",0,undefined,()=>{},later,{collectBlobs:true,worktree:releasedWorktreeV1()});
 expect(result.snapshot).toBeDefined();expect(result.blobs).toBeGreaterThanOrEqual(1);expect(blobCount()).toBe(before-result.blobs);
 const b=machine("b",store);await joinV1(b.options);await open(b);
 expect(read(b,"f.txt")).toBe("second version, longer");
 const kept=await compactV1(store,"a",14,undefined,()=>{},Date.now,{worktree:releasedWorktreeV1()});
 expect(kept.blobs).toBe(0);
});

test("relay carries two groups' journals to each other and three machines converge",async()=>{
 const s1=temp("store1"),s2=temp("store2"),a=machine("a",s1,"g1"),b=machine("b",s1,"g1"),c=machine("c",s2,"g2");
 write(a,".gitignore",fixture.gitignore);await seedV1(a.options);await joinV1(b.options);
 const pull=async(from:string,group:string,into:string)=>relayOnceV1(into,from,await homedOriginsV1(from,group));
 await pull(s1,"g1",s2);
 await joinV1(c.options);
 for(const who of [a,b,c])await open(who);
 write(a,"x.txt","from a");await publish(a);
 const first=await pull(s1,"g1",s2);
 expect(first.origins).toBe(1);
 await follow(c);
 expect(read(c,"x.txt")).toBe("from a");
 write(c,"y.txt","from c");await publish(c);
 await pull(s2,"g2",s1);
 await follow(a);await follow(b);
 expect(read(a,"y.txt")).toBe("from c");expect(read(b,"y.txt")).toBe("from c");expect(read(b,"x.txt")).toBe("from a");
 expect(await homedOriginsV1(s2,"g2")).toEqual(["c"]);
 expect(await homedOriginsV1(s2,"g1")).toEqual(["a"]);
 expect(readFileSync(join(s1,"v1","origins","a","segments","000000000000.jsonl"))).toEqual(readFileSync(join(s2,"v1","origins","a","segments","000000000000.jsonl")));
 const again=await pull(s1,"g1",s2);
 expect(again).toMatchObject({origins:0,blobs:0,segments:0,bytes:0});
 expect(shared(a)).toEqual(shared(c));expect(shared(b)).toEqual(shared(c));
 if(python){
  for(const [store,who] of [[s1,a],[s1,b],[s2,c]] as const){const {status,report}=oracleCompare(store,who);expect({machine:who.name,status,drift:report.drift}).toEqual({machine:who.name,status:0,drift:[]});}
 }
 for(const who of [a,b,c])await shut(who);
},60000);

test("a relay that carries twelve origins at once copies identical journals and blobs, also when the origins share blobs",async()=>{
 const peer=temp("peer"),own=temp("own"),names=Array.from({length:12},(_,index)=>`m${index}`);
 const first=machine(names[0]!,peer,"g1");
 write(first,".gitignore",fixture.gitignore);await seedV1(first.options);
 const others=names.slice(1).map(name=>machine(name,peer,"g1"));
 for(const who of others)await joinV1(who.options);
 const all=[first,...others];
 for(const who of all){await open(who);for(let index=0;index<40;index++)write(who,`bulk/${who.name}/f${index}.txt`,index%2===0?"shared by everybody":`own ${who.name} ${index}`);await publish(who);await shut(who);}
 const result=await relayOnceV1(own,peer,await homedOriginsV1(peer,"g1"));
 expect(result.origins).toBe(12);
 for(const name of names){
  const left=join(peer,"v1","origins",name),right=join(own,"v1","origins",name);
  expect(readFileSync(join(right,"head.json"),"utf8")).toBe(readFileSync(join(left,"head.json"),"utf8"));
  expect(readFileSync(join(right,"segments","000000000000.jsonl"))).toEqual(readFileSync(join(left,"segments","000000000000.jsonl")));
 }
 const blobs=(store:string)=>walk(join(store,"v1","blobs")).map(file=>file.slice(store.length)).sort();
 expect(blobs(own)).toEqual(blobs(peer));
 expect(await relayOnceV1(own,peer,await homedOriginsV1(peer,"g1"))).toMatchObject({origins:0,blobs:0,segments:0,bytes:0});
},60000);

test("a relay whose own store vanished pauses and reports it instead of recreating the store as a local directory",async()=>{
 const s1=temp("store1"),s2=temp("store2"),a=machine("a",s1,"g1");
 write(a,".gitignore",fixture.gitignore);await seedV1(a.options);
 await relayOnceV1(s2,s1,await homedOriginsV1(s1,"g1"));
 const controller=new AbortController(),events:ReplicaEventV1[]=[],running=relayV1({ownStore:s2,peers:{g1:s1},pollMilliseconds:10},controller.signal,event=>events.push(event));
 await Bun.sleep(100);
 renameSync(join(s2,"v1"),join(s2,"away"));
 await until(()=>events.some(event=>event.event==="store-unreachable"&&event.path===s2));
 await Bun.sleep(200);
 expect(existsSync(join(s2,"v1"))).toBe(false);
 expect(events.filter(event=>event.event==="store-unreachable")).toHaveLength(1);
 renameSync(join(s2,"away"),join(s2,"v1"));
 await until(()=>events.some(event=>event.event==="store-reachable"&&event.path===s2));
 controller.abort();await running;
},60000);

test("a peer store that vanishes during a relay round never lets journal events overtake their blobs",async()=>{
 const peer=temp("peer"),own=temp("own"),a=machine("a",peer,"g1");
 write(a,".gitignore",fixture.gitignore);
 for(let index=0;index<1500;index++)write(a,`bulk/f${index}.txt`,`content ${index}`);
 await seedV1(a.options);
 setTimeout(()=>{renameSync(join(peer,"v1"),join(peer,"away"));},8);
 const outcome=await relayOnceV1(own,peer,["a"]).then(()=>"done",()=>"failed");
 const referenced=new Set<string>();
 for(const file of walk(join(own,"v1","origins")).filter(file=>file.endsWith(".jsonl")))for(const line of readFileSync(file,"utf8").split("\n"))if(line!=="")referenced.add((JSON.parse(line) as {sha256?:string}).sha256??"");
 referenced.delete("");
 for(const sha of referenced)expect(existsSync(blobPathV1(own,sha))).toBe(true);
 expect(existsSync(join(peer,"away"))).toBe(true);
 renameSync(join(peer,"away"),join(peer,"v1"));
 await relayOnceV1(own,peer,["a"]);
 expect(outcome === "done" || outcome === "failed").toBe(true);
 expect(readFileSync(join(own,"v1","origins","a","segments","000000000000.jsonl"))).toEqual(readFileSync(join(peer,"v1","origins","a","segments","000000000000.jsonl")));
},60000);

test("an unreachable store is reported once, local work continues, and publishing resumes when it returns",async()=>{
 const {store,machines}=await fleet(["a"]),[a]=machines as [Machine];
 await shut(a);
 const controller=new AbortController(),events:ReplicaEventV1[]=[],running=runV1(a.options,controller.signal,event=>events.push(event));
 await until(()=>events.some(event=>event.event==="started"));
 renameSync(join(store,"v1"),join(store,"away"));
 await until(()=>events.some(event=>event.event==="store-unreachable"));
 write(a,"offline.txt","written during the outage");
 await Bun.sleep(300);
 expect(events.filter(event=>event.event==="store-unreachable")).toHaveLength(1);
 expect(read(a,"offline.txt")).toBe("written during the outage");
 renameSync(join(store,"away"),join(store,"v1"));
 await until(()=>events.some(event=>event.event==="published"));
 expect(events.some(event=>event.event==="store-reachable")).toBe(true);
 controller.abort();await running;
 expect(readFileSync(join(store,"v1","origins","a","segments","000000000000.jsonl"),"utf8")).toContain("offline.txt");
 const check=validator("ProgressEvent");
 for(const event of events)expect(check(JSON.parse(JSON.stringify(event)))).toBe(true);
 expect(existsSync(join(a.options.worktree,".cache","f","daemon.lock"))).toBe(false);
},60000);

test("the daemon propagates an edit between two running replicas",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 await shut(a);await shut(b);
 const controller=new AbortController(),runs=[runV1(a.options,controller.signal),runV1(b.options,controller.signal)];
 write(a,"live/file.txt","hello from the daemon");
 await until(()=>read(b,"live/file.txt")==="hello from the daemon");
 rmSync(at(a,"live/file.txt"));
 await until(()=>read(b,"live/file.txt")===undefined);
 controller.abort();await Promise.all(runs);
},60000);

test("torn writer state is never read and torn local staging files and stale locks are cleaned up",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"whole.txt","complete");await publish(a);
 const segment=join(store,"v1","origins","a","segments","000000000000.jsonl");
 appendFileSync(segment,'{"version":1,"hlc":"17310');
 await follow(b);
 expect(read(b,"whole.txt")).toBe("complete");
 write(a,"after.txt","after the tear");await publish(a);await follow(b);
 expect(read(b,"after.txt")).toBe("after the tear");
 await shut(b);
 const directory=join(b.options.worktree,".cache","f");
 writeFileSync(join(directory,"tmp","half-written"),"partial");
 const child=Bun.spawnSync([process.execPath,"--version"]);
 writeFileSync(join(directory,"daemon.lock"),JSON.stringify({version:1,pid:child.pid,startMs:(()=>{const read=readProcessStartV1(child.pid);return typeof read==="number"?read:1;})(),originId:"b"}));
 await open(b);
 expect(existsSync(join(directory,"tmp","half-written"))).toBe(false);
 await expect(openReplicaV1(b.options)).rejects.toBeInstanceOf(ReplicaBusyV1);
 expect(JSON.parse(readFileSync(join(directory,"daemon.lock"),"utf8")).pid).toBe(process.pid);
});

test("verify leaves the derived git caches the pack gate keeps on a machine out of the drift, as the running replica does",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"p.txt","pristine");await publish(a);await follow(b);await shut(a);await shut(b);
 write(b,".git/objects/info/commit-graphs/commit-graph-chain","local chain\n");write(b,".git/objects/info/packs","P pack-local.pack\n");
 expect(await verifyV1(b.options)).toMatchObject({ok:true,drift:[]});
 write(b,".git/packed-refs","# stray\n");
 expect((await verifyV1(b.options)).drift.map(item=>[item.path,item.kind])).toEqual([[".git/packed-refs","extra-local"]]);
});

test("verify rehashes the tree against state and store and names every drift",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"p.txt","pristine");write(a,"q.txt","quiet");write(a,"r.txt","remote");await publish(a);await follow(b);await shut(a);await shut(b);
 expect(await verifyV1(b.options)).toMatchObject({ok:true,drift:[],truncated:false});
 write(b,"p.txt","tampered");rmSync(at(b,"q.txt"));write(b,"stray.txt","extra");
 const report=await verifyV1(b.options);
 expect(report.ok).toBe(false);
 expect(report.drift.map(item=>[item.path,item.kind])).toEqual(expect.arrayContaining([["p.txt","content"],["q.txt","missing-local"],["stray.txt","extra-local"]]));
 expect(validator("VerifyReport")(JSON.parse(JSON.stringify(report)))).toBe(true);
 if(python){const {status}=oracleCompare(b.options.storeRoot,b);expect(status).toBe(1);}
});

test("opening a replica reclaims the staging files that a kill -9 left, in the store and in .cache/f/tmp, and spares those of a live process",async()=>{
 const {store,machines}=await fleet(["a"]),[a]=machines as [Machine];
 await shut(a);
 const child=Bun.spawn(["sleep","30"]),pid=child.pid;
 child.kill(9);await child.exited;
 const tmp=join(store,"v1","tmp"),local=join(a.options.worktree,".cache","f","tmp"),hex="0123456789abcdef";
 mkdirSync(tmp,{recursive:true});mkdirSync(local,{recursive:true});
 const own=ownProcessIdentityV1().startMs;for(const name of [`a-${pid}-1000-${hex}`,`a-${process.pid}-${own}-${hex}`,`b-${pid}-1000-${hex}`,`relay-${hex}`])writeFileSync(join(tmp,name),"torn");
 writeFileSync(join(local,"torn"),"torn");
 await open(a);
 expect(readdirSync(tmp).sort()).toEqual([`a-${process.pid}-${own}-${hex}`,`b-${pid}-1000-${hex}`,`relay-${hex}`].sort());
 expect(readdirSync(local)).toEqual([]);
});

const longDirectory=`${"d".repeat(100)}/${"e".repeat(100)}/${"f".repeat(100)}`;

test("a path longer than the limit is refused with a visible event when scanned and when touched, counted by status --deep and listed by verify",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"fine.txt","fine");write(a,`${longDirectory}/long.txt`,"too long");
 const touched=`${longDirectory}/long.txt`;
 await publishOnceV1(a.replica!,undefined,[touched]);
 expect(a.events.filter(event=>event.event==="refused"&&event.path===touched).map(event=>event.reason)).toEqual(["too-long"]);
 await publish(a);
 expect(a.events.filter(event=>event.event==="refused"&&event.reason==="too-long").length).toBeGreaterThanOrEqual(2);
 await follow(b);
 expect(read(b,"fine.txt")).toBe("fine");expect(read(b,touched)).toBeUndefined();
 expect((await statusV1(a.options)).refused).toBeNull();
 const status=await statusV1(a.options,true);
 expect(status.refused).toBe(1);expect(validator("Status")(JSON.parse(JSON.stringify(status)))).toBe(true);
 await shut(a);await shut(b);
 const report=await verifyV1(a.options);
 expect(report.ok).toBe(true);expect(report.refusedTotal).toBe(1);
 expect(report.refused[0]!.reason).toBe("too-long");expect(touched.startsWith(report.refused[0]!.path)).toBe(true);
 expect(validator("VerifyReport")(JSON.parse(JSON.stringify(report)))).toBe(true);
});

test("refused paths are on record for the operator: status shows them without a scan, the record outlives the daemon and a refused path is never carried to the others",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 expect((await statusV1(a.options)).refusedPaths).toEqual({version:1,total:0,recent:[]});
 const touched=`${longDirectory}/long.txt`,colon="workers/x.txt.sample-2026-11-15T01:45:25Z.txt";
 write(a,"fine.txt","fine");write(a,touched,"too long");write(a,colon,"colon");
 await publish(a);await follow(b);
 expect(read(b,"fine.txt")).toBe("fine");expect(read(b,touched)).toBeUndefined();expect(read(b,colon)).toBeUndefined();
 await flushRefusalsV1(a.replica!);
 const status=await statusV1(a.options);
 expect(status.refused).toBeNull();
 const recorded=status.refusedPaths.recent;
 expect(recorded.map(item=>item.reason).sort()).toEqual(["illegal-character","too-long"]);
 expect(recorded.find(item=>item.reason==="illegal-character")!.path).toBe(colon);
 expect(touched.startsWith(recorded.find(item=>item.reason==="too-long")!.path)).toBe(true);
 expect(status.refusedPaths.total).toBe(2);
 expect(validator("Status")(JSON.parse(JSON.stringify(status)))).toBe(true);
 await shut(a);await shut(b);
 const again=await statusV1(a.options);
 expect(again.refusedPaths).toEqual(status.refusedPaths);
 const reopened=await open(a);
 expect(reopened.refusedPaths.record).toEqual(status.refusedPaths);
 await shut(a);
});

test("status reports the lag per origin, the queues and the preserved losses in a closed shape",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"s.txt","status");await publish(a);
 const behind=await statusV1(b.options,true);
 expect(behind.reachable).toBe(true);expect(behind.daemon).toEqual({running:true,pid:process.pid});
 const lag=behind.origins.find(item=>item.origin==="a")!;
 expect(lag.behindEvents).toBeGreaterThan(0);expect(lag.behindBytes).toBeGreaterThan(0);expect(lag.rejoinRequired).toBe(false);
 expect(behind.queue.outgoing).toBe(0);
 expect(validator("Status")(JSON.parse(JSON.stringify(behind)))).toBe(true);
 await follow(b);
 const caught=await statusV1(b.options);
 expect(caught.origins.find(item=>item.origin==="a")).toMatchObject({behindEvents:0,behindBytes:0});
 expect(caught.queue).toEqual({incoming:0,outgoing:null});expect(caught.lost).toBe(0);
});

posixTest("executable bits and relative symbolic links travel, absolute links never do",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"bin/run.sh","#!/bin/sh\n");chmodSync(at(a,"bin/run.sh"),0o755);
 write(a,"real.txt","target");symlinkSync("real.txt",at(a,"alias.txt"));symlinkSync("/etc/hosts",at(a,"absolute.txt"));
 await publish(a);await follow(b);
 expect(statSync(at(b,"bin/run.sh")).mode&0o111).not.toBe(0);
 expect(readlinkSync(at(b,"alias.txt"))).toBe("real.txt");
 expect(existsSync(at(b,"absolute.txt"))).toBe(false);
 expect(readFileSync(join(store,"v1","origins","a","segments","000000000000.jsonl"),"utf8")).not.toContain("absolute.txt");
 expect(a.events.some(event=>event.event==="refused"&&event.path==="absolute.txt")).toBe(true);
});

test("a path the receiver ignores is reported and never materialised",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(b,".gitignore",`${fixture.gitignore}*.late\n`);
 write(a,"x.late","late");await publish(a);await follow(b);
 expect(read(b,"x.late")).toBeUndefined();
 expect(b.events.some(event=>event.event==="refused"&&event.path==="x.late"&&event.reason==="ignored")).toBe(true);
});

test("a follower whose segments were compacted away recovers from the newest snapshot of that origin",async()=>{
 const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 write(a,"one.txt","1");write(a,"two.txt","2");await publish(a);
 await compactV1(store,"a",14,undefined,()=>{},Date.now,{worktree:releasedWorktreeV1()});
 rmSync(join(store,"v1","origins","a","segments","000000000000.jsonl"));
 expect(await follow(b)).toMatchObject({applied:2});
 expect(read(b,"one.txt")).toBe("1");expect(read(b,"two.txt")).toBe("2");
 expect(b.events.some(event=>event.event==="rejoin-required")).toBe(false);
});

test("relay carries the newest snapshot of a homed origin together with the blobs it references",async()=>{
 const s1=temp("store1"),s2=temp("store2"),a=machine("a",s1,"g1");
 write(a,".gitignore",fixture.gitignore);write(a,"s.txt","snap");await seedV1(a.options);
 await snapshotV1(s1,"a");
 await relayOnceV1(s2,s1,await homedOriginsV1(s1,"g1"));
 const entry=(await readNewestSnapshotV1(s2))?.manifest.get("s.txt");
 expect(entry?.sha256).toBeDefined();
 expect(existsSync(join(s2,"v1","blobs",entry!.sha256!.slice(0,2),entry!.sha256!))).toBe(true);
});

test("a future-dated event is held, earlier events and other origins proceed, and it is applied once the wall clock catches up",async()=>{
 const {store,machines}=await fleet(["a","b","c"]),[a,b,c]=machines as [Machine,Machine,Machine],base=Date.now()+5000,segment=join(store,"v1","origins","a","segments","000000000000.jsonl");
 let wallA=base,wallB=base;
 for(const who of machines)await shut(who);
 a.options={...a.options,now:()=>wallA};b.options={...b.options,now:()=>wallB};
 for(const who of machines)await open(who);
 write(a,"early.txt","early");await publish(a);
 wallA=base+120_000;
 write(a,"late.txt","late");await publish(a);
 write(a,"later.txt","later");await publish(a);
 write(c,"other.txt","other");await publish(c);
 const skews=()=>b.events.filter(event=>event.event==="clock-skew");
 expect(await follow(b)).toMatchObject({events:2,applied:2});
 expect(read(b,"early.txt")).toBe("early");expect(read(b,"other.txt")).toBe("other");
 expect(read(b,"late.txt")).toBeUndefined();expect(read(b,"later.txt")).toBeUndefined();
 expect(skews()).toHaveLength(1);expect(skews()[0]).toMatchObject({origin:"a",path:"late.txt",seconds:120});
 expect(validator("ProgressEvent")(JSON.parse(JSON.stringify(skews()[0])))).toBe(true);
 expect(b.replica!.clock.ms).toBeLessThan(base+120_000);
 const lines=readFileSync(segment,"utf8").split("\n"),stop=lines.findIndex(line=>line.includes('"late.txt"')),before={segment:0,bytes:Buffer.byteLength(`${lines.slice(0,stop).join("\n")}\n`)};
 expect(b.replica!.cursors.a).toEqual(before);
 const folded=await foldStoreV1(store,storeHeldFoldV1(store),undefined,()=>{},()=>base);
 expect(folded.manifest.has("early.txt")).toBe(true);expect(folded.manifest.has("late.txt")).toBe(false);expect(folded.cursors.a).toEqual(before);
 wallB=base+30_000;
 await follow(b);await follow(b);
 expect(skews()).toHaveLength(1);expect(read(b,"late.txt")).toBeUndefined();expect(b.replica!.cursors.a).toEqual(before);
 wallB=base+61_000;
 expect(await follow(b)).toMatchObject({events:2,applied:2});
 expect(read(b,"late.txt")).toBe("late");expect(read(b,"later.txt")).toBe("later");
 const head=(await readHeadV1(store,"a"))!;
 expect(b.replica!.cursors.a).toEqual({segment:head.segment,bytes:head.bytes});
 expect(skews()).toHaveLength(1);
});

test("state is a checkpoint plus an append-only delta log that survives a crash, a torn tail, a stale generation and a rollover",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 const paths=localPathsV1(b.options.worktree),header=async()=>(await readCheckpointV1(paths.checkpoint,()=>undefined))!,checkpoint=readFileSync(paths.checkpoint),first=(await header()).generation;
 const scan=()=>scanWalV1(readFileSync(paths.wal)),records=()=>scan().payloads.flatMap(payload=>decodeRecordsV1(payload)),removal=(path:string)=>frameV1([...payloadsV1([{kind:"files",path,entry:null}])][0]!);
 write(a,"one.txt","1");write(a,"two.txt","2");await publish(a);await follow(b);
 expect(Buffer.compare(readFileSync(paths.checkpoint),checkpoint)).toBe(0);
 expect(scan()).toMatchObject({generation:first,verdict:"clean"});
 expect(records().some(record=>record.kind==="files"&&record.path==="one.txt"&&record.entry?.operation==="put")).toBe(true);
 expect(records().some(record=>record.kind==="queue"&&record.path==="one.txt"&&record.entry===null)).toBe(true);
 await b.replica!.release();b.replica=undefined;
 appendFileSync(paths.wal,frameV1(new Uint8Array(40)).subarray(0,25));
 expect(scan().verdict).toBe("torn");
 const crashed=await open(b);
 expect(crashed.files.get("one.txt")?.operation).toBe("put");expect(crashed.files.get("two.txt")?.operation).toBe("put");
 expect(crashed.files.has("torn.txt")).toBe(false);expect(crashed.queue.size).toBe(0);
 expect(scan().verdict).toBe("clean");
 expect(await publish(b)).toMatchObject({published:0,deleted:0});
 await checkpointReplicaV1(crashed);
 const generation=(await header()).generation;
 expect(generation).toBe(first+1);expect(statSync(paths.wal).size).toBe(0);
 await shut(b);
 writeFileSync(paths.wal,Buffer.concat([walHeaderV1(generation-1),removal("one.txt")]));
 const stale=await open(b);
 expect(stale.files.get("one.txt")?.operation).toBe("put");expect(statSync(paths.wal).size).toBe(0);
 await shut(b);
 writeFileSync(paths.wal,Buffer.concat([walHeaderV1(generation),removal("one.txt")]));
 const replayed=await open(b);
 expect(replayed.files.has("one.txt")).toBe(false);expect(replayed.files.get("two.txt")?.operation).toBe("put");
 await replayed.release();b.replica=undefined;
 const filler=Array.from({length:100_000},(_,index)=>({kind:"files" as const,path:`filler/${"x".repeat(120)}${index}`,entry:null}));
 writeFileSync(paths.wal,Buffer.concat([walHeaderV1(generation),...[...payloadsV1(filler)].map(frameV1)]));
 await open(b);
 expect(statSync(paths.wal).size).toBeGreaterThan(8*1024*1024);
 write(b,"roll.txt","r");
 expect((await publish(b)).published).toBe(1);
 expect(statSync(paths.wal).size).toBe(0);
 expect((await header()).generation).toBe(generation+1);
 await shut(b);
 expect((await open(b)).files.get("roll.txt")?.operation).toBe("put");
 await shut(b);
},60000);

test("a same-size edit inside the racy window is detected while an old entry is still trusted by size and mtime",async()=>{
 const {store,machines}=await fleet(["a"]),[a]=machines as [Machine],stamp=Math.floor(Date.now()/1000),wall=stamp*1000+500;
 await shut(a);a.options={...a.options,now:()=>wall};await open(a);
 const edit=(path:string,text:string,seconds:number)=>{writeFileSync(at(a,path),text);utimesSync(at(a,path),seconds,seconds);};
 edit("fresh.txt","aaaa",stamp);edit("old.txt","aaaa",1_600_000_000);
 expect((await publish(a)).published).toBe(2);
 edit("fresh.txt","bbbb",stamp);edit("old.txt","bbbb",1_600_000_000);
 expect(await publish(a)).toMatchObject({published:1,touched:0});
 expect(await publish(a)).toMatchObject({published:0,touched:1});
 const paths=(await readEventsV1(store,"a",undefined)).events.map(event=>event.path);
 expect(paths.filter(path=>path==="fresh.txt")).toHaveLength(2);expect(paths.filter(path=>path==="old.txt")).toHaveLength(1);
 await shut(a);
 await open(a);
 expect(a.replica!.files.get("fresh.txt")?.seenMs).toBe(wall);
 expect(a.replica!.files.get("old.txt")?.seenMs).toBe(wall);
});

function prng(seed:number):()=>number{let state=seed>>>0;return ()=>{state=(state+0x6D2B79F5)>>>0;let value=Math.imul(state^state>>>15,1|state);value=value+Math.imul(value^value>>>7,61|value)^value;return ((value^value>>>14)>>>0)/4294967296;};}
const chaosPaths=Array.from({length:30},(_,index)=>index<20?`d${index%5}/n${index%2}/f${index}.txt`:`f${index}.txt`);
function expectedTree(store:string,manifest:Iterable<readonly [string,FleetManifestEntryV1]>):Record<string,string>{
 const rows:Record<string,string>={};
 for(const [path,entry] of manifest)if(entry.operation==="put"&&!hidden(path))rows[path]=readFileSync(blobPathV1(store,entry.sha256!),"utf8");
 return rows;
}
type Stage={store:string;group:string;members:Machine[]};
async function chaos(seed:number,stages:Stage[],options:{kill?:boolean}={}):Promise<void>{
 const random=prng(seed),all=stages.flatMap(stage=>stage.members),left=new Map<Machine,number>(all.map(who=>[who,40])),pick=<T>(items:readonly T[]):T=>items[Math.floor(random()*items.length)]!;
 const pull=async(from:Stage,into:Stage)=>relayOnceV1(into.store,from.store,await homedOriginsV1(from.store,from.group));
 const relays=async()=>{let moved=0;for(const [from,into] of stages.flatMap(one=>stages.filter(other=>other!==one).map(other=>[one,other] as const))){const result=await pull(from,into);moved+=result.origins+result.bytes+result.blobs;}return moved;};
 let serial=0;
 while([...left.values()].some(count=>count>0)){
  const roll=random();
  if(roll<0.5){
   const who=pick(all.filter(one=>left.get(one)!>0)),path=pick(chaosPaths);
   left.set(who,left.get(who)!-1);
   if(existsSync(at(who,path))&&random()<0.35)rmSync(at(who,path));else write(who,path,`${who.name}:${serial++}:${"x".repeat(Math.floor(random()*24))}`);
  }else if(roll<0.72)await publish(pick(all));
  else if(roll<0.94)await follow(pick(all));
  else if(roll<0.97&&stages.length>1)await relays();
  else if(options.kill){const who=pick(all);await who.replica!.release();who.replica=undefined;await open(who);}
 }
 let quiet=false,waited=false;
 for(let round=0;round<12&&!quiet;round++){
  let activity=0,held=0;
  for(const who of all){const result=await publish(who);activity+=result.published+result.deleted;held+=result.retry.length;}
  if(stages.length>1)activity+=await relays();
  for(const who of all){const result=await follow(who);activity+=result.applied+result.queued;}
  quiet=activity===0&&held===0;
  if(!quiet&&activity===0&&!waited){waited=true;await Bun.sleep(WATCH_POLICY_V1.coalesce.quietMilliseconds+500);}
 }
 expect(quiet).toBe(true);
 for(const who of all){const result=await publish(who);expect({machine:who.name,published:result.published,deleted:result.deleted,retry:result.retry}).toEqual({machine:who.name,published:0,deleted:0,retry:[]});}
 if(stages.length>1)expect(await relays()).toBe(0);
 for(const who of all){const result=await follow(who);expect({machine:who.name,applied:result.applied,queued:result.queued}).toEqual({machine:who.name,applied:0,queued:0});}
 for(const stage of stages){
  const folded=(await foldStoreV1(stage.store,storeHeldFoldV1(stage.store))).manifest,tree=expectedTree(stage.store,folded);
  for(const who of stage.members)expect({machine:who.name,tree:shared(who)}).toEqual({machine:who.name,tree});
  expect(await verifyV1(stage.members[0]!.options)).toMatchObject({ok:true,drift:[]});
 }
 if(stages.length>1){const [first,...rest]=stages;for(const stage of rest)expect(expectedTree(stage.store,(await foldStoreV1(stage.store,storeHeldFoldV1(stage.store))).manifest)).toEqual(expectedTree(first!.store,(await foldStoreV1(first!.store,storeHeldFoldV1(first!.store))).manifest));}
}

async function singleStage(names:readonly string[]):Promise<Stage>{
 const {store,machines}=await fleet(names);
 return {store,group:"g1",members:machines};
}

async function twoStages():Promise<Stage[]>{
 const s1=temp("store1"),s2=temp("store2"),first=["a","b","c"].map(name=>machine(name,s1,"g1")),second=["d","e"].map(name=>machine(name,s2,"g2"));
 write(first[0]!,".gitignore",fixture.gitignore);await seedV1(first[0]!.options);
 for(const who of first.slice(1))await joinV1(who.options);
 await relayOnceV1(s2,s1,await homedOriginsV1(s1,"g1"));
 for(const who of second)await joinV1(who.options);
 for(const who of [...first,...second])await open(who);
 return [{store:s1,group:"g1",members:first},{store:s2,group:"g2",members:second}];
}

for(const seed of [1,2,3])test(`five machines on one store make 40 random edits over 30 paths and converge without ping-pong (seed ${seed})`,async()=>{
 const stage=await singleStage(["a","b","c","d","e"]);
 try{await chaos(seed,[stage]);}finally{for(const who of stage.members)await shut(who);}
},120000);

for(const seed of [11,12])test(`five machines on two relayed stores converge in both directions without ping-pong (seed ${seed})`,async()=>{
 const stages=await twoStages();
 try{await chaos(seed,stages);}finally{for(const who of stages.flatMap(stage=>stage.members))await shut(who);}
},120000);

test("the sync switch agrees with the python oracle and holds the tree while off",async()=>{
 const root=temp("switch"),file=join(root,".cache","f","sync.json");
 expect(await syncEnabledV1(root)).toBe(true);
 const absent=Bun.spawnSync([python!,"-I",oracle,"sync",file],{stdout:"pipe",stderr:"pipe"});
 expect(absent.exitCode).toBe(0);
 expect(absent.stdout.toString().trim()).toBe("true");
 await setSyncEnabledV1(root,false);
 expect(await syncEnabledV1(root)).toBe(false);
 const present=Bun.spawnSync([python!,"-I",oracle,"sync",file],{stdout:"pipe",stderr:"pipe"});
 expect(present.exitCode).toBe(0);
 expect(present.stdout.toString().trim()).toBe("false");
 expect(JSON.parse(readFileSync(file,"utf8"))).toEqual({version:1,enabled:false,intent:"deliberate"});
 await setSyncEnabledV1(root,false,"temporary");
 expect(JSON.parse(readFileSync(file,"utf8"))).toEqual({version:1,enabled:false,intent:"temporary"});
 expect(await syncEnabledV1(root)).toBe(false);
 await setSyncEnabledV1(root,true);
 expect(existsSync(file)).toBe(false);
 const {machines}=await fleet(["a","b"]);
 const [a,b]=machines;
 try{
  await shut(a);await shut(b);
  await setSyncEnabledV1(a.options.worktree,false);
  write(a,"held.txt","stay");
  const stop=new AbortController();
  const running=runV1(a.options,stop.signal,event=>a.events.push(event));
  await until(()=>a.events.some(event=>event.event==="sync"&&event.reason==="off"));
  stop.abort();
  await running;
  await open(b);
  await follow(b);
  expect(read(b,"held.txt")).toBeUndefined();
 }finally{for(const who of machines)await shut(who);}
});

test("a parked daemon neither follows nor publishes and reports the sync event, an unparked one resumes",async()=>{
 const {store,machines}=await fleet(["a","b"]);
 const [a,b]=machines;
 try{
  await shut(a);await shut(b);
  await parkV1(store,a.options.originId,"test","old code",Date.now());
  write(a,"held.txt","stay");
  const stop=new AbortController();
  const running=runV1(a.options,stop.signal,event=>a.events.push(event));
  await until(()=>a.events.some(event=>event.event==="sync"&&event.reason==="off"));
  await open(b);await follow(b);
  expect(read(b,"held.txt")).toBeUndefined();
  writeFileSync(join(store,"v1","origins",a.options.originId,"protocol.json"),JSON.stringify({version:1,protocol:3}));
  expect((await unparkV1(store,a.options.originId)).resumed).toBe(false);
  writeFileSync(join(store,"v1","origins",a.options.originId,"protocol.json"),JSON.stringify({version:1,protocol:REPLICA_PROTOCOL_V1}));
  expect((await unparkV1(store,a.options.originId)).resumed).toBe(true);
  await until(()=>a.events.some(event=>event.event==="sync"&&event.reason==="on"));
  stop.abort();
  await running;
 }finally{for(const who of machines)await shut(who);}
});

for(const seed of [21,22])test(`machines killed and reopened in the middle of random edits still converge (seed ${seed})`,async()=>{
 const stages=seed===21?[await singleStage(["a","b","c","d","e"])]:await twoStages();
 try{await chaos(seed,stages,{kill:true});}finally{for(const who of stages.flatMap(stage=>stage.members))await shut(who);}
},120000);

const retirement=(origin:string,retired:boolean,offset:number,by:string="a"):RetirementV1=>({version:1,originId:origin,by,hlc:formatHlcV1({ms:1_700_000_000_000+offset,counter:0},by),wallMs:1_700_000_000_000+offset,reason:retired?"left the fleet":"",retired,...(retired?{}:{probation:{untilMs:1_700_000_000_000+offset+3_600_000}})});

test("retire reads its origin as the first argument and refuses every other positional word",()=>{
 const parsed=parseReplicaArgumentsV1(["retire","g1-m03","--reason","left the fleet","--force"]);
 expect([parsed.operation,parsed.target,parsed.values["--reason"],parsed.flags.has("--force")]).toEqual(["retire","g1-m03","left the fleet",true]);
 expect(parseReplicaArgumentsV1(["retire","--undo"]).target).toBeUndefined();
 expect(parseReplicaArgumentsV1(["retire","g1-m03","--undo"]).flags.has("--undo")).toBe(true);
 expect(()=>parseReplicaArgumentsV1(["retire","g1-m03","--bogus"])).toThrow("Unknown option for retire");
 expect(()=>parseReplicaArgumentsV1(["status","g1-m03"])).toThrow("Unknown option for status");
});

test("a retired daemon reports one retired event, publishes nothing but keeps applying what the fleet publishes, and resumes publishing after the undo",async()=>{
 const store=temp("store"),a=machine("a",store),b=machine("b",store),awaited=(condition:()=>boolean):Promise<void>=>until(condition,Number.MAX_SAFE_INTEGER);
 write(a,".gitignore",fixture.gitignore);write(a,"x.txt","one");await seedV1(a.options);await joinV1(b.options);
 await open(a);
 await writeRetirementV1(store,retirement("b",true,0));
 const controller=new AbortController(),running=runV1(b.options,controller.signal,event=>b.events.push(event));
 try{
  await awaited(()=>b.events.some(event=>event.event==="retired"));
  write(b,"x.txt","edited while retired");write(a,"y.txt","from a");await publish(a);
  await awaited(()=>read(b,"y.txt")==="from a");
  expect(b.events.filter(event=>event.event==="retired")).toHaveLength(1);
  expect(b.events.some(event=>event.event==="published")).toBe(false);
  expect(await readHeadV1(store,"b")).toBeUndefined();
  await awaited(()=>read(b,"y.txt")==="from a");
  expect(b.events.some(event=>event.event==="published")).toBe(false);
  expect(await readHeadV1(store,"b")).toBeUndefined();
  const report=await statusV1(b.options);
  expect(validator("Status")(report),JSON.stringify(validator("Status").errors?.[0])).toBe(true);
  expect(report.retired).toEqual({by:"a",reason:"left the fleet",wallMs:1_700_000_000_000});
  await writeRetirementV1(store,retirement("b",false,1000));
  await awaited(()=>existsSync(join(b.options.worktree,REBASELINE_POLICY_V1.resyncedFile))&&!existsSync(join(b.options.worktree,REBASELINE_POLICY_V1.file)));
  write(b,"resumed.txt","first put after the undo");
  await awaited(()=>existsSync(join(store,"v1","origins","b","head.json")));
  expect(b.events.filter(event=>event.event==="retired")).toHaveLength(1);
  expect(b.events.some(event=>event.event==="sync"&&event.reason==="on")).toBe(true);
  expect((await statusV1(b.options)).retired).toBeNull();
 }finally{controller.abort();await running;await shut(a);}
},60000);

const fixedCode=async()=>"f".repeat(64);
test("the relay copies retirement records of every origin, the newer record wins in both directions, and a compaction keeps them",async()=>{
 const one=temp("store1"),two=temp("store2"),a=machine("a",one);
 write(a,".gitignore",fixture.gitignore);write(a,"x.txt","one");await seedV1(a.options);
 await writeRetirementV1(one,retirement("a",true,0),fixedCode);
 await writeRetirementV1(one,retirement("z9",true,0),fixedCode);
 const pull=async(from:string,group:string,into:string)=>relayOnceV1(into,from,await homedOriginsV1(from,group));
 await pull(one,"g1",two);
 expect(readFileSync(retiredPathV1(two,"a"),"utf8")).toBe(readFileSync(retiredPathV1(one,"a"),"utf8"));
 expect((await readRetirementV1(two,"z9"))?.retired).toBe(true);
 await writeRetirementV1(two,retirement("a",false,5000,"b"),fixedCode);
 await pull(one,"g1",two);
 expect((await readRetirementV1(two,"a"))?.retired).toBe(false);
 await pull(two,"g1",one);
 expect(await readRetirementV1(one,"a")).toEqual(retirement("a",false,5000,"b"));
 await compactV1(one,"a",0,undefined,()=>{},Date.now,{worktree:releasedWorktreeV1()});
 expect(await readRetirementV1(one,"a")).toEqual(retirement("a",false,5000,"b"));
 expect(existsSync(retiredPathV1(one,"z9"))).toBe(true);
});

test("the Python model agrees on the repair vectors",()=>{
 if(python){const result=Bun.spawnSync([python,"-I",oracle,"repairs",fixturePath,join(import.meta.dirname,"..","🧬️schema","🔣️.json")],{stdout:"pipe",stderr:"pipe"});expect(result.exitCode).toBe(0);}
});

for(const vector of fixture.repairs)test(`a repair after a drift keeps a local deletion that is not published yet and the next walk publishes it, a requested repair restores it: ${vector.name}`,async()=>{
 {
  const {store,machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
  try{
   for(const path of vector.applied)write(a,path,`text ${path}`);
   await settle(machines);
   for(const path of vector.applied.filter(path=>!vector.disk.includes(path)))rmSync(at(b,path));
   const queued=await repairV1(b.replica!,undefined,vector.trigger as "drift"|"request");
   expect({vector:vector.name,queued}).toEqual({vector:vector.name,queued:vector.restored.length});
   await settle(machines);
   const manifest=(await foldStoreV1(store,storeHeldFoldV1(store))).manifest;
   for(const path of vector.applied){
    const present=!vector.disk.includes(path)?vector.restored.includes(path):true;
    expect({vector:vector.name,path,disk:existsSync(at(b,path)),manifest:manifest.get(path)?.operation}).toEqual({vector:vector.name,path,disk:present,manifest:present?"put":"delete"});
    expect(existsSync(at(a,path))).toBe(present);
   }
  }finally{for(const who of machines)await shut(who);}
 }
});

test("status names a volume below the apply reserve with the files that wait, in both languages, and validates against the schema",async()=>{
 const {machines}=await fleet(["a"]),[a]=machines as [Machine];
 try{
  const low=async()=>({free:3*2**30,total:926*2**30}),high=async()=>({free:200*2**30,total:926*2**30});
  const short=await statusV1({...a.options,space:low});
  expect(short.disk).toEqual({freeBytes:3*2**30,reserveBytes:10*2**30,short:true});
  expect(validator("Status")(JSON.parse(JSON.stringify(short)))).toBe(true);
  expect((await statusV1({...a.options,space:high})).disk).toEqual({freeBytes:200*2**30,reserveBytes:10*2**30,short:false});
  const texts=JSON.parse(readFileSync(join(import.meta.dirname,"..","📖️texts","🔣️.json"),"utf8")).messages??JSON.parse(readFileSync(join(import.meta.dirname,"..","📖️texts","🔣️.json"),"utf8"));
  const flat=JSON.stringify(texts);
  for(const key of ["status.disk.short","status.disk.ok","fleet.warning.disk-short"])expect(flat).toContain(`"${key}"`);
 }finally{for(const who of machines)await shut(who);}
});

test("the schedule rules (inbound yields to waiting local changes, publish lag after two minutes, log stamps) give the same answers in TypeScript and in the Python model",async()=>{
 const {stampLogLineV1,stampingV1}=await import("../🛟️supervisor/🟦️.ts");
 if(python){const result=Bun.spawnSync([python,"-I",oracle,"schedule",fixturePath],{stdout:"pipe",stderr:"pipe"});expect(result.exitCode).toBe(0);}
 for(const row of fixture.schedule.yields)expect({row:row.name,value:inboundYieldsV1(row.elapsed,row.slice,row.pending)}).toEqual({row:row.name,value:row.expected});
 for(const row of fixture.schedule.lags)expect({row:row.name,value:publishLagV1(row.pendingSince??undefined,row.now,row.lag)}).toEqual({row:row.name,value:row.expected});
 for(const row of fixture.schedule.stamps)expect({row:row.name,value:stampLogLineV1(row.line,row.atMs)}).toEqual({row:row.name,value:row.stamped});
 const out:string[]=[],stamper=stampingV1(text=>out.push(text),()=>1796579685196);
 stamper.write("{\"event\":\"a\"}\npartial ");stamper.write("line\nnext");stamper.end();
 expect(out.join("")).toBe("{\"at\":\"2026-12-06T17:54:45.196Z\",\"event\":\"a\"}\n2026-12-06T17:54:45.196Z partial line\n2026-12-06T17:54:45.196Z next\n");
});

test("while local changes wait the inbound work writes new files only for its slice and the rest stays queued, then resumes",async()=>{
 const {machines}=await fleet(["a","b"]),[a,b]=machines as [Machine,Machine];
 try{
  for(let index=0;index<40;index++)write(a,`bulk/${index}.txt`,`text ${index}`);
  await publish(a);
  let waiting=true;
  holdInboundForPublishV1(b.replica!,()=>waiting,0);
  await follow(b);
  const during=Object.keys(shared(b)).filter(path=>path.startsWith("bulk/")).length;
  expect(during).toBeLessThan(40);
  expect(b.replica!.queue.size).toBeGreaterThan(0);
  waiting=false;
  await follow(b);await follow(b);
  expect(Object.keys(shared(b)).filter(path=>path.startsWith("bulk/"))).toHaveLength(40);
 }finally{for(const who of machines)await shut(who);}
});

test("a file the fleet deleted that reappears untouched on a replica that missed the delete is reconciled away, never republished; one written after the delete is an edit",async()=>{
 const {machines:[a,b]}=await fleet(["a","b"]);
 write(a!,"old/stale.txt","stale\n");write(a!,"old/fresh.txt","fresh\n");
 await settle([a!,b!]);
 expect(read(b!,"old/stale.txt")).toBe("stale\n");
 rmSync(at(a!,"old/stale.txt"));rmSync(at(a!,"old/fresh.txt"));
 await settle([a!,b!]);
 expect(read(b!,"old/stale.txt")).toBeUndefined();
 write(b!,"old/stale.txt","stale\n",false);utimesSync(at(b!,"old/stale.txt"),1_000_000,1_000_000);
 write(b!,"old/fresh.txt","reborn\n","future");
 await settle([a!,b!]);
 expect(read(a!,"old/stale.txt")).toBeUndefined();
 expect(read(b!,"old/stale.txt")).toBeUndefined();
 expect(lostFiles(b!).some(file=>file.endsWith("/stale.txt")&&JSON.parse(readFileSync(join(file,"..",".lost.json"),"utf8")).path==="old/stale.txt")).toBe(true);
 expect(read(a!,"old/fresh.txt")).toBe("reborn\n");
 await shut(a!);await shut(b!);
});

test("the closed kind field is published only when every live origin advertises protocol 2 (the fleet reads `reassert` from protocol 3): a reader without protocol.json keeps publishers on the shape it parses",async()=>{
 const segmentsOf=(store:string,origin:string):string=>{const directory=join(store,"v1","origins",origin,"segments");return readdirSync(directory).map(name=>readFileSync(join(directory,name),"utf8")).join("");};
 const elder=(store:string,advertise:boolean):void=>{const directory=join(store,"v1","origins","elder");mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"attest.json"),"{}");if(advertise)writeFileSync(join(directory,"protocol.json"),JSON.stringify({version:1,protocol:2}));};
 const held=temp("store");elder(held,false);
 const {machines:[a]}=await fleet(["a"],held);
 write(a!,"gate.txt","one\n");await publish(a!);rmSync(at(a!,"gate.txt"));await publish(a!);
 expect(segmentsOf(held,"a")).toContain("\"path\":\"gate.txt\"");
 expect(segmentsOf(held,"a")).not.toContain("\"kind\"");
 expect(JSON.parse(readFileSync(join(held,"v1","origins","a","protocol.json"),"utf8"))).toEqual({version:1,protocol:4});
 await shut(a!);
 const ready=temp("store");elder(ready,true);
 const {machines:[b]}=await fleet(["b"],ready);
 write(b!,"gate.txt","one\n");await publish(b!);rmSync(at(b!,"gate.txt"));await publish(b!);
 expect(segmentsOf(ready,"b")).toContain("\"kind\":\"file\"");
 await shut(b!);
 expect(await fleetProtocolV1(held,"a")).toBe(1);
 expect(await fleetProtocolV1(held,"a",Date.now()+8*24*3600*1000)).toBe(4);
 expect(await fleetProtocolV1(ready,"b")).toBe(2);
});

test("a put whose path differs only by case from a live manifest path is refused with a typed finding and published once the twin is gone",async()=>{
 const {machines:[a]}=await fleet(["a"]);
 try{
  const twin="Other/Case.txt",hlc=`${1_800_000_000_000}-000000-peer`;
  a!.replica!.manifest.set(twin,{hlc,operation:"put",sha256:sha("x"),bytes:1,executable:false});
  write(a!,"other/case.txt","y");
  await publish(a!);
  const refused=a!.events.filter(event=>event.event==="blocked"&&event.reason==="case-collision");
  expect(refused.length).toBe(1);
  expect(refused[0]!.path).toBe("other/case.txt");
  expect(refused[0]!.message).toContain(twin);
  expect(refused[0]!.message).toContain("Schreibweise");
  expect(a!.replica!.manifest.get("other/case.txt")?.operation).not.toBe("put");
  a!.replica!.manifest.set(twin,{hlc:`${1_800_000_000_001}-000000-peer`,operation:"delete"});
  (a!.replica!.settings as {now:()=>number}).now=()=>Date.now()+60_000;
  await publish(a!);
  expect(a!.replica!.manifest.get("other/case.txt")?.operation).toBe("put");
 }finally{await shut(a!);}
});

test("a case rename on one machine keeps the content on every machine: the delete of the old spelling never removes the file of the new one",async()=>{
 const {machines:[a,b]}=await fleet(["a","b"]);
 try{
  write(a!,"Cd/x.txt","same-bytes");
  await settle([a!,b!]);
  expect(read(b!,"Cd/x.txt")).toBe("same-bytes");
  rmSync(at(b!,"Cd"),{recursive:true});
  write(b!,"cd/x.txt","same-bytes");
  await settle([a!,b!]);
  await settle([a!,b!]);
  expect(read(a!,"cd/x.txt")).toBe("same-bytes");
  expect(read(b!,"cd/x.txt")).toBe("same-bytes");
  expect(lostFiles(a!).length+lostFiles(b!).length).toBe(0);
  const tracked=(who:Machine)=>[...(who.replica!.manifest as any).ids()].map((id:number)=>who.replica!.book.name(id)).filter((name:string)=>name.toLowerCase()==="cd/x.txt"&&who.replica!.manifest.get(name)?.operation==="put");
  expect(tracked(a!).length).toBe(1);
 }finally{await shut(a!);await shut(b!);}
});

test("a stale copy of a content the head replaced between two looks is held although the ring never saw it",async()=>{
 const {store,machines:[a]}=await fleet(["a"]);
 try{
  const path="rr/h.txt",hex=(letter:string)=>letter.repeat(64),now=Date.now();
  const put=(step:number,letter:string,base:string|null):FleetEventV1=>({version:1,hlc:`${now+step}-000000-p`,operation:"put",path,sha256:hex(letter),bytes:1,executable:false,base:base===null?null:hex(base)} as FleetEventV1);
  await appendEventsV1(store,"p",[put(1,"1",null),put(2,"2","1"),put(3,"3","2")]);
  await follow(a!);
  expect(a!.replica!.manifest.get(path)?.sha256).toBe(hex("3"));
  await appendEventsV1(store,"p",[put(4,"2",null)]);
  await follow(a!);
  expect(a!.replica!.manifest.get(path)?.sha256).toBe(hex("3"));
  expect(readFileSync(join(a!.options.worktree,".cache","f","held-stale.jsonl"),"utf8")).toContain(hex("2"));
 }finally{await shut(a!);}
});

test("a machine that holds spelling A follows the head that deletes A and holds the fold-equal spelling B: the directory is renamed with its subtree and A is never published again",async()=>{
 const {store,machines:[a]}=await fleet(["a"]);
 try{
  write(a!,"Zz/f.txt","keep");write(a!,"Zz/sub/g.txt","deeper");
  await settle([a!]);
  write(a!,"Zz/build.log","local");
  const now=Date.now(),put=(step:number,path:string,text:string):FleetEventV1=>({version:1,hlc:`${now+step}-000000-p`,operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base:null} as FleetEventV1);
  const gone=(step:number,path:string,text:string):FleetEventV1=>({version:1,hlc:`${now+step}-000000-p`,operation:"delete",path,base:sha(text)} as FleetEventV1);
  await appendEventsV1(store,"p",[put(1,"zz/f.txt","keep"),gone(2,"Zz/f.txt","keep"),put(3,"zz/sub/g.txt","deeper"),gone(4,"Zz/sub/g.txt","deeper")]);
  await follow(a!);await follow(a!);
  expect(readdirSync(a!.options.worktree).filter(name=>name.toLowerCase()==="zz")).toEqual(["zz"]);
  expect(read(a!,"zz/f.txt")).toBe("keep");
  expect(read(a!,"zz/sub/g.txt")).toBe("deeper");
  expect(read(a!,"zz/build.log")).toBe("local");
  await publish(a!);await publish(a!);
  expect(a!.replica!.manifest.get("Zz/f.txt")?.operation).toBe("delete");
  expect(a!.replica!.manifest.get("zz/f.txt")?.operation).toBe("put");
 }finally{await shut(a!);}
});

test("an intent that covers spelling A renames the disk to the live fold-equal spelling B and publishes the delete of A",async()=>{
 const {store,machines:[a]}=await fleet(["a"]);
 try{
  write(a!,"Ww/g.txt","keep");
  await settle([a!]);
  const now=Date.now();
  await appendEventsV1(store,"p",[{version:1,hlc:`${now+1}-000000-p`,operation:"put",path:"ww/g.txt",sha256:sha("keep"),bytes:4,executable:false,base:null} as FleetEventV1]);
  await follow(a!);
  const {writeDeleteIntentV1}=await import("../🧯️delete-breaker/🗑️ledger/🟦️.ts");
  await writeDeleteIntentV1(store,{version:1,id:"retire-ww",origin:"a",prefix:"Ww",maximum:5,wallMs:Date.now(),untilMs:Date.now()+600_000,reason:"retire the capital spelling"});
  await publish(a!);await publish(a!);
  expect(readdirSync(a!.options.worktree).filter(name=>name.toLowerCase()==="ww")).toEqual(["ww"]);
  expect(read(a!,"ww/g.txt")).toBe("keep");
  expect(a!.replica!.manifest.get("Ww/g.txt")?.operation).toBe("delete");
  expect(a!.replica!.manifest.get("ww/g.txt")?.operation).toBe("put");
 }finally{await shut(a!);}
});

test("a stale copy of a content the own publishes replaced is held",async()=>{
 const {store,machines:[a]}=await fleet(["a"]);
 try{
  write(a!,"rr/own.txt","one");await publish(a!);
  write(a!,"rr/own.txt","two","future");await publish(a!);
  write(a!,"rr/own.txt","three","future");await publish(a!);
  expect(a!.replica!.manifest.get("rr/own.txt")?.sha256).toBe(sha("three"));
  await appendEventsV1(store,"p",[{version:1,hlc:`${Date.now()+5}-000000-p`,operation:"put",path:"rr/own.txt",sha256:sha("one"),bytes:3,executable:false,base:null} as FleetEventV1]);
  await follow(a!);
  expect(a!.replica!.manifest.get("rr/own.txt")?.sha256).toBe(sha("three"));
 }finally{await shut(a!);}
});

test("a revert intent publishes the older disk content once over the head, without it the older copy is held",async()=>{
  const {store,machines:[a,b]}=await fleet(["a","b"]);
 try{
  write(b!,"rv/x.txt","one");await publish(b!);await follow(a!);
  write(b!,"rv/x.txt","two","future");await publish(b!);await follow(a!);
  expect(read(a!,"rv/x.txt")).toBe("two");
  write(a!,"rv/x.txt","one");await publish(a!);await publish(a!);
  expect(a!.replica!.manifest.get("rv/x.txt")?.sha256).toBe(sha("two"));
  const {writeDeleteIntentV1}=await import("../🧯️delete-breaker/🗑️ledger/🟦️.ts");
  await writeDeleteIntentV1(store,{version:1,id:"revert-rv-x",origin:"a",prefix:"rv/x.txt",maximum:1,wallMs:Date.now(),untilMs:Date.now()+600_000,reason:"restore the owner content",kind:"revert"});
  await publish(a!);await publish(a!);
  expect(a!.replica!.manifest.get("rv/x.txt")?.sha256).toBe(sha("one"));
  expect(read(a!,"rv/x.txt")).toBe("one");
 }finally{await shut(a!);await shut(b!);}
});

test("after a resume a restore of earlier content that the fleet published is held with its bytes under lost/ and a ledger record, and a write after the last sync is a real revert otherwise",async()=>{
 const {machines:[a,b]}=await fleet(["a","b"]);
 try{
  for(const path of ["rs/held.txt","rs/real.txt"]){write(b!,path,"one");await publish(b!);await follow(a!);write(b!,path,"two","future");await publish(b!);await follow(a!);expect(read(a!,path)).toBe("two");}
  await Bun.sleep(30);
  const {markResumedV1}=await import("../🟦️.ts");markResumedV1(a!.replica!);
  const fresh=(path:string):void=>{const file=at(a!,path);writeFileSync(file,"one");const stamp=Date.now()/1000;utimesSync(file,stamp,stamp);};
  fresh("rs/held.txt");fresh("rs/real.txt");await Bun.sleep(30);
  await publishOnceV1(a!.replica!,undefined,["rs/held.txt"]);await publishOnceV1(a!.replica!,undefined,["rs/held.txt"]);
  expect(a!.replica!.manifest.get("rs/held.txt")?.sha256).toBe(sha("two"));await follow(a!);await follow(a!);expect(read(a!,"rs/held.txt")).toBe("two");
  const kept=(directory:string):string[]=>{const found:string[]=[];const walk=(folder:string):void=>{if(!existsSync(folder))return;for(const entry of readdirSync(folder,{withFileTypes:true}))entry.isDirectory()?walk(join(folder,entry.name)):found.push(readFileSync(join(folder,entry.name),"utf8"));};walk(directory);return found;};
  expect(kept(join(a!.replica!.paths.directory,"lost"))).toContain("one");
  const ledger=JSON.parse(readFileSync(join(a!.replica!.paths.directory,"conflicts.json"),"utf8")) as {conflicts:{path:string;loserSha256:string}[]};
  expect(ledger.conflicts.some(record=>record.path==="rs/held.txt"&&record.loserSha256===sha("one"))).toBe(true);
  const later=Date.now()/1000+5;utimesSync(at(a!,"rs/real.txt"),later,later);
  await publishOnceV1(a!.replica!,undefined,["rs/real.txt"]);
  expect(a!.replica!.manifest.get("rs/real.txt")?.sha256).toBe(sha("one"));
 }finally{await shut(a!);await shut(b!);}
});

test("a manifest-only spelling that no intent covers is never deleted, one under an intent is retired and the spelling on the disk stays",async()=>{
 const {store,machines:[a]}=await fleet(["a"]);
 try{
  write(a!,"rr/y.txt","keep");
  await settle([a!]);
  const twin="Rr/Y.txt",put=(hlc:string)=>({hlc,operation:"put" as const,sha256:sha("old"),bytes:3,executable:false});
  a!.replica!.manifest.set(twin,put(`${1_800_000_000_000}-000000-peer`));
  a!.replica!.queue.addId(a!.replica!.book.find(twin)!);
  await publish(a!);
  expect(a!.replica!.manifest.get(twin)?.operation).toBe("put");
  const {writeDeleteIntentV1}=await import("../🧯️delete-breaker/🗑️ledger/🟦️.ts");
  await writeDeleteIntentV1(store,{version:1,id:"retire-rr",origin:"a",prefix:"Rr",maximum:5,wallMs:Date.now(),untilMs:Date.now()+600_000,reason:"retire the upper-case spelling"});
  await publish(a!);
  expect(a!.replica!.manifest.get(twin)?.operation).toBe("delete");
  expect(a!.replica!.queue.has(twin)).toBe(false);
  expect(read(a!,"rr/y.txt")).toBe("keep");
  expect(a!.replica!.manifest.get("rr/y.txt")?.operation).toBe("put");
 }finally{await shut(a!);}
});

test("the inbound slice rule decides every shared case like the Rust replica and agrees with the schema",()=>{
 const publish=schema.definitions.Publish.const;
 for(const name of ["inboundSliceMilliseconds","backlogEntries","backlogSliceMilliseconds"] as const)expect(inboundSlice[name]).toBe(publish[name]);
 for(const row of inboundSlice.cases)expect({row:row.name,value:inboundSliceV1(row.queued,row.slice)}).toEqual({row:row.name,value:row.expected});
});
