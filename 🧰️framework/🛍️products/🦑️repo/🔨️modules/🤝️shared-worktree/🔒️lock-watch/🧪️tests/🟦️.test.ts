/** 🧪️ The lock watch against its language-agnostic fixtures: the rounds through fake ports, the one-at-a-time claim, the workers and the stage folder.
 * @see ./🧫️fixtures/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {lockToolchainV1} from "../../🔀️lock-correction/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {lockClaimV1,lockInventoryOfV1,lockInventoryTextV1,lockStageFolderV1,lockWorkersV1} from "../🔌️adapters/🟦️.ts";
import {lockInventoryV1,type LockInventoryV1} from "../🧮️inventory/🟦️.ts";
import {lockRowTextV1} from "../📖️texts/🟦️.ts";
import {lockWatchRoundV1,lockWatchStateV1,type LockHeldStageV1,type LockRowV1,type LockWatchPortsV1,type LockWatchStateV1,type LockPolicyV1} from "../🟦️.ts";
import {lockCacheV1,lockFetchIndexV1,lockIndexedV1,lockIndexPathV1,lockWantedV1} from "../🗂️index/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};

type Edits=readonly (readonly string[])[];
const preload=process.env.LOCK_WATCH_PRELOAD?["--preload",process.env.LOCK_WATCH_PRELOAD]:[];
const scratch:string[]=[];
const temporary=():string=>{const path=mkdtempSync(join(tmpdir(),"lock-watch-test-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const apply=(files:Map<string,string>,edits:Edits):void=>{for(const[path,old,fresh]of edits){const text=files.get(path!)!;expect(text).toContain(old!);files.set(path!,text.replace(old!,()=>fresh!));}};
const valid=(definition:string,value:unknown):void=>{expect(compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema as never).validate(value)).toEqual([]);};

const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const folders=["app","tool","."];

function machine(files:Map<string,string>){
 const rows:LockRowV1[]=[],judged:string[]=[],read:string[]=[],abort=new AbortController(),times=new Map<string,number>(),offers=new Map<string,string>();
 let stage:LockHeldStageV1|undefined,saved:{state:string;inventory:string}|undefined,writes=0,saves=0,clock=1_000_000_000;
 const step={gaps:{} as Record<string,string[][]>,second:undefined as Record<string,string[][]>|undefined,young:[] as string[],freeGiB:100,verdict:"accepted",fillsAfterRead:false,missing:{} as Record<string,string[]>,network:true,got:false,silent:[] as string[]};
 const fetched:string[]=[];
 const stats={
  stat:(path:string)=>{const text=path.endsWith("/")?[...files.keys()].join():files.get(path);return text===undefined?undefined:{size:text.length,mtimeMs:step.young.includes(path)?clock-60_000:times.get(path)??0};},
  sum:(path:string)=>{const text=path.endsWith("/")?"":files.get(path);return text===undefined?undefined:sha(text);},
 };
 const reachOf=(folder:string):string[]=>(fixtures.reach as Record<string,string[]>)[folder]!;
 const lockOf=(folder:string):string=>folder==="."?"Cargo.lock":folder+"/Cargo.lock";
 const ports:LockWatchPortsV1={
  ...stats,
  folders:()=>folders,
  async read(wanted,phase){
   read.push(...wanted);
   if(step.fillsAfterRead)step.freeGiB=24;
   const gaps=phase==="confirming"&&step.second?step.second:step.gaps;
   return new Map(wanted.filter(folder=>!step.silent.includes(folder)).map(folder=>[folder,{reading:{gaps:(gaps[folder]??[]).map(([manifest,line])=>({manifest:manifest!,line:line!,lock:folder+"/Cargo.lock"}))},reach:reachOf(folder)}]));
  },
  async correct(wanted){
   judged.push(...wanted);
   return new Map(wanted.map(folder=>{
    const before=files.get(lockOf(folder))!,after=before+"# corrected\n";
    offers.set(sha(after),after);
    return [folder,{verdict:(step.got?"accepted":step.verdict) as "accepted",base:sha(before),sum:sha(after),...step.verdict==="outside"?{detail:"+serde 1.0.0"}:{}}];
   }));
  },
  missing:folders=>new Map(folders.map(folder=>[folder,step.missing[folder]??[]])),
  async fetch(name){fetched.push(name);step.got=step.network;return step.network;},
  brought:async paths=>new Map([...paths].map(path=>[path,{atMs:5,machine:"g1-m01"}])),
  freeBytes:()=>step.freeGiB*2**30,
  stage:{directory:"stage",held:()=>stage,write:(descriptor,next)=>{writes++;for(const sum of next.values())expect(offers.has(sum)).toBe(true);stage={bases:descriptor.bases,sums:Object.fromEntries(next)};},remove:()=>{stage=undefined;}},
  now:()=>clock,
  sleep:async()=>{},
  save:(state,inventory)=>{saves++;saved={state:JSON.stringify(state),inventory:lockInventoryTextV1(inventory)};},
  log:row=>{rows.push(row);},
  signal:abort.signal,
 };
 return {ports,fetched,step,rows,judged,read,abort,times,saved:()=>saved,stage:()=>stage,writes:()=>writes,saves:()=>saves,later:(seconds:number)=>{clock+=seconds*1000;}};
}

for(const row of fixtures.rounds)test(`round: ${row.name}`,async()=>{
 const files=new Map(Object.entries(fixtures.tree)),world=machine(files);
 let state:LockWatchStateV1=lockWatchStateV1(),inventory:LockInventoryV1=lockInventoryV1();
 for(const step of row.steps as Record<string,any>[]){
  apply(files,step.edits??[]);
  world.later(step.laterSeconds??600);
  for(const[path]of step.edits??[])world.times.set(path,world.ports.now()-400_000);
  Object.assign(world.step,{gaps:step.gaps,second:step.second,young:step.young??[],freeGiB:step.freeGiB??100,verdict:step.verdict??"accepted",fillsAfterRead:step.fillsAfterRead===true,missing:step.missing??{},network:step.network!==false,got:false,silent:step.silent??[]});
  world.rows.length=world.judged.length=world.read.length=world.fetched.length=0;
  const writes=world.writes(),saves=world.saves();
  if(step.restart){state=JSON.parse(world.saved()!.state);inventory=lockInventoryOfV1(world.saved()!.inventory);}
  await lockWatchRoundV1(world.ports,state,inventory,policy as LockPolicyV1);
  expect(world.rows.map(entry=>[entry.kind,"workspace" in entry?entry.workspace:""])).toEqual(step.rows);
  expect(Object.keys(world.stage()?.bases??{}).map(path=>path.split("/")[0])).toEqual(step.stage);
  if(step.writes!==undefined)expect(world.writes()-writes).toBe(step.writes);
  if(step.judged!==undefined)expect(world.judged.length).toBe(step.judged);
  if(step.read!==undefined)expect([...world.read].sort()).toEqual([...step.read].sort());
  if(step.fetched!==undefined)expect(world.fetched).toEqual(step.fetched);
  if(step.saved===false)expect(world.saves()-saves).toBe(0);
  if(world.saved()){valid("State",JSON.parse(world.saved()!.state));valid("Inventory",JSON.parse(world.saved()!.inventory));}
  for(const entry of world.rows){valid("Row",{wallMs:1,...entry});for(const language of ["en","de"] as const)expect(lockRowTextV1(language,entry)).not.toMatch(/\{\w+\}|undefined/u);}
 }
});

test("the policy is of its declared shape",()=>{valid("Policy",policy);});

test("a cancelled round ends at once and writes nothing more",async()=>{
 const files=new Map(Object.entries(fixtures.tree)),world=machine(files),start=fixtures.rounds[0]!.steps[0] as Record<string,any>;
 apply(files,start.edits);
 world.step.gaps=start.gaps;
 const ports:LockWatchPortsV1={...world.ports,sleep:()=>new Promise((_,fail)=>{world.abort.signal.addEventListener("abort",()=>fail(world.abort.signal.reason),{once:true});})};
 const began=performance.now(),round=lockWatchRoundV1(ports,lockWatchStateV1(),lockInventoryV1(),policy as LockPolicyV1);
 setTimeout(()=>world.abort.abort(),20);
 await expect(round).rejects.toThrow();
 expect(performance.now()-began).toBeLessThan(1000);
 expect([world.saved(),world.stage(),world.rows.length]).toEqual([undefined,undefined,0]);
});

test("a cancelled worker is ended through its handle",async()=>{
 const abort=new AbortController(),began=performance.now(),running=lockWorkersV1([process.execPath,"-e","setTimeout(()=>{},60000)"],{folders:["a"]},abort.signal,()=>{});
 setTimeout(()=>abort.abort(),50);
 await expect(running).rejects.toThrow();
 expect(performance.now()-began).toBeLessThan(5000);
});

test("a second claim is told who holds it and a claim of a dead process does not block",()=>{
 const file=join(temporary(),"run.lock");
 expect(lockClaimV1(file)).toBeUndefined();
 expect(lockClaimV1(file)?.pid).toBe(process.pid);
 writeFileSync(file,JSON.stringify({pid:999_999_999,startMs:1}));
 expect(lockClaimV1(file)).toBeUndefined();
 expect(JSON.parse(readFileSync(file,"utf8")).pid).toBe(process.pid);
});

test("a second round ends at once and says so in both languages",()=>{
 const state=temporary();
 writeFileSync(join(state,"run.lock"),JSON.stringify(ownProcessIdentityV1()));
 const found=spawnSync(process.execPath,[...preload,join(import.meta.dir,"..","🛰️sidecar","🟦️.ts"),"round",`--root=${temporary()}`,`--state=${state}`,`--stage=${join(temporary(),"stage")}`],{encoding:"utf8",timeout:60_000});
 expect(found.status).toBe(3);
 expect(found.stderr).toContain("already runs as process "+process.pid);
 expect(found.stderr).toContain("läuft bereits als Prozess "+process.pid);
},60_000);

test("a child of a low-priority round runs at low priority too, also when the round was started lower already",()=>{
 const found=spawnSync(process.execPath,["-e",`const os=require("node:os"),{spawnSync}=require("node:child_process");if(os.getPriority()<${policy.priority})os.setPriority(${policy.priority});process.stdout.write(spawnSync(process.execPath,["-e","process.stdout.write(String(require('node:os').getPriority()))"],{encoding:"utf8"}).stdout)`],{encoding:"utf8"});
 expect([found.stderr,Number(found.stdout)>=policy.priority]).toEqual(["",true]);
});

test("the stage folder holds what was written, replaces it as a whole and goes away",()=>{
 const offers=temporary(),folder=lockStageFolderV1(join(temporary(),"stage"),offers);
 for(const text of ["a","b","c"])writeFileSync(join(offers,sha(text)),text);
 const stage=(paths:string[])=>({version:1 as const,id:"x",lane:"agent",title:"t",after:[],deletes:[],bases:Object.fromEntries(paths.map(path=>[path,"0".repeat(64)]))});
 expect(folder.held()).toBeUndefined();
 folder.write(stage(["a/Cargo.lock","b/Cargo.lock"]),new Map([["a/Cargo.lock",sha("a")],["b/Cargo.lock",sha("b")]]));
 folder.write(stage(["a/Cargo.lock"]),new Map([["a/Cargo.lock",sha("c")]]));
 expect(folder.held()!.sums).toEqual({"a/Cargo.lock":sha("c")});
 expect(existsSync(join(folder.directory,"tree","b"))).toBe(false);
 folder.remove();
 expect(folder.held()).toBeUndefined();
});


test("only crates.io packages whose locked version no index has are asked for, never a name of ours",()=>{
 const{lock,has,wanted,paths}=fixtures.index;
 expect(lockWantedV1(lock,(name,version)=>has.includes(name+" "+version))).toEqual(wanted);
 for(const[name,path]of Object.entries(paths))expect(lockIndexPathV1(name)).toBe(path);
});

test("a fetched index file is kept in Cargo's form and found again; no network keeps nothing",async()=>{
 const home=temporary(),asked:string[]=[],signal=new AbortController().signal,line=JSON.stringify({name:"serde",vers:"1.0.0"});
 expect(await lockFetchIndexV1(home,policy.indexUrl,"serde",signal,async()=>{throw Error("no network");})).toBe(false);
 expect(lockIndexedV1([home],"serde","1.0.0")).toBe(false);
 expect(await lockFetchIndexV1(home,policy.indexUrl,"serde",signal,async url=>{asked.push(url);return {status:200,etag:"e",body:line+"\n"};})).toBe(true);
 expect(asked).toEqual(["https://index.crates.io/se/rd/serde"]);
 expect([lockIndexedV1([home],"serde","1.0.0"),lockIndexedV1([home],"serde","1.0.1")]).toEqual([true,false]);
 expect(lockCacheV1(line,"etag: e").toString("latin1")).toBe("\u0003\u0002\u0000\u0000\u0000etag: e\u00001.0.0\u0000"+line+"\u0000");
});

const repository=join(import.meta.dir,"..","..","..","..","..","..","..");
const toolchain=(()=>{try{return lockToolchainV1(repository);}catch{return undefined;}})();

function gitIndex(root:string,paths:readonly string[]):void{
 const word=(value:number):Buffer=>{const found=Buffer.alloc(4);found.writeUInt32BE(value);return found;};
 const entries=[...paths].sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b))).map(path=>{
  const name=Buffer.from(path),entry=Buffer.alloc((62+name.length+8)&~7);
  entry.writeUInt32BE(0o100644,24);
  entry.writeUInt16BE(name.length,60);
  name.copy(entry,62);
  return entry;
 });
 const body=Buffer.concat([Buffer.from("DIRC"),word(2),word(entries.length),...entries]);
 for(const folder of ["objects","refs"])mkdirSync(join(root,".git",folder),{recursive:true});
 writeFileSync(join(root,".git","HEAD"),"ref: refs/heads/main\n");
 writeFileSync(join(root,".git","index"),Buffer.concat([body,createHash("sha1").update(body).digest()]));
}

test.skipIf(!toolchain)("the real round as a process of its own: silent while the lock fits, then the misfit and the stage, then silent again",()=>{
 const made=fixtures.process,root=temporary(),state=temporary(),stage=join(temporary(),"stage"),store=temporary(),home=temporary(),rules=join(temporary(),"policy.json");
 const put=(path:string,text:string,agoSeconds:number):void=>{
  const file=join(root,path),at=new Date(Date.now()-agoSeconds*1000);
  mkdirSync(dirname(file),{recursive:true});
  writeFileSync(file,text);
  utimesSync(file,at,at);
 };
 for(const[path,text]of Object.entries(made.tree))put(path,text,3600);
 writeFileSync(join(root,"rust-toolchain.toml"),readFileSync(join(repository,"rust-toolchain.toml")));
 mkdirSync(join(root,".cache","b","r","m","cargo","home","registry","index"),{recursive:true});
 gitIndex(root,Object.keys(made.tree));
 writeFileSync(rules,JSON.stringify(made.policy));
 const{SEMIO_FLEET_ROOT:_root,SEMIO_FLEET_STORE_ROOT:_store,SEMIO_LOCK_WATCH_HOLDER:_holder,...environment}=process.env;
 const round=()=>spawnSync(process.execPath,[...preload,join(import.meta.dir,"..","🛰️sidecar","🟦️.ts"),"round",`--root=${root}`,`--state=${state}`,`--stage=${stage}`,`--store=${store}`,`--policy=${rules}`],{encoding:"utf8",timeout:50_000,env:{...environment,HOME:home,USERPROFILE:home,RUSTUP_HOME:process.env.RUSTUP_HOME??join(homedir(),".rustup")}});
 const rows=():any[]=>existsSync(join(state,"log.jsonl"))?readFileSync(join(state,"log.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line)):[];

 const fits=round();
 expect([fits.status,fits.stderr]).toEqual([0,""]);
 expect([rows(),existsSync(stage)]).toEqual([[],false]);

 const[path,old,fresh]=made.edit as [string,string,string],text=(made.tree as Record<string,string>)[path]!.replace(old,()=>fresh);
 put(path,text,1800);
 const segments=join(store,"v1","origins",made.machine,"segments");
 mkdirSync(segments,{recursive:true});
 writeFileSync(join(segments,"000000000000.jsonl"),JSON.stringify({operation:"put",path,sha256:sha(text),hlc:`1798700000000-000001-${made.machine}`})+"\n");
 const misfit=round();
 expect([misfit.status,misfit.stderr]).toEqual([0,""]);
 expect(rows().map(row=>[row.kind,row.workspace??""])).toEqual([["misfit","w"],["proposed","w"],["stage",""]]);
 expect(rows()[0]).toMatchObject({machine:made.machine,atMs:1798700000000,lines:[made.line]});
 expect(Object.keys(JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")).bases)).toEqual(["w/Cargo.lock"]);
 expect(readFileSync(join(stage,"tree","w","Cargo.lock"),"utf8")).toBe(made.expected);
 expect(readFileSync(join(root,"w","Cargo.lock"),"utf8")).toBe(made.tree["w/Cargo.lock"]);

 const kept=()=>["state.json","inventory.json","log.jsonl","progress.json"].map(name=>statSync(join(state,name)).mtimeMs).concat(statSync(join(stage,"stage.json")).mtimeMs);
 const before=kept(),quiet=round();
 expect([quiet.status,quiet.stdout,quiet.stderr]).toEqual([0,"",""]);
 expect(kept()).toEqual(before);
},160_000);
