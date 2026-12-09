/** 💥️ Plays the kill-point sweeps of `🧫️fixtures/💥️killpoints.json` against the TypeScript daemon: a kill before or after every filesystem mutation of one publish or follow round must leave state that converges to the expected tree on both machines and verifies clean. The Rust engine plays the same file with its own mutation numbering.
 * @see ./🦀️.rs
 * @see ../../🧪️tests/💥️killpoints.ts */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {installKillPointsV1,KillPointV1} from "../../../🛡️resilience/🧪️tests/💥️killpoints.ts";
import fixture from "./🧫️fixtures/💥️killpoints.json" with {type:"json"};

setDefaultTimeout(280_000);
const kill=await installKillPointsV1();
const {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1,verifyV1}=await import("../../🟦️.ts");
type ReplicaOptionsV1=import("../../🟦️.ts").ReplicaOptionsV1;
type ReplicaV1=import("../../🟦️.ts").ReplicaV1;

const scratch:string[]=[],fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,logFiles:[] as string[]};
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`engine-kill-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
type Who={name:string;options:ReplicaOptionsV1;replica?:ReplicaV1};
const at=(who:Who,path:string):string=>join(who.options.worktree,...path.split("/"));
const write=(who:Who,path:string,text:string,seconds:number):void=>{const file=at(who,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);utimesSync(file,seconds,seconds);};
const walk=(directory:string):string[]=>existsSync(directory)?readdirSync(directory,{withFileTypes:true}).flatMap(item=>item.isDirectory()?walk(join(directory,item.name)):[join(directory,item.name)]):[];
const shared=(who:Who):Record<string,string>=>{
 const root=who.options.worktree,rows:Record<string,string>={};
 for(const file of walk(root)){const path=file.slice(root.length+1);if(path.startsWith(".cache")||path===".git"||path.startsWith(".git/"))continue;rows[path]=lstatSync(file).isSymbolicLink()?"link":readFileSync(file,"utf8");}
 return rows;
};
const open=async(who:Who):Promise<void>=>{who.replica=await openReplicaV1(who.options);};
const die=(who:Who):void=>{who.replica=undefined;writeFileSync(join(who.options.worktree,".cache","f","daemon.lock"),JSON.stringify({version:1,pid:2147483646,startMs:1,originId:who.name}));};
const settle=async(all:readonly Who[]):Promise<void>=>{for(let round=0;round<fixture.settleRounds;round++){for(const who of all)await publishOnceV1(who.replica!);for(const who of all)await followOnceV1(who.replica!);}};
type Sweep=(typeof fixture.sweeps)[number];

async function world():Promise<{a:Who;b:Who}>{
 const store=temp("store"),make=(name:string):Who=>({name,options:{worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast}}),a=make("a"),b=make("b");
 for(const [path,text] of Object.entries(fixture.world.files))write(a,path,text,fixture.world.mtime);
 await seedV1(a.options);await joinV1(b.options);await open(a);await open(b);await settle([a,b]);
 return {a,b};
}

async function prepare(w:{a:Who},sweep:Sweep):Promise<void>{
 for(const step of sweep.prepare as {write?:Record<string,string>;delete?:string[];publish?:boolean}[]){
  for(const [path,text] of Object.entries(step.write??{}))write(w.a,path,text,fixture.world.mtime+100);
  for(const path of step.delete??[])rmSync(at(w.a,path));
  if(step.publish===true)await publishOnceV1(w.a.replica!);
 }
}

for(const sweep of fixture.sweeps)test(`a kill at any filesystem mutation of the ${sweep.name} round converges to the same tree on both machines and verifies clean`,async()=>{
 const act=async(w:{a:Who;b:Who}):Promise<void>=>{if(sweep.act.do==="publish")await publishOnceV1(w.a.replica!);else await followOnceV1(w.b.replica!);};
 kill.reset();
 const dry=await world();await prepare(dry,sweep);kill.reset();await act(dry);
 const total=kill.count();
 expect(total,`${sweep.name} must have mutations`).toBeGreaterThanOrEqual(sweep.minimumKills);
 let killed=0;
 for(const mode of ["before","after"] as const)for(let index=0;index<total;index++){
  kill.reset();
  const w=await world();await prepare(w,sweep);
  kill.reset();kill.arm(index,mode);
  let died=false;
  try{await act(w);}catch(error){if(!(error instanceof KillPointV1))throw error;died=true;}
  finally{await kill.disarm();}
  if(died)killed++;
  die(w.a);die(w.b);await open(w.a);await open(w.b);await settle([w.a,w.b]);
  const context=`${sweep.name} ${mode} ${index} (${kill.last()[index]??"?"})`;
  expect<unknown>(shared(w.a),context).toEqual(sweep.expected);
  expect<unknown>(shared(w.b),context).toEqual(sweep.expected);
  for(const who of [w.a,w.b]){const report=await verifyV1(who.options);expect(report.drift,context).toEqual([]);}
  for(const who of [w.a,w.b])if(who.replica!==undefined)await closeReplicaV1(who.replica).catch(()=>undefined);
 }
 expect(killed).toBeGreaterThan(0);
});
